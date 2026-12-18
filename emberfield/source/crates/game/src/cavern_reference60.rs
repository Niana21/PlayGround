//! Frozen0.60productionrasteroracle. Test-only, never included in APK.
use super::*;
pub(super) struct Cache {
    seed: Option<u32>,
    background: Vec<[u8; 3]>,
    ink: Vec<[u8; 2]>,
    ink_tags: Vec<(i32, i32)>,
    tags: Vec<(i32, i32)>,
    fire: Vec<u8>,
    shades: Vec<[u8; 3]>,
}
impl Default for Cache {
    fn default() -> Self {
        Self {
            seed: None,
            background: vec![[0; 3]; WIDTH * HEIGHT],
            ink: vec![[2; 2]; WIDTH * HEIGHT],
            ink_tags: vec![(i32::MIN, i32::MIN); WIDTH * HEIGHT],
            tags: vec![(i32::MIN, i32::MIN); WIDTH * HEIGHT],
            fire: vec![0; WIDTH * HEIGHT],
            shades: [Biome::Mine, Biome::Cistern, Biome::Cinders]
                .into_iter()
                .flat_map(|b| {
                    [
                        Matter::Air,
                        Matter::Rock,
                        Matter::Soil,
                        Matter::Sand,
                        Matter::Water,
                        Matter::Oil,
                        Matter::Wood,
                        Matter::Fire,
                        Matter::Steam,
                        Matter::Smoke,
                        Matter::Crystal,
                        Matter::Bedrock,
                        Matter::Lava,
                        Matter::Acid,
                        Matter::Sludge,
                        Matter::Blood,
                        Matter::Alcohol,
                        Matter::Gunpowder,
                    ]
                    .into_iter()
                    .flat_map(move |m| {
                        (0..5).flat_map(move |i| (0..32).map(move |l| shade(m, i, b, l)))
                    })
                })
                .collect(),
        }
    }
}
impl Cache {
    fn prepare(&mut self, game: &Cave) {
        if self.seed != Some(game.world.seed) {
            self.tags.fill((i32::MIN, i32::MIN));
            self.ink_tags.fill((i32::MIN, i32::MIN));
            self.seed = Some(game.world.seed);
        }
        self.fire.fill(0);
    }
    fn ink(&mut self, game: &Cave, x: i32, y: i32, soil: bool) -> usize {
        let i = y.rem_euclid(HEIGHT as i32) as usize * WIDTH + x.rem_euclid(WIDTH as i32) as usize;
        if self.ink_tags[i] != (x, y) {
            let b = Biome::at(y as f32);
            self.ink[i] = [
                pixel::stratum(game.world.seed, x, y, false, b) as u8,
                pixel::stratum(game.world.seed, x, y, true, b) as u8,
            ];
            self.ink_tags[i] = (x, y);
        }
        self.ink[i][usize::from(soil)] as usize
    }
    fn background(&mut self, game: &Cave, x: i32, y: i32) -> [u8; 3] {
        let i = y.rem_euclid(HEIGHT as i32) as usize * WIDTH + x.rem_euclid(WIDTH as i32) as usize;
        if self.tags[i] != (x, y) {
            self.background[i] = backdrop(game, x, y);
            self.tags[i] = (x, y);
        }
        self.background[i]
    }
}
fn mix(a: [u8; 3], b: [u8; 3], t: u16, n: u16) -> [u8; 3] {
    std::array::from_fn(|k| ((a[k] as u16 * (n - t) + b[k] as u16 * t) / n) as u8)
}
/// Actual shape bevel. All shading remains INSIDE the material silhouette.
fn stone60(g: &Cave, x: i32, y: i32, m: Matter, mut c: [u8; 3]) -> [u8; 3] {
    if !matches!(m, Matter::Rock | Matter::Soil) {
        return c;
    }
    let get = |dx, dy| g.field.get(x + dx, y + dy);
    let top = get(0, -1) == Matter::Air;
    let bottom = get(0, 1) == Matter::Air;
    let h = hash(
        g.world.seed
            ^ (x.div_euclid(3) as u32).wrapping_mul(197)
            ^ (y.div_euclid(2) as u32).wrapping_mul(7919),
    );
    let rim = match (m, Biome::at(y as f32)) {
        (Matter::Soil, _) => [130, 119, 79],
        (_, Biome::Mine) => [124, 132, 117],
        (_, Biome::Cistern) => [121, 151, 157],
        (_, Biome::Cinders) => [145, 125, 137],
    };
    if top {
        c = mix(c, rim, if h.is_multiple_of(5) { 1 } else { 2 }, 5);
    } else if get(0, -2) == Matter::Air && h % 5 < 2 {
        c = mix(c, rim, 1, 7);
    } else if bottom || get(1, 0) == Matter::Air {
        c = c.map(|v| (v as u16 * 72 / 100) as u8);
    } else if get(-1, 0) == Matter::Air && h % 7 < 4 {
        c = mix(c, rim, 1, 8);
    }
    // Short overhead shelter shadow, not a global black contour or fake cavity.
    if get(0, -1).solid() && get(-1, 0) == Matter::Air && get(-1, -2).solid() {
        c = c.map(|v| (v as u16 * 86 / 100) as u8);
    }
    if [get(0, -1), get(1, 0), get(-1, 0)].contains(&Matter::Water) {
        c = look57::water_stain(c);
    } else {
        c = look57::chemical_stain(g, x, y, get(0, -1), get(-1, 0), get(1, 0), c);
    }
    // Keep geological deposits readable but stop uniformly bright grit.
    use cave::habitat::{Deposit, deposit};
    let shift = match deposit(g.world.seed, x, y) {
        Deposit::Clay => (6_i16, 0, -2),
        Deposit::Humus => (-7, 1, -3),
        Deposit::Salt => (2, 4, 8),
        Deposit::Sulfur => (7, 6, -5),
        Deposit::Gold | Deposit::Coal => {
            look57::vein_glint(g, x, y, deposit(g.world.seed, x, y) == Deposit::Gold)
        }
        _ => (0, 0, 0),
    };
    c = [
        (c[0] as i16 + shift.0).clamp(0, 255) as u8,
        (c[1] as i16 + shift.1).clamp(0, 255) as u8,
        (c[2] as i16 + shift.2).clamp(0, 255) as u8,
    ];
    c
}
pub(super) fn draw(game: &Cave, cam: V2, bytes: &mut [u8], cache: &mut Cache) {
    cache.prepare(game);
    let mut p = Paint::new(bytes);
    let ox = cam.x.round() as i32 - WIDTH as i32 / 2;
    let oy = cam.y.round() as i32 - HEIGHT as i32 / 2;
    let mut lights = [(0, 0); 24];
    let mut light_count = 0;
    for yy in (0..HEIGHT as i32).step_by(4) {
        for xx in (0..WIDTH as i32).step_by(4) {
            if light_count < 24 && game.field.hot(ox + xx, oy + yy) {
                lights[light_count] = (ox + xx, oy + yy);
                light_count += 1;
            }
        }
    }
    // Soft radial max-union: bounded24 lights, never additive washout.
    for &(lx, ly) in &lights[..light_count] {
        let cx = lx - ox;
        let cy = ly - oy;
        for y in (cy - 29).max(0)..=(cy + 29).min(HEIGHT as i32 - 1) {
            let dy = y - cy;
            for x in (cx - 29).max(0)..=(cx + 29).min(WIDTH as i32 - 1) {
                let dx = x - cx;
                if dx * dx + dy * dy < 900 {
                    let at = y as usize * WIDTH + x as usize;
                    cache.fire[at] =
                        cache.fire[at].max(((900 - dx * dx - dy * dy) * 255 / 900) as u8);
                }
            }
        }
    }
    for y in 0..HEIGHT as i32 {
        for x in 0..WIDTH as i32 {
            let wx = ox + x;
            let wy = oy + y;
            let mat = game.field.get(wx, wy);
            if mat == Matter::Air {
                p.dot(x, y, cache.background(game, wx, wy));
                continue;
            }
            let exposed = game.field.get(wx, wy - 1) == Matter::Air;
            let side = game.field.get(wx - 1, wy) == Matter::Air;
            let right = game.field.get(wx + 1, wy) == Matter::Air;
            let underside = game.field.get(wx, wy + 1) == Matter::Air;
            let body = if matches!(mat, Matter::Rock | Matter::Soil) {
                cache.ink(game, wx, wy, mat == Matter::Soil)
            } else {
                2
            };
            let mut index = pixel::rim(
                game.world.seed,
                wx,
                wy,
                [exposed, side, right, underside],
                body,
            );
            if mat == Matter::Sand {
                index = sand_index(game.world.seed, wx, wy, exposed, side, underside);
            }
            if mat == Matter::Wood {
                index = wood_index(game, wx, wy, exposed);
            }
            if mat.liquid() {
                index = liquid_index(game, wx, wy, mat, exposed);
            }
            if matches!(mat, Matter::Crystal | Matter::Bedrock) {
                index = mineral_index(game.world.seed, wx, wy, mat, exposed);
            }
            if matches!(mat, Matter::Steam | Matter::Smoke) {
                index = gas_index(game.world.seed, wx, wy, game.tick, mat == Matter::Steam);
            }
            if mat == Matter::Fire {
                index = flame_index(wx, wy, game.tick);
            }
            let dx = wx as f32 - game.pos.x;
            let dy = wy as f32 - game.pos.y;
            let mut hero = ((1. - ((dx * dx + dy * dy) / 18000.).min(1.)) * 31.) as usize;
            // Mirrored from the 77 solid-light floor: shadow stays in the air.
            if mat.solid() {
                let far = ((1. - ((dx * dx + dy * dy) / 64000.).min(1.)) * 22.) as usize;
                hero = hero.max(far).max(13);
            }
            let fire = cache.fire[y as usize * WIDTH + x as usize];
            let level = hero.max(fire as usize * 31 / 255).min(31);
            let biome = match Biome::at(wy as f32) {
                Biome::Mine => 0,
                Biome::Cistern => 1,
                Biome::Cinders => 2,
            };
            let mut color = cache.shades[((biome * 18 + mat as usize) * 5 + index) * 32 + level];
            color = province55::depth_color(wy, mat, index, level, color);
            color = province55::skin(game.world.seed, wx, wy, mat, color);
            if fire > 0 && !matches!(mat, Matter::Fire | Matter::Crystal) {
                color[0] = color[0].saturating_add(fire / 22);
                color[1] = color[1].saturating_add(fire / 60);
            }
            let color = material_finish(game, wx, wy, mat, color);
            let color = if mat.liquid() {
                look57::translucent_liquid(game, wx, wy, mat, color)
            } else {
                color
            };
            p.dot(x, y, surface54::skin(game, wx, wy, mat, color));
        }
    }
}

