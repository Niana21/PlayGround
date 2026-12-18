//! Bounded underground habitat rules. Moisture/deposits, not uniform green carpet.
//! Fissure groves are rare upper niches; lower forms represent fungal/heterotrophic
//! colonies, not photosynthetic grass surviving without light.
use super::*;
use crate::cave_world::geology::noise;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Form {
    #[default]
    Fissure,
    Pale,
    Blue,
    Amber,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deposit {
    Stone,
    Clay,
    Humus,
    Salt,
    Sulfur,
    Gold,
    Coal,
}
pub fn deposit(seed: u32, x: i32, y: i32) -> Deposit {
    let v = noise(seed ^ 0x434c4159, x, y, 79, 61);
    if y >= crate::cave_world::GRID_TOP as i32
        && crate::cave_world::Province::at(seed, x, y) == crate::cave_world::Province::Mycelium
        && v > 290
    {
        return Deposit::Humus;
    }
    let base = if y > (crate::cave_world::GRID_TOP + 2 * crate::cave_world::LAYER_HEIGHT) as i32
        && v > 580
    {
        Deposit::Sulfur
    } else if v < 300 {
        Deposit::Salt
    } else if v > 540 {
        Deposit::Clay
    } else if v > 385 {
        Deposit::Humus
    } else {
        Deposit::Stone
    };
    // Mine-wall veins (Noita coalmine carries gold and coal in the rock).
    // They reclassify plain stone only: humus/salt/sulfur/clay patches and the
    // flora/colony thresholds that read them stay byte-identical.
    if base == Deposit::Stone
        && y >= crate::cave_world::GRID_TOP as i32
        && y < (crate::cave_world::GRID_TOP + crate::cave_world::LAYER_HEIGHT) as i32
    {
        if noise(seed ^ 0x474f4c44, x, y, 47, 37) > 820 {
            return Deposit::Gold;
        }
        if noise(seed ^ 0x434f414c, x, y, 61, 53) > 790 {
            return Deposit::Coal;
        }
    }
    base
}
pub fn damp(f: &Field, x: i32, y: i32) -> bool {
    // Sparse probes, bounded radius. No infinite source or far-away lake aura.
    [-12, -6, 0, 6, 12].iter().any(|dx| {
        [-5, -1, 3, 7]
            .iter()
            .any(|dy| f.get(x + dx, y + dy) == Matter::Water)
    })
}
pub fn form(seed: u32, x: i32, y: i32) -> Form {
    if y < 180 {
        Form::Fissure
    } else if y > (crate::cave_world::GRID_TOP + 2 * crate::cave_world::LAYER_HEIGHT) as i32 {
        Form::Amber
    } else if crate::cave_world::Province::at(seed, x, y) == crate::cave_world::Province::Mycelium
        || noise(seed ^ 0x424c5545, x, y, 120, 90) > 470
    {
        Form::Blue
    } else {
        Form::Pale
    }
}
/// Sunlit growth requires an actual open column, not merely a small y value.
/// Generation/ecological placement only: bounded180cell check, never renderer.
pub fn form_at(f: &Field, seed: u32, x: i32, y: i32) -> Form {
    let base = form(seed, x, y);
    if base == Form::Fissure && (6..y).any(|yy| f.get(x, yy).solid()) {
        Form::Pale
    } else {
        base
    }
}
pub fn viable(f: &Field, seed: u32, x: i32, y: i32) -> bool {
    if f.get(x, y) != Matter::Soil || f.get(x, y - 1) != Matter::Air {
        return false;
    }
    let patch = noise(seed ^ 0x45434f4c, x, y, 86, 59);
    if form_at(f, seed, x, y) == Form::Fissure {
        return patch > 340;
    }
    let wet = damp(f, x, y);
    let organic = deposit(seed, x, y) == Deposit::Humus;
    patch
        > if wet {
            365
        } else if organic {
            470
        } else {
            650
        }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColonyKind {
    Shelf,
    Threads,
    Calcite,
    Salt,
    Sulfur,
    RootCurtain,
}
#[derive(Clone, Debug)]
pub struct Colony {
    pub root: V2,
    pub normal: V2,
    pub variant: u32,
    pub kind: ColonyKind,
    pub alive: bool,
}
impl Colony {
    pub fn supported(&self, f: &Field) -> bool {
        let m = f.get(self.root.x as i32, self.root.y as i32);
        if !m.solid() {
            return false;
        }
        let at = self.root + self.normal;
        !f.get(at.x as i32, at.y as i32).solid()
    }
}
pub fn colonies(f: &Field, seed: u32) -> Vec<Colony> {
    let mut out = Vec::new();
    for y in (16..H as i32 - 16).step_by(7) {
        for x in (16..W as i32 - 16).step_by(7) {
            let m = f.get(x, y);
            if !m.solid() || m == Matter::Sand || m == Matter::Bedrock {
                continue;
            }
            let v = hash(seed ^ (x as u32).wrapping_mul(3191) ^ (y as u32).wrapping_mul(8963));
            if !v.is_multiple_of(4) {
                continue;
            }
            let Some(normal) = [V2::new(-1., 0.), V2::new(1., 0.), V2::new(0., 1.)]
                .into_iter()
                .find(|n| !f.get(x + n.x as i32, y + n.y as i32).solid())
            else {
                continue;
            };
            let wet = damp(f, x, y);
            let dep = deposit(seed, x, y);
            let kind = if wet && v & 16 == 0 {
                ColonyKind::Shelf
            } else if wet && v & 32 == 0 {
                ColonyKind::Threads
            } else if dep == Deposit::Salt {
                ColonyKind::Salt
            } else if dep == Deposit::Sulfur {
                ColonyKind::Sulfur
            } else if normal.y > 0.
                && m == Matter::Soil
                && y < (crate::cave_world::GRID_TOP + crate::cave_world::LAYER_HEIGHT) as i32
                && v.is_multiple_of(5)
            {
                ColonyKind::RootCurtain
            } else if wet || (dep == Deposit::Clay && v.is_multiple_of(3)) {
                ColonyKind::Calcite
            } else {
                continue;
            };
            out.push(Colony {
                root: V2::new(x as f32, y as f32),
                normal,
                variant: v,
                kind,
                alive: true,
            });
            if out.len() >= 900 {
                return out;
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mine_veins_stay_in_the_mine_band_and_hold_clusters() {
        let top = crate::cave_world::GRID_TOP as i32;
        let bottom = (crate::cave_world::GRID_TOP + crate::cave_world::LAYER_HEIGHT) as i32;
        for seed in [0u32, 41, 778, 123456, u32::MAX] {
            let mut special = 0;
            for y in [
                top - 40,
                top - 1,
                top,
                top + 60,
                bottom - 1,
                bottom,
                bottom + 60,
            ] {
                for x in (0..1200).step_by(3) {
                    let vein = matches!(deposit(seed, x, y), Deposit::Gold | Deposit::Coal);
                    if y < top || y >= bottom {
                        assert!(!vein, "vein outside Mine at {x},{y}");
                    } else {
                        special += usize::from(vein);
                    }
                }
            }
            assert!(special > 0, "no vein pixels anywhere for seed {seed}");
        }
        let mut edges = 0;
        for x in 10..800 {
            let a = deposit(41, x, top + 64);
            let b = deposit(41, x + 1, top + 64);
            let veinish = |d: Deposit| matches!(d, Deposit::Gold | Deposit::Coal);
            if veinish(a) != veinish(b) {
                edges += 1;
            }
        }
        assert!(edges < 80, "vein scatter {edges}");
    }
    #[test]
    fn water_has_local_not_global_influence() {
        let mut f = Field::empty();
        f.put(100, 100, Matter::Water);
        assert!(damp(&f, 106, 101));
        assert!(!damp(&f, 130, 101));
    }
    #[test]
    fn lower_world_never_classified_as_sunlit() {
        for y in [190, 400, 800, 1000] {
            for x in (10..800).step_by(13) {
                assert_ne!(form(41, x, y), Form::Fissure);
            }
        }
    }
    #[test]
    fn soil_is_not_sufficient_for_uniform_lawn() {
        let mut f = Field::empty();
        f.rect(10, 520, 800, 5, Matter::Soil);
        let n = (10..810).filter(|x| viable(&f, 41, *x, 520)).count();
        assert!(n > 0 && n < 400, "{n}");
    }
    #[test]
    fn wall_colonies_require_surface_support() {
        let mut f = Field::empty();
        f.rect(100, 50, 8, 150, Matter::Rock);
        let c = Colony {
            root: V2::new(100., 100.),
            normal: V2::new(-1., 0.),
            variant: 1,
            kind: ColonyKind::Shelf,
            alive: true,
        };
        assert!(c.supported(&f));
        f.put(100, 100, Matter::Air);
        assert!(!c.supported(&f));
    }
    #[test]
    fn coherent_deposits_have_patches_not_pixel_confetti() {
        let mut changes = 0;
        for x in 10..800 {
            if deposit(41, x, 520) != deposit(41, x + 1, 520) {
                changes += 1;
            }
        }
        assert!(changes < 70);
    }
}
