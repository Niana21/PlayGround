//! Selective loaded-soil failure, NOT global rigid-geology collapse.
//! Sand is never cemented into Soil/Rock just because it faces open air.
use super::*;
use std::collections::HashMap;
#[derive(Clone, Copy, Debug)]
struct Cap {
    x: i32,
    y: i32,
    depth: i32,
}
fn cap(f: &Field, x: i32, y: i32) -> Option<Cap> {
    if f.get(x, y) != Matter::Soil || f.get(x, y + 1).solid() {
        return None;
    }
    let mut depth = 0;
    while depth < 4 && f.get(x, y - depth) == Matter::Soil {
        depth += 1;
    }
    if depth > 3 || f.get(x, y - depth) != Matter::Sand {
        return None;
    }
    Some(Cap { x, y, depth })
}
impl Field {
    /// Generation-only excavation: loose grains settle before actors are placed.
    /// The swept route is an excavated spoil outlet, not a static retaining skin.
    /// Only Sand may be removed there; runtime ticks NEVER use these outlets.
    pub(crate) fn settle_excavated_sand(&mut self, outlets: &[bool]) -> (usize, usize) {
        use std::collections::VecDeque;
        assert_eq!(outlets.len(), W * H);
        let mut queue = VecDeque::new();
        let mut queued = vec![false; W * H];
        for (i, c) in self.cells.iter().enumerate() {
            if c.mat == Matter::Sand {
                queue.push_back(i);
                queued[i] = true;
            }
        }
        let (mut removed, mut moves) = (0, 0);
        while let Some(i) = queue.pop_front() {
            queued[i] = false;
            if self.cells[i].mat != Matter::Sand {
                continue;
            }
            let (x, y) = (i % W, i / W);
            if !(5..W - 5).contains(&x) || !(5..H - 6).contains(&y) {
                continue;
            }
            let enter = |j: usize| {
                matches!(
                    self.cells[j].mat,
                    Matter::Air | Matter::Water | Matter::Oil | Matter::Smoke | Matter::Steam
                )
            };
            let dir = if hash(i as u32) & 1 == 0 { -1_i32 } else { 1 };
            let mut dest = None;
            if outlets[i] {
                dest = Some(i);
            } else if enter(i + W) {
                dest = Some(i + W);
            } else {
                for dx in [dir, -dir] {
                    let side = (i as i32 + dx) as usize;
                    let below = side + W;
                    if !self.cells[side].mat.solid() && enter(below) {
                        dest = Some(below);
                        break;
                    }
                }
            }
            let Some(j) = dest else {
                continue;
            };
            if outlets[j] {
                self.cells[i] = Cell::default();
                removed += 1;
            } else {
                self.cells.swap(i, j);
                moves += 1;
            }
            // Every potentially newly unstable grain around the vacated cell,
            // and the falling grain itself. No horizontal/upward grain moves:
            // finite height gives termination without arbitrary tick cutoffs.
            for yy in y.saturating_sub(1)..=y {
                for xx in x - 1..=x + 1 {
                    let k = yy * W + xx;
                    if self.cells[k].mat == Matter::Sand && !queued[k] {
                        queue.push_back(k);
                        queued[k] = true;
                    }
                }
            }
            if self.cells[j].mat == Matter::Sand && !queued[j] {
                queue.push_back(j);
                queued[j] = true;
            }
        }
        (removed, moves)
    }
    /// Weak soil can bridge small gaps, not an arbitrarily long loaded membrane.
    /// Operates on a snapshot of candidates; preserves cell count, heat and fuel.
    /// Rock/Wood/Bedrock are never changed by this local cohesion approximation.
    pub fn relax_sediment_roofs(&mut self, bounds: (i32, i32, i32, i32)) -> usize {
        let (x0, x1, y0, y1) = bounds;
        let mut caps = Vec::new();
        for y in y0.max(5)..=y1.min(H as i32 - 6) {
            for x in x0.max(5)..=x1.min(W as i32 - 6) {
                if let Some(c) = cap(self, x, y) {
                    caps.push(c);
                }
            }
        }
        if caps.is_empty() {
            return 0;
        }
        let lookup: HashMap<_, _> = caps
            .iter()
            .enumerate()
            .map(|(i, c)| ((c.x, c.y), i))
            .collect();
        let mut visited = vec![false; caps.len()];
        let mut changed = 0;
        for start in 0..caps.len() {
            if visited[start] {
                continue;
            }
            let mut group = vec![start];
            visited[start] = true;
            let mut head = 0;
            let (mut left, mut right) = (caps[start].x, caps[start].x);
            let mut deepest = 0;
            while head < group.len() {
                let c = caps[group[head]];
                head += 1;
                left = left.min(c.x);
                right = right.max(c.x);
                deepest = deepest.max(c.depth);
                for dx in [-1, 1] {
                    for dy in -1..=1 {
                        if let Some(&i) = lookup.get(&(c.x + dx, c.y + dy))
                            && !visited[i]
                        {
                            visited[i] = true;
                            group.push(i);
                        }
                    }
                }
            }
            // Thicker compacted soil supports a longer arch, but never an infinite skin.
            if right - left < 5 + deepest * 2 {
                continue;
            }
            for i in group {
                let c = caps[i];
                for dy in 0..c.depth {
                    let index = (c.y - dy) as usize * W + c.x as usize;
                    if self.cells[index].mat == Matter::Soil {
                        self.cells[index].mat = Matter::Sand;
                        changed += 1;
                    }
                }
            }
        }
        changed
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn roof(width: i32, depth: i32) -> Field {
        let mut f = Field::empty();
        f.rect(90, 100, width, 12, Matter::Sand);
        f.rect(90, 112, width, depth, Matter::Soil);
        f.rect(88, 100, 2, 30, Matter::Rock);
        f.rect(90 + width, 100, 2, 30, Matter::Rock);
        f.rect(70, 145, 100, 3, Matter::Rock);
        f
    }
    #[test]
    fn loaded_long_skin_becomes_loose_without_destroying_mass_or_heat() {
        for depth in 1..=3 {
            let mut f = roof(35, depth);
            f.add_heat(100, 112, 80);
            let before = f.cells.clone();
            assert_eq!(
                f.relax_sediment_roofs((70, 170, 80, 150)),
                35 * depth as usize
            );
            for (a, b) in before.iter().zip(&f.cells) {
                assert_eq!(a.heat, b.heat);
                assert_eq!(a.fuel, b.fuel);
                assert!(a.mat == b.mat || (a.mat == Matter::Soil && b.mat == Matter::Sand));
            }
        }
    }
    #[test]
    fn short_cohesive_soil_bridge_is_not_destroyed() {
        let mut f = roof(5, 2);
        let before = f.cells.clone();
        assert_eq!(f.relax_sediment_roofs((70, 170, 80, 150)), 0);
        assert_eq!(f.cells, before);
    }
    #[test]
    fn thick_soil_and_rock_are_not_universal_sand() {
        let mut f = roof(35, 6);
        assert_eq!(f.relax_sediment_roofs((70, 170, 80, 150)), 0);
        f.rect(90, 112, 35, 6, Matter::Rock);
        let before = f.cells.clone();
        assert_eq!(f.relax_sediment_roofs((70, 170, 80, 150)), 0);
        assert_eq!(f.cells, before);
    }
    #[test]
    fn genuine_under_support_prevents_failure() {
        let mut f = roof(35, 2);
        f.rect(90, 114, 35, 3, Matter::Rock);
        assert_eq!(f.relax_sediment_roofs((70, 170, 80, 150)), 0);
    }
    #[test]
    fn removal_of_under_support_wakes_loaded_roof_on_real_ticks() {
        let mut f = roof(35, 2);
        f.rect(90, 114, 35, 3, Matter::Rock);
        for _ in 0..30 {
            f.tick(V2::new(110., 120.));
        }
        assert_eq!(f.get(105, 113), Matter::Soil);
        f.rect(90, 114, 35, 3, Matter::Air);
        for _ in 0..60 {
            f.tick(V2::new(110., 120.));
        }
        assert_ne!(f.get(105, 113), Matter::Soil);
        assert!(f.get(105, 143) == Matter::Sand || f.get(105, 144) == Matter::Sand);
    }
    #[test]
    fn sand_does_not_squeeze_through_sealed_diagonal_corner() {
        let mut f = Field::empty();
        f.put(100, 100, Matter::Sand);
        for (x, y) in [(99, 100), (101, 100), (100, 101)] {
            f.put(x, y, Matter::Rock);
        }
        f.tick(V2::new(100., 100.));
        assert_eq!(f.get(100, 100), Matter::Sand);
    }
    #[test]
    fn sand_can_slide_diagonally_into_water_without_losing_liquid() {
        let mut f = Field::empty();
        f.rect(98, 101, 5, 2, Matter::Rock);
        f.put(100, 100, Matter::Sand);
        f.put(99, 101, Matter::Water);
        f.put(101, 101, Matter::Water);
        let before = f.cells.iter().filter(|c| c.mat == Matter::Water).count();
        f.tick(V2::new(100., 100.));
        assert_eq!(f.get(100, 100), Matter::Water);
        assert_eq!(
            f.cells.iter().filter(|c| c.mat == Matter::Water).count(),
            before
        );
    }
    #[test]
    fn falling_grain_moves_only_one_row_per_step() {
        let mut f = Field::empty();
        f.put(100, 80, Matter::Sand);
        for j in 1..=8 {
            f.tick(V2::new(100., 100.));
            assert_eq!(f.get(100, 80 + j), Matter::Sand);
        }
    }
    #[test]
    fn partial_window_does_not_modify_remote_roof() {
        let mut f = roof(35, 1);
        let before = f.cells.clone();
        assert_eq!(f.relax_sediment_roofs((300, 400, 300, 400)), 0);
        assert_eq!(f.cells, before);
    }
    #[test]
    fn generation_settling_without_outlets_preserves_all_cell_payloads() {
        let mut f = Field::empty();
        f.rect(70, 140, 100, 5, Matter::Rock);
        f.rect(95, 60, 30, 14, Matter::Sand);
        f.cells[65 * W + 105].life = 91;
        f.cells[65 * W + 105].heat = 57;
        let sand = f.cells.iter().filter(|c| c.mat == Matter::Sand).count();
        let rock = f.cells.iter().filter(|c| c.mat == Matter::Rock).count();
        let mask = vec![false; W * H];
        let (removed, moves) = f.settle_excavated_sand(&mask);
        assert_eq!(removed, 0);
        assert!(moves > 0);
        assert_eq!(
            f.cells.iter().filter(|c| c.mat == Matter::Sand).count(),
            sand
        );
        assert_eq!(
            f.cells.iter().filter(|c| c.mat == Matter::Rock).count(),
            rock
        );
        assert!(
            f.cells
                .iter()
                .any(|c| c.mat == Matter::Sand && c.life == 91 && c.heat == 57)
        );
        assert_eq!(f.settle_excavated_sand(&mask), (0, 0));
        assert_eq!(f.turn, 0);
    }
    #[test]
    fn excavated_route_removes_only_arriving_loose_spoil_not_support_rock() {
        let mut f = Field::empty();
        f.rect(95, 60, 20, 20, Matter::Sand);
        f.rect(120, 60, 10, 20, Matter::Rock);
        let mut mask = vec![false; W * H];
        for x in 5..W - 5 {
            mask[120 * W + x] = true;
        }
        let (removed, _) = f.settle_excavated_sand(&mask);
        assert_eq!(removed, 400);
        assert_eq!(
            f.cells.iter().filter(|c| c.mat == Matter::Rock).count(),
            200
        );
        assert!(!f.cells.iter().any(|c| c.mat == Matter::Sand));
        assert_eq!(f.turn, 0);
    }
    #[test]
    fn initial_settling_respects_sealed_corner_and_density() {
        let mut f = Field::empty();
        f.rect(100, 100, 3, 25, Matter::Water);
        f.rect(95, 125, 20, 3, Matter::Rock);
        f.cells[99 * W + 101] = Cell {
            mat: Matter::Sand,
            life: 73,
            ..Cell::default()
        };
        f.put(200, 100, Matter::Sand);
        for (x, y) in [(199, 100), (201, 100), (200, 101)] {
            f.put(x, y, Matter::Rock);
        }
        let before = f.cells.iter().filter(|c| c.mat == Matter::Water).count();
        f.settle_excavated_sand(&vec![false; W * H]);
        assert_eq!(f.get(200, 100), Matter::Sand);
        assert_eq!(
            f.cells.iter().filter(|c| c.mat == Matter::Water).count(),
            before
        );
        assert!(
            f.cells
                .iter()
                .enumerate()
                .any(|(i, c)| c.life == 73 && i / W >= 124)
        );
    }
}
