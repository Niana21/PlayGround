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
        c.mat == Matter::Fire
            || c.mat == Matter::Lava
            || (matches!(c.mat, Matter::Wood | Matter::Oil | Matter::Sludge) && c.life > 0)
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
        if matches!(
            self.cells[i].mat,
            Matter::Wood | Matter::Oil | Matter::Alcohol | Matter::Sludge
        ) && self.cells[i].life == 0
            && (self.cells[i].fuel > 0
                || matches!(self.cells[i].mat, Matter::Alcohol | Matter::Sludge))
        {
            self.cells[i].life = if self.cells[i].fuel > 0 {
                self.cells[i].fuel
            } else if self.cells[i].mat == Matter::Alcohol {
                tempo::ALCOHOL_LIFE
            } else {
                tempo::SLUDGE_LIFE
            };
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
        self.blasts.clear();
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
                if !(m.powder() || m.liquid()) || Self::marked(&self.moved, i) {
                    continue;
                }
                let dir = if hash(x as u32 ^ (y as u32 * 137) ^ self.turn) & 1 == 0 {
                    -1
                } else {
                    1
                };
                let empty = |to: Matter| matches!(to, Matter::Air | Matter::Steam | Matter::Smoke);
                let below = self.get(x, y + 1);
                // Dense liquid sinks through lighter liquid; powder sinks through any liquid.
                let density = (m.powder() && below.liquid())
                    || (m.liquid() && below.liquid() && m.density() > below.density());
                if (empty(below) || density) && self.move_once(x, y, x, y + 1) {
                    continue;
                }
                let mut fell = false;
                for dx in [dir, -dir] {
                    let side_open = m != Matter::Sand || !self.get(x + dx, y).solid();
                    let to = self.get(x + dx, y + 1);
                    let can_enter = empty(to) || (m.powder() && to.liquid());
                    if side_open && can_enter && self.move_once(x, y, x + dx, y + 1) {
                        fell = true;
                        break;
                    }
                }
                if fell || !m.liquid() {
                    continue;
                }
                // Viscous liquids (oil, lava) are slower. Search only the connected
                // same-row free path, no tunnelling.
                if matches!(m, Matter::Oil | Matter::Lava)
                    && self.turn.wrapping_add(i as u32) & 1 == 0
                {
                    continue;
                }
                for dx in [dir, -dir] {
                    let mut distance = 0;
                    for d in 1..=if matches!(m, Matter::Water | Matter::Alcohol | Matter::Acid) {
                        2
                    } else {
                        1
                    } {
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
        self.chemical_sweep(bounds);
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
                    && !(matches!(c.mat, Matter::Wood | Matter::Oil | Matter::Sludge) && c.life > 0)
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
                    && (self.cells[i].fuel > 0
                        || matches!(self.cells[i].mat, Matter::Alcohol | Matter::Sludge))
                {
                    self.cells[i].life = if self.cells[i].fuel > 0 {
                        self.cells[i].fuel
                    } else if self.cells[i].mat == Matter::Alcohol {
                        tempo::ALCOHOL_LIFE
                    } else {
                        tempo::SLUDGE_LIFE
                    };
                }
                if m == Matter::Lava {
                    // An explicit liquid magma source: never ages, never smokes,
                    // holds heat. Not marked reacted: chemical_sweep must still
                    // see it, or lava chemistry would be dead code.
                    self.cells[i].heat = thermal::LAVA_HEAT;
                    continue;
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

    /// Noita-inspired chemistry on the bounded window, deterministic per
    /// (turn, cell). Lava hardens into Rock against water/blood, acid eats
    /// corrodible solids, gunpowder detonates on contact heat.
    fn chemical_sweep(&mut self, bounds: (i32, i32, i32, i32)) {
        let (x0, x1, y0, y1) = bounds;
        for y in y0..=y1 {
            for n in x0..=x1 {
                let x = if self.turn & 1 == 0 { n } else { x1 - (n - x0) };
                let i = y as usize * W + x as usize;
                if Self::marked(&self.reacted, i) {
                    continue;
                }
                match self.cells[i].mat {
                    Matter::Lava => self.lava_reaction(x, y, i),
                    Matter::Acid => self.acid_reaction(x, y, i),
                    Matter::Gunpowder if self.cells[i].heat >= thermal::GUNPOWDER_HEAT => {
                        self.blasts.push((x, y));
                        self.react_put(x, y, Matter::Fire);
                    }
                    _ => {}
                }
            }
        }
    }
    fn lava_reaction(&mut self, x: i32, y: i32, i: usize) {
        for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
            match self.get(x + dx, y + dy) {
                Matter::Water | Matter::Blood => {
                    // lava+water p=0.8, lava+blood p=0.7 per contact turn.
                    let p = i32::from(self.get(x + dx, y + dy) == Matter::Water) + 7;
                    if hash(i as u32 ^ self.turn ^ ((dx + 2) as u32 * 7 + (dy + 2) as u32 * 13))
                        % 10
                        < p as u32
                    {
                        self.react_put(x + dx, y + dy, Matter::Steam);
                        self.react_put(x, y, Matter::Rock);
                        return;
                    }
                }
                Matter::Alcohol | Matter::Sludge => {
                    if self.ignite(x + dx, y + dy) {
                        return;
                    }
                }
                Matter::Gunpowder if x + dx > 2 && y + dy > 2 => {
                    let j = (y + dy) as usize * W + (x + dx) as usize;
                    self.cells[j].heat = self.cells[j].heat.max(thermal::GUNPOWDER_HEAT);
                }
                _ => {}
            }
        }
    }
    fn acid_reaction(&mut self, x: i32, y: i32, i: usize) {
        for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
            let chance = match self.get(x + dx, y + dy) {
                Matter::Soil | Matter::Sand => 5u32,
                Matter::Gunpowder => 4,
                Matter::Wood | Matter::Sludge => 3,
                Matter::Crystal | Matter::Alcohol => 2,
                Matter::Rock => 1,
                _ => continue,
            };
            let seed = hash(i as u32 ^ self.turn ^ ((dx + 2) as u32 * 11 + (dy + 2) as u32 * 17));
            if seed % 40 < chance {
                self.react_put(x + dx, y + dy, Matter::Air);
                if seed.is_multiple_of(4) {
                    self.react_put(x, y, Matter::Air);
                }
                return;
            }
        }
    }
}
