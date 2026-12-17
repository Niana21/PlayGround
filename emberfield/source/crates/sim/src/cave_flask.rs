//! Finite mixed-liquid carry vessel. Every admitted cell is moved verbatim.
//! No source, teleport across solids, thrown bottle or pressure solver.
use super::*;
pub const CAPACITY: usize = 192;
pub const BATCH: usize = 4;
pub const PERIOD: u8 = 2;
pub const REACH: f32 = 12.;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Action {
    #[default]
    None,
    Fill,
    Pour,
    /// Pour real stored water onto the actor; protection comes from contact next tick.
    Douse,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Report {
    #[default]
    Idle,
    Collected,
    Poured,
    Empty,
    Full,
    Dry,
    Blocked,
    OtherLiquid,
    TooHot,
    NoSelectedLiquid,
    Reserved,
    DoseComplete,
}
impl Report {
    pub fn name(self) -> &'static str {
        match self {
            Self::Idle => "",
            Self::Collected => "НАБОР",
            Self::Poured => "ВЫЛИВАЕТСЯ",
            Self::Empty => "ПУСТО",
            Self::Full => "ПОЛОН",
            Self::Dry => "НЕТ ЖИДКОСТИ У ГОРЛЫШКА",
            Self::Blocked => "ГОРЛЫШКО ПЕРЕКРЫТО",
            Self::OtherLiquid => "СНАЧАЛА ОПОРОЖНИТЬ",
            Self::TooHot => "ГОРЯЧЕЕ НЕ НАБИРАЕТСЯ",
            Self::Reserved => "СОХРАНЕНО 16 ВОДЫ ДЛЯ СЕБЯ",
            Self::DoseComplete => "ПОРЦИЯ 16 ВЫДАНА · ОТПУСТИ ДЕЙСТВИЕ",
            Self::NoSelectedLiquid => "НЕТ ВЫБРАННОЙ ЖИДКОСТИ",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outlet {
    #[default]
    Mixed,
    Water,
    Oil,
}
impl Outlet {
    pub fn next(self) -> Self {
        match self {
            Self::Mixed => Self::Water,
            Self::Water => Self::Oil,
            Self::Oil => Self::Mixed,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Mixed => "СМЕСЬ",
            Self::Water => "ВОДА",
            Self::Oil => "МАСЛО",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flask {
    pub keep_water: bool,
    pub metered: bool,
    pub dose_left: usize,
    pub outlet: Outlet,
    cells: [Cell; CAPACITY],
    len: usize,
    next_oil: bool,
    pub wait: u8,
    pub report: Report,
    pub transferred: u64,
}
impl Default for Flask {
    fn default() -> Self {
        Self {
            keep_water: false,
            metered: false,
            dose_left: 16,
            outlet: Outlet::Mixed,
            cells: [Cell::default(); CAPACITY],
            len: 0,
            next_oil: false,
            wait: 0,
            report: Report::Idle,
            transferred: 0,
        }
    }
}
impl Flask {
    pub fn amount(&self) -> usize {
        self.len
    }
    pub fn material(&self) -> Option<Matter> {
        if self.len == 0 {
            None
        } else if self.count(Matter::Oil) > self.count(Matter::Water) {
            Some(Matter::Oil)
        } else {
            Some(Matter::Water)
        }
    }
    pub fn contents(&self) -> &[Cell] {
        &self.cells[..self.len]
    }
    pub fn enthalpy(&self) -> u64 {
        self.contents().iter().map(|c| c.enthalpy() as u64).sum()
    }
    pub fn count(&self, mat: Matter) -> usize {
        self.contents().iter().filter(|c| c.mat == mat).count()
    }
    pub fn mixed(&self) -> bool {
        self.count(Matter::Water) > 0 && self.count(Matter::Oil) > 0
    }
    pub fn max_heat(&self) -> u16 {
        self.contents().iter().map(|c| c.heat).max().unwrap_or(0)
    }
    pub fn doses(&self) -> usize {
        self.count(Matter::Water).div_ceil(BATCH)
    }
    pub fn label(&self) -> String {
        if self.mixed() {
            format!(
                "СОСУД · Вода {} + Масло {} · {}/{}",
                self.count(Matter::Water),
                self.count(Matter::Oil),
                self.len,
                CAPACITY
            )
        } else {
            format!(
                "СОСУД · {} · {}/{}",
                self.material().map_or("Пусто", Matter::name),
                self.len,
                CAPACITY
            )
        }
    }
    fn pour_index(&self, action: Action) -> Option<usize> {
        let selected = if action == Action::Douse {
            Outlet::Water
        } else {
            self.outlet
        };
        if selected != Outlet::Mixed {
            let mat = if selected == Outlet::Water {
                Matter::Water
            } else {
                Matter::Oil
            };
            return self.contents().iter().position(|c| c.mat == mat);
        }
        if action == Action::Pour
            && self.keep_water
            && self.count(Matter::Water) <= 16
            && let Some(i) = self.contents().iter().position(|c| c.mat == Matter::Oil)
        {
            return Some(i);
        }
        let want = if self.next_oil {
            Matter::Oil
        } else {
            Matter::Water
        };
        self.contents()
            .iter()
            .position(|c| c.mat == want)
            .or_else(|| self.len.checked_sub(1))
    }
    pub fn nozzle(pos: V2, aim: V2) -> V2 {
        let d = if aim.finite() && aim.length_sq() > 0.0001 {
            aim.normalized()
        } else {
            V2::new(1., 0.)
        };
        pos + d * REACH
    }
    /// Allocation-free finite transfer. The caller supplies one ordinary30Hz action.
    pub fn tick(&mut self, f: &mut Field, pos: V2, aim: V2, action: Action) -> usize {
        self.wait = self.wait.saturating_sub(1);
        if action == Action::None {
            self.dose_left = 16;
            self.report = Report::Idle;
            return 0;
        }
        if !pos.finite() || (action != Action::Douse && (!aim.finite() || aim.length_sq() < 0.0001))
        {
            self.report = Report::Blocked;
            return 0;
        }
        if self.wait > 0 {
            return 0;
        }
        self.wait = PERIOD;
        if action == Action::Fill && self.len == CAPACITY {
            self.report = Report::Full;
            return 0;
        }
        if matches!(action, Action::Pour | Action::Douse) && self.len == 0 {
            self.report = Report::Empty;
            return 0;
        }
        if action == Action::Pour && self.metered && self.dose_left == 0 {
            self.report = Report::DoseComplete;
            return 0;
        }
        let pouring = matches!(action, Action::Pour | Action::Douse);
        if pouring && self.pour_index(action).is_none() {
            self.report = Report::NoSelectedLiquid;
            return 0;
        }
        let tip = if action == Action::Douse {
            pos + V2::new(0., -4.)
        } else {
            Self::nozzle(pos, aim)
        };
        let (cx, cy) = (tip.x.floor() as i32, tip.y.floor() as i32);
        // Exact centre-to-centre supercover, including both cells at a corner.
        // A one-cell barrier, including a diagonal corner, is never a valid mouth.
        if !visible(f, pos, tip) {
            self.report = Report::Blocked;
            return 0;
        }
        let mut moved = 0;
        let mut report = if action == Action::Fill {
            Report::Dry
        } else {
            Report::Blocked
        };
        // Five-cell mouth, no radius search/BFS/vacuum through a pool or wall.
        // Each candidate must itself remain within reach and visible from the actor.
        let direction = if action == Action::Douse {
            V2::new(0., -1.)
        } else {
            aim.normalized()
        };
        let lateral = V2::new(-direction.y, direction.x);
        for offset in [0., -1., 1., -2., 2.] {
            if (action == Action::Pour && self.metered && moved >= self.dose_left)
                || moved == BATCH
                || action == Action::Fill && self.len == CAPACITY
                || pouring && (self.len == 0 || self.pour_index(action).is_none())
            {
                break;
            }
            let at = V2::new(cx as f32 + 0.5, cy as f32 + 0.5) + lateral * offset;
            let (x, y) = (at.x.floor() as i32, at.y.floor() as i32);
            if x < 3
                || y < 3
                || x >= W as i32 - 3
                || y >= H as i32 - 3
                || !visible(f, pos, V2::new(x as f32 + 0.5, y as f32 + 0.5))
            {
                continue;
            }
            let i = y as usize * W + x as usize;
            let cell = f.cells[i];
            if action == Action::Fill {
                if !cell.mat.liquid() {
                    continue;
                }
                // The vessel is not a magical freeze-inventory for burning/hot fuel.
                if cell.life > 0 || cell.heat >= thermal::SCALD {
                    report = Report::TooHot;
                    continue;
                }
                self.cells[self.len] = cell;
                self.len += 1;
                f.cells[i] = Cell::default();
                moved += 1;
            } else if cell.mat == Matter::Air {
                // Leave heat already present in Air in-place. A hot empty cell is not
                // silently erased; postpone release until it can accept without overflow.
                let Some(index) = self.pour_index(action) else {
                    break;
                };
                let payload = self.cells[index];
                if action == Action::Pour
                    && self.keep_water
                    && payload.mat == Matter::Water
                    && self.count(Matter::Water) <= 16
                {
                    report = Report::Reserved;
                    break;
                }
                let sum = payload.heat as u32 + cell.heat as u32;
                if sum > thermal::MAX_HEAT as u32 {
                    continue;
                }
                self.len -= 1;
                self.cells[index] = self.cells[self.len];
                self.cells[self.len] = Cell::default();
                self.next_oil = payload.mat != Matter::Oil;
                f.cells[i] = Cell {
                    heat: sum as u16,
                    ..payload
                };
                moved += 1;
            }
        }
        if action == Action::Pour && self.metered {
            self.dose_left = self.dose_left.saturating_sub(moved);
        }
        self.transferred = self.transferred.saturating_add(moved as u64);
        self.report = if moved > 0 {
            if action == Action::Fill {
                Report::Collected
            } else {
                Report::Poured
            }
        } else {
            report
        };
        moved
    }
}
/// Supercover against solid cells, endpoints included. Liquids/gases do not
/// block line of access; no accepting material from behind a thin solid plate.
pub fn visible(f: &Field, a: V2, b: V2) -> bool {
    if !a.finite() || !b.finite() {
        return false;
    }
    let (mut x, mut y) = (a.x.floor() as i32, a.y.floor() as i32);
    let (tx, ty) = (b.x.floor() as i32, b.y.floor() as i32);
    if x < 3
        || y < 3
        || x >= W as i32 - 3
        || y >= H as i32 - 3
        || tx < 3
        || ty < 3
        || tx >= W as i32 - 3
        || ty >= H as i32 - 3
    {
        return false;
    }
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let sx = if dx > 0. { 1 } else { -1 };
    let sy = if dy > 0. { 1 } else { -1 };
    let mut mx = if dx.abs() < 0.00001 {
        f32::INFINITY
    } else {
        ((if sx > 0 { x + 1 } else { x }) as f32 - a.x) / dx
    };
    let mut my = if dy.abs() < 0.00001 {
        f32::INFINITY
    } else {
        ((if sy > 0 { y + 1 } else { y }) as f32 - a.y) / dy
    };
    let ix = 1. / dx.abs();
    let iy = 1. / dy.abs();
    // Up to56px homing ray needs ceil(sqrt(2)*56)+endpoint crossings.
    // Keep a fixed96-cell ceiling; flask reach12 and contact guards stay short.
    for _ in 0..=96 {
        if f.get(x, y).solid() {
            return false;
        }
        if (x, y) == (tx, ty) {
            return true;
        }
        if (mx - my).abs() < 0.00001 {
            if f.get(x + sx, y).solid() || f.get(x, y + sy).solid() {
                return false;
            }
            x += sx;
            y += sy;
            mx += ix;
            my += iy;
        } else if mx < my {
            x += sx;
            mx += ix;
        } else {
            y += sy;
            my += iy;
        }
    }
    false
}
impl Cave {
    pub(super) fn flask_tick(&mut self, action: Action) {
        self.flask.tick(&mut self.field, self.pos, self.aim, action);
    }
}
#[cfg(test)]
#[path = "cave_flask_tests.rs"]
mod tests;
#[cfg(test)]
mod decant73_tests {
    use super::*;
    fn mix() -> Flask {
        let mut a = Flask::default();
        for (i, cell) in a.cells.iter_mut().enumerate().take(12) {
            *cell = Cell {
                mat: if i % 2 == 0 {
                    Matter::Water
                } else {
                    Matter::Oil
                },
                fuel: if i % 2 == 0 { 0 } else { 80 },
                heat: i as u16,
                ..Default::default()
            };
        }
        a.len = 12;
        a
    }
    #[test]
    fn selected_outlet_never_discards_other_layer() {
        let mut a = mix();
        a.outlet = Outlet::Water;
        let mut f = Field::empty();
        let n = a.tick(&mut f, V2::new(100., 100.), V2::new(1., 0.), Action::Pour);
        assert_eq!(n, 4);
        assert_eq!(a.count(Matter::Oil), 6);
        assert_eq!(a.count(Matter::Water), 2);
    }
    #[test]
    fn absent_selection_is_atomic() {
        let mut a = mix();
        a.outlet = Outlet::Water;
        while let Some(i) = a.contents().iter().position(|c| c.mat == Matter::Water) {
            a.len -= 1;
            a.cells[i] = a.cells[a.len];
            a.cells[a.len] = Cell::default();
        }
        let old = a.contents().to_vec();
        let mut f = Field::empty();
        assert_eq!(
            a.tick(&mut f, V2::new(100., 100.), V2::new(1., 0.), Action::Pour),
            0
        );
        assert_eq!(a.contents(), old);
        assert_eq!(a.report, Report::NoSelectedLiquid);
    }
    #[test]
    fn douse_moves_real_water_and_conserves_mass_heat_fuel() {
        let mut a = mix();
        a.outlet = Outlet::Oil;
        let before = a.enthalpy();
        let mut f = Field::empty();
        let n = a.tick(&mut f, V2::new(100., 100.), V2::new(1., 0.), Action::Douse);
        assert_eq!(n, 4);
        assert_eq!(a.count(Matter::Oil), 6);
        assert_eq!(
            a.amount() + f.cells.iter().filter(|c| c.mat.liquid()).count(),
            12
        );
        assert_eq!(
            a.enthalpy() + f.cells.iter().map(|c| c.enthalpy() as u64).sum::<u64>(),
            before
        );
        assert_eq!(f.get(100, 96), Matter::Water);
    }
    #[test]
    fn douse_is_blocked_by_cover() {
        let mut a = mix();
        let mut f = Field::empty();
        f.put(100, 98, Matter::Rock);
        let before = a.contents().to_vec();
        assert_eq!(
            a.tick(&mut f, V2::new(100., 100.), V2::new(1., 0.), Action::Douse),
            0
        );
        assert_eq!(a.contents(), before);
    }
}

#[cfg(test)]
#[path = "cave_flask74_tests.rs"]
mod tests74;
