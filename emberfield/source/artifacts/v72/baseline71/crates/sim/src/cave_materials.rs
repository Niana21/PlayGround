//! Bounded material motion, heat-mediated reactions; no pressure/rigidbody solver.
use super::*;
#[cfg(any(test, feature = "audit42"))]
#[path = "cave_material_reference42.rs"]
mod reference42;
pub(crate) const WORDS: usize = (W * H).div_ceil(64);
impl Field {
    fn marked(bits: &[u64], i: usize) -> bool {
        bits[i / 64] & (1u64 << (i % 64)) != 0
    }
    fn mark(bits: &mut [u64], i: usize) {
        bits[i / 64] |= 1u64 << (i % 64);
    }
    pub fn hot(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            return false;
        }
        let c = self.cells[y as usize * W + x as usize];
        c.mat == Matter::Fire || (matches!(c.mat, Matter::Wood | Matter::Oil) && c.life > 0)
    }
    /// Scalding depends on heat, not age; thresholds are game units, not degrees.
    pub fn scalding(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            return false;
        }
        let c = self.cells[y as usize * W + x as usize];
        c.mat == Matter::Steam && c.heat >= thermal::SCALD
    }
    /// Fuel keeps its material/collision while burning; life travels with oil.
    pub fn ignite(&mut self, x: i32, y: i32) -> bool {
        if x <= 2 || y <= 2 || x >= (W - 3) as i32 || y >= (H - 3) as i32 {
            return false;
        }
        let i = y as usize * W + x as usize;
        if matches!(self.cells[i].mat, Matter::Wood | Matter::Oil)
            && self.cells[i].life == 0
            && self.cells[i].fuel > 0
        {
            self.cells[i].life = self.cells[i].fuel;
            let threshold = self.cells[i].mat.ignition_heat().unwrap_or(240);
            self.cells[i].heat = self.cells[i].heat.max(threshold);
            true
        } else {
            false
        }
    }
    fn move_once(&mut self, x: i32, y: i32, xx: i32, yy: i32) -> bool {
        if xx < 3 || yy < 3 || xx >= (W - 3) as i32 || yy >= (H - 3) as i32 {
            return false;
        }
        let a = y as usize * W + x as usize;
        let b = yy as usize * W + xx as usize;
        if self.cells[b].mat != Matter::Air && Self::marked(&self.moved, b) {
            return false;
        }
        if !self.swap(x, y, xx, yy) {
            return false;
        }
        Self::mark(&mut self.moved, a);
        Self::mark(&mut self.moved, b);
        true
    }
    fn react_put(&mut self, x: i32, y: i32, m: Matter) {
        let heat = self.heat_at(x, y);
        self.put(x, y, m);
        if x >= 3 && y >= 3 && x < (W - 3) as i32 && y < (H - 3) as i32 {
            self.cells[y as usize * W + x as usize].heat = heat;
        }
        if x >= 3 && y >= 3 && x < (W - 3) as i32 && y < (H - 3) as i32 {
            Self::mark(&mut self.reacted, y as usize * W + x as usize);
        }
    }
    pub fn tick(&mut self, center: V2) {
        self.turn = self.turn.wrapping_add(1);
        self.moved.fill(0);
        self.reacted.fill(0);
        let (x0, x1, y0, y1) = Self::active_bounds(center);
        if self.turn.is_multiple_of(15) {
            self.relax_sediment_roofs((x0, x1, y0, y1));
        }
        // Gravity sweep: material identity can move at most once, including swaps.
        for y in (y0..=y1).rev() {
            for n in x0..=x1 {
                let x = if self.turn & 1 == 0 { n } else { x1 - (n - x0) };
                let i = y as usize * W + x as usize;
                let m = self.cells[i].mat;
                if !(m == Matter::Sand || m.liquid()) || Self::marked(&self.moved, i) {
                    continue;
                }
                let dir = if hash(x as u32 ^ (y as u32 * 137) ^ self.turn) & 1 == 0 {
                    -1
                } else {
                    1
                };
                let empty = |to: Matter| matches!(to, Matter::Air | Matter::Steam | Matter::Smoke);
                let below = self.get(x, y + 1);
                let density = matches!(
                    (m, below),
                    (Matter::Sand, Matter::Water | Matter::Oil) | (Matter::Water, Matter::Oil)
                );
                if (empty(below) || density) && self.move_once(x, y, x, y + 1) {
                    continue;
                }
                let mut fell = false;
                for dx in [dir, -dir] {
                    let side_open = m != Matter::Sand || !self.get(x + dx, y).solid();
                    let to = self.get(x + dx, y + 1);
                    let can_enter = empty(to) || (m == Matter::Sand && to.liquid());
                    if side_open && can_enter && self.move_once(x, y, x + dx, y + 1) {
                        fell = true;
                        break;
                    }
                }
                if fell || !m.liquid() {
                    continue;
                }
                // Oil is slower. Search only the connected same-row free path, no tunnelling.
                if m == Matter::Oil && self.turn.wrapping_add(i as u32) & 1 == 0 {
                    continue;
                }
                for dx in [dir, -dir] {
                    let mut distance = 0;
                    for d in 1..=if m == Matter::Water { 2 } else { 1 } {
                        if self.get(x + dx * d, y) != Matter::Air {
                            break;
                        }
                        distance = d;
                    }
                    if distance > 0 && self.move_once(x, y, x + dx * distance, y) {
                        break;
                    }
                }
            }
        }
        let bounds = (x0, x1, y0, y1);
        if self.conduct(bounds) {
            self.thermal_sweep::<true>(bounds);
        } else {
            self.thermal_sweep::<false>(bounds);
        }
    }
    fn thermal_sweep<const SPARSE: bool>(&mut self, bounds: (i32, i32, i32, i32)) {
        let (x0, x1, y0, y1) = bounds;
        // Thermal/gas sweep is allocation-free. New products cannot react again now.
        for y in y0..=y1 {
            for n in x0..=x1 {
                let x = if self.turn & 1 == 0 { n } else { x1 - (n - x0) };
                let i = y as usize * W + x as usize;
                if Self::marked(&self.reacted, i) {
                    continue;
                }
                let c = self.cells[i];
                // A zero-heat inert cell has no cooling/phase/ignition/gas work.
                // Cold burning fuel must still extinguish; zero-heat Steam phases.
                if SPARSE
                    && c.heat == 0
                    && !matches!(c.mat, Matter::Fire | Matter::Steam | Matter::Smoke)
                    && !(matches!(c.mat, Matter::Wood | Matter::Oil) && c.life > 0)
                {
                    continue;
                }
                self.cool_cell(i);
                if self.phase_cell(i) {
                    Self::mark(&mut self.reacted, i);
                    continue;
                }
                let m = self.cells[i].mat;
                if m.ignition_heat().is_some_and(|t| self.cells[i].heat >= t)
                    && self.cells[i].life == 0
                    && self.cells[i].fuel > 0
                {
                    self.cells[i].life = self.cells[i].fuel;
                }
                if self.hot(x, y) {
                    Self::mark(&mut self.reacted, i);
                    if self.cells[i].heat < 140 {
                        if m == Matter::Fire {
                            self.react_put(x, y, Matter::Smoke);
                        } else {
                            self.cells[i].life = 0;
                        }
                        continue;
                    }
                    // Finite chemical fuel is an explicit source, not creation by diffusion.
                    self.cells[i].heat =
                        self.cells[i].heat.saturating_add(32).min(thermal::MAX_HEAT);
                    self.cells[i].life = self.cells[i].life.saturating_sub(1);
                    if matches!(m, Matter::Wood | Matter::Oil) {
                        self.cells[i].fuel = self.cells[i].fuel.saturating_sub(1);
                    }
                    if self.cells[i].life == 0 {
                        self.react_put(x, y, Matter::Smoke);
                    }
                } else if matches!(m, Matter::Steam | Matter::Smoke)
                    && !Self::marked(&self.moved, i)
                {
                    Self::mark(&mut self.reacted, i);
                    // Steam no longer condenses by age. Smoke may dissipate, retaining heat in Air.
                    if m == Matter::Smoke {
                        self.cells[i].life = self.cells[i].life.saturating_sub(1);
                        if self.cells[i].life == 0 {
                            self.react_put(x, y, Matter::Air);
                            continue;
                        }
                    }
                    let dir = if hash(i as u32 ^ self.turn) & 1 == 0 {
                        -1
                    } else {
                        1
                    };
                    for (dx, dy) in [(0, -1), (dir, -1), (-dir, -1), (dir, 0), (-dir, 0)] {
                        if self.get(x + dx, y + dy) == Matter::Air
                            && self.move_once(x, y, x + dx, y + dy)
                        {
                            Self::mark(
                                &mut self.reacted,
                                (y + dy) as usize * W + (x + dx) as usize,
                            );
                            break;
                        }
                    }
                }
            }
        }
    }
}
