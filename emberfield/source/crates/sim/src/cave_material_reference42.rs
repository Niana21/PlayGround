//! Frozen0.41 material pass, test-only exact-state oracle.
use super::*;
impl Field {
    pub(crate) fn conduct_reference42(&mut self, bounds: (i32, i32, i32, i32)) {
        let (x0, x1, y0, y1) = bounds;
        for stage in 0..4 {
            let phase = (stage + ((self.turn & 1) as usize) * 2) % 4;
            if phase < 2 {
                for y in y0..=y1 {
                    for x in ((x0 + phase as i32)..x1).step_by(2) {
                        let a = y as usize * W + x as usize;
                        self.exchange_pair(a, a + 1);
                    }
                }
            } else {
                for y in ((y0 + (phase - 2) as i32)..y1).step_by(2) {
                    for x in x0..=x1 {
                        let a = y as usize * W + x as usize;
                        self.exchange_pair(a, a + W);
                    }
                }
            }
        }
    }
    pub fn tick_reference42(&mut self, center: V2) {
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
        self.conduct_reference42((x0, x1, y0, y1));
        // Thermal/gas sweep is allocation-free. New products cannot react again now.
        for y in y0..=y1 {
            for n in x0..=x1 {
                let x = if self.turn & 1 == 0 { n } else { x1 - (n - x0) };
                let i = y as usize * W + x as usize;
                if Self::marked(&self.reacted, i) {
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