fn material_finish(game: &Cave, x: i32, y: i32, mat: Matter, mut color: [u8; 3]) -> [u8; 3] {
    color = stone60(game, x, y, mat, color);
    let heat = game.field.heat_at(x, y);
    // Readable thermal warning on surfaces, not a fake Celsius scale.
    if !matches!(
        mat,
        Matter::Air | Matter::Fire | Matter::Steam | Matter::Smoke | Matter::Bedrock
    ) && heat >= 112
    {
        let glow = ((heat - 112) / 6).min(80) as u8;
        color[0] = color[0].saturating_add(glow);
        color[1] = color[1].saturating_add(glow / 4);
        color[2] = color[2].saturating_sub(glow / 5);
    }
    if matches!(mat, Matter::Wood | Matter::Oil | Matter::Sludge) && game.field.hot(x, y) {
        let pulse = if (x + y + game.tick as i32 / 4).rem_euclid(5) < 2 {
            35
        } else {
            18
        };
        color[0] = color[0].saturating_add(pulse);
        color[1] = color[1].saturating_add(pulse / 3);
    }
    if matches!(mat, Matter::Steam | Matter::Smoke) {
        let bg = backdrop(game, x, y);
        let alpha = if mat == Matter::Steam {
            if game.field.scalding(x, y) { 170 } else { 125 }
        } else {
            95
        };
        for k in 0..3 {
            color[k] = ((color[k] as u16 * alpha + bg[k] as u16 * (255 - alpha)) / 255) as u8;
        }
    }
    color
}
