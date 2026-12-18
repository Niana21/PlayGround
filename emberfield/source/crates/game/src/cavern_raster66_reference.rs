//! Frozen published66 terrain function; test-only comparison.
use super::*;
pub(super) fn draw_terrain(game: &Cave, cam: V2, bytes: &mut [u8], cache: &mut DrawCache) {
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
        let mut province_row = None;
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
            if wy >= emberfield_sim::cave_world::GRID_TOP as i32
                && matches!(mat, Matter::Rock | Matter::Soil | Matter::Sand)
            {
                let row =
                    province_row.get_or_insert_with(|| cache.province_row(game.world.seed, wy));
                color = row.apply(wx, color);
            }
            if fire > 0 && !matches!(mat, Matter::Fire | Matter::Crystal) {
                color[0] = color[0].saturating_add(fire / 22);
                color[1] = color[1].saturating_add(fire / 60);
            }
            let deposit = if matches!(mat, Matter::Rock | Matter::Soil) {
                Some(cache.deposit_at(wx, wy))
            } else {
                None
            };
            let color = material_finish_with_deposit(game, wx, wy, mat, color, deposit);
            p.dot(x, y, surface54::skin(game, wx, wy, mat, color));
        }
    }
}
