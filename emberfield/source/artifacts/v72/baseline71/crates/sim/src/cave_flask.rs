//! Finite, single-liquid carry vessel. Every admitted cell is moved verbatim.
//! No source, teleport across solids, mixing, thrown bottle or pressure solver.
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
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flask {
    cells: [Cell; CAPACITY],
    len: usize,
    pub wait: u8,
    pub report: Report,
    pub transferred: u64,
}
impl Default for Flask {
    fn default() -> Self {
        Self {
            cells: [Cell::default(); CAPACITY],
            len: 0,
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
        (self.len > 0).then(|| self.cells[0].mat)
    }
    pub fn contents(&self) -> &[Cell] {
        &self.cells[..self.len]
    }
    pub fn enthalpy(&self) -> u64 {
        self.contents().iter().map(|c| c.enthalpy() as u64).sum()
    }
    pub fn label(&self) -> String {
        format!(
            "СОСУД · {} · {}/{}",
            self.material().map_or("Пусто", Matter::name),
            self.len,
            CAPACITY
        )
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
            self.report = Report::Idle;
            return 0;
        }
        if !pos.finite() || !aim.finite() || aim.length_sq() < 0.0001 {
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
        if action == Action::Pour && self.len == 0 {
            self.report = Report::Empty;
            return 0;
        }
        let tip = Self::nozzle(pos, aim);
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
        let direction = aim.normalized();
        let lateral = V2::new(-direction.y, direction.x);
        for offset in [0., -1., 1., -2., 2.] {
            if moved == BATCH
                || action == Action::Fill && self.len == CAPACITY
                || action == Action::Pour && self.len == 0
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
                if self.material().is_some_and(|m| m != cell.mat) {
                    report = Report::OtherLiquid;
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
                let payload = self.cells[self.len - 1];
                let sum = payload.heat as u32 + cell.heat as u32;
                if sum > thermal::MAX_HEAT as u32 {
                    continue;
                }
                self.len -= 1;
                self.cells[self.len] = Cell::default();
                f.cells[i] = Cell {
                    heat: sum as u16,
                    ..payload
                };
                moved += 1;
            }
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
    for _ in 0..=64 {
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
