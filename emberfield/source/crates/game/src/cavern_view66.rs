//! Shared object art. Live67 uses a pixel mask; unmasked66 path retained for regression audits.
//! No remembered object positions; reads current terrain each drawn frame.
use super::*;
#[cfg(test)]
#[path = "cavern_view_reference65.rs"]
mod reference65;
const MARGIN: i32 = 20;
use cave::sight::clear;
/// Screen rejection happens before terrain sampling. Endpoint checks plus the
/// same bounded sampled-ray contract used by enemy perception.
pub(super) fn visible(g: &Cave, at: V2, origin: (i32, i32)) -> bool {
    if !at.finite() || !g.pos.finite() {
        return false;
    }
    let x = at.x - origin.0 as f32;
    let y = at.y - origin.1 as f32;
    if x < -MARGIN as f32
        || y < -MARGIN as f32
        || x >= (WIDTH as i32 + MARGIN) as f32
        || y >= (HEIGHT as i32 + MARGIN) as f32
    {
        return false;
    }
    clear(&g.field, g.pos, at)
}
/// Clip the short decorative aim line as soon as real cover begins; never
/// resume the line in air on the far side. Not a ballistic prediction.
pub(super) fn warning_tip(f: &cave::Field, start: V2, direction: V2) -> V2 {
    if !start.finite() || !direction.finite() {
        return start;
    }
    let mut tip = start;
    let direction = direction.normalized();
    for i in 1..=22 {
        let next = start + direction * i as f32;
        if !cave::flask::visible(f, tip, next) {
            break;
        }
        tip = next;
    }
    tip
}

/// A pixel-masked draw must NOT wait until an object's centre clears cover.
/// Screen rejection only; individual pixels (including UI bars) are masked.
fn candidate(p: &Paint, g: &Cave, at: V2, origin: (i32, i32)) -> bool {
    if p.visibility.is_none() {
        return visible(g, at, origin);
    }
    at.finite()
        && at.x - (origin.0 as f32) >= -32.
        && at.y - (origin.1 as f32) >= -32.
        && at.x - (origin.0 as f32) < WIDTH as f32 + 32.
        && at.y - (origin.1 as f32) < HEIGHT as f32 + 32.
}

/// Shared by the live raster and exact-pixel integration tests.
#[cfg(test)]
pub(super) fn draw<'a>(p: &mut Paint<'a>, game: &'a Cave, ox: i32, oy: i32) {
    draw_style(p, game, ox, oy, false);
}
pub(super) fn draw_current<'a>(p: &mut Paint<'a>, game: &'a Cave, ox: i32, oy: i32) {
    draw_style(p, game, ox, oy, true);
}
fn draw_style<'a>(p: &mut Paint<'a>, game: &'a Cave, ox: i32, oy: i32, current: bool) {
    let prop = |p: &mut Paint, at, kind| {
        if current {
            style76::prop(p, at, kind);
        } else {
            art52::prop(p, at, kind);
        }
    };
    let project = |a: V2| ((a.x.round() as i32 - ox), (a.y.round() as i32 - oy));
    // Only meaningful actors/rewards/effects are view-gated, not terrain art.
    let clip = p.terrain_clip;
    let previous_floor = p.visibility_floor;
    p.terrain_clip = Some((&game.field, ox, oy));
    for (i, r) in game.world.seals.iter().enumerate() {
        if game.relics[i] || !candidate(p, game, *r, (ox, oy)) {
            continue;
        }
        let (x, y) = project(*r);
        let by = if (game.tick / 15).is_multiple_of(2) {
            0
        } else {
            1
        };
        prop(p, (x, y + by), 2 + i);
    }
    for bench in &game.world.benches {
        if !candidate(p, game, *bench, (ox, oy)) {
            continue;
        }
        let (bx, by) = project(*bench);
        prop(p, (bx, by), 1);
    }
    for offer in &game.offers {
        if offer.taken || offer.price > 0 || !candidate(p, game, offer.pos, (ox, oy)) {
            continue;
        }
        let (x, y) = project(offer.pos);
        prop(
            p,
            (x, y),
            match offer.name {
                "РОДНИК" => 7,
                "СОСУД" => 8,
                _ => 9,
            },
        );
    }
    // One actually retained previous wand; the same per-pixel reveal policy as finds.
    if let Some((at, wand)) = &game.exchange
        && candidate(p, game, *at, (ox, oy))
    {
        let kind = if wand.maximum > 140. {
            8
        } else if wand.delay < 0.1 {
            9
        } else {
            7
        };
        prop(p, project(*at), kind);
    }
    // One big chest in three stays a chest; the rest of the caches render as
    // small field stashes, so the caves are not wallpapered with big chests.
    for (ci, cache) in game.world.caches.iter().enumerate() {
        if !cache.taken && candidate(p, game, cache.pos, (ox, oy)) {
            let (x, y) = project(cache.pos);
            prop(p, (x, y), if ci % 3 == 2 { 11 } else { 0 });
        }
    }
    let (ex, ey) = project(game.world.exit);
    let open = game.relics.iter().all(|v| *v);
    if candidate(p, game, game.world.exit, (ox, oy)) {
        prop(p, (ex, ey), if open { 6 } else { 5 });
    }

    for foe in &game.foes {
        if foe.hp <= 0. || !candidate(p, game, foe.pos, (ox, oy)) {
            continue;
        }
        let (x, y) = project(foe.pos);
        // Do not leave a floating health/status/warning marker above a body
        // that is still behind the corner. Sprite fragments reveal first.
        let info_visible = p.visibility.is_none() || p.pixel_alpha(x, y) >= 128;
        if foe.warning > 0. && info_visible {
            let end = view66::warning_tip(&game.field, foe.pos, foe.locked_aim);
            let (xx, yy) = project(end);
            p.line(x, y, xx, yy, [126, 90, 61]);
            p.dot(xx, yy, [230, 172, 103]);
            p.line(x - 2, y - 12, x + 2, y - 12, [222, 164, 105]);
        }
        if foe.flash > 0. && info_visible {
            p.line(x - 3, y - 9, x + 3, y - 9, [220, 197, 145]);
        }

        if current {
            style76::enemy(p, game, foe, (x, y));
        } else {
            if x >= -14 && y >= -14 && x < WIDTH as i32 + 14 && y < HEIGHT as i32 + 14 {
                art52::enemy(
                    p,
                    (x, y),
                    foe.kind,
                    look57::enemy_clock(foe, game.tick, game.world.seed),
                    Biome::at(foe.origin.y),
                    foe.flash > 0.,
                );
            }
            graphics74::anatomy(p, foe, (x, y), game.tick);
        }
        let stain = foe.coating;
        if stain.on_fire() {
            let phase = (game.tick / 3 + (foe.origin.x as u32) % 3) % 3;
            for (dx, dy) in [(-3, 2), (2, -2), (0, -5)] {
                p.dot(x + dx, y + dy - phase as i32, [238, 151, 69]);
                p.dot(x + dx, y + dy - 1 - phase as i32, [245, 198, 104]);
            }
        } else if !current && stain.wet > 0.2 {
            p.dot(x - 3, y + 3, [78, 161, 181]);
            p.dot(x + 3, y - 2, [126, 195, 197]);
        } else if !current && stain.oil > 0.1 {
            p.dot(x - 3, y + 3, [145, 99, 155]);
            p.dot(x + 3, y - 2, [165, 126, 167]);
        }
        if !stain.name().is_empty() && info_visible {
            let color = if stain.on_fire() {
                [226, 151, 81]
            } else if stain.wet > 0.2 {
                [93, 175, 185]
            } else {
                [163, 119, 167]
            };
            p.line(x - 3, y - 13, x + 3, y - 13, color);
        }
        if (foe.flash > 0. || !foe.coating.name().is_empty()) && info_visible {
            p.line(x - 5, y - 11, x + 5, y - 11, [44, 53, 54]);
            let width = (foe.hp
                / (cave::creatures::health(foe.kind) + (game.depth - 1).min(6) as f32 * 2.))
                .clamp(0., 1.)
                * 10.;
            p.line(
                x - 5,
                y - 11,
                x - 5 + width.round() as i32,
                y - 11,
                [167, 182, 140],
            );
        }
    }
    for shot in &game.shots {
        if !candidate(p, game, shot.pos, (ox, oy)) {
            continue;
        }
        // Critical visible threats do not spend165ms barely readable in a new
        // corner reveal. A zero mask remains ZERO: no wall-through tracer.
        p.visibility_floor = if shot.hostile {
            176
        } else if shot.kind == 2 {
            128
        } else {
            0
        };
        let (x, y) = project(shot.pos);
        if shot.kind == 2 {
            prop(p, (x, y), 11);
            let urgency = shot.life < 0.4;
            let period = if urgency { 2 } else { 6 };
            p.dot(
                x,
                y - 2,
                if game.tick % period < period / 2 {
                    [239, 190, 103]
                } else {
                    [181, 114, 68]
                },
            );
            // Tiny fuse, not a promise of a full ballistic trajectory preview.
            let remaining = (shot.life / 1.45).clamp(0., 1.);
            p.line(x - 2, y + 3, x + 2, y + 3, [38, 44, 48]);
            p.line(
                x - 2,
                y + 3,
                x - 2 + (remaining * 4.).round() as i32,
                y + 3,
                if urgency {
                    [211, 127, 89]
                } else {
                    [171, 153, 109]
                },
            );
            continue;
        }
        if current {
            style76::shot(p, game, shot, (ox, oy));
        } else {
            graphics74::flight(p, shot, (x, y));
            let tail = shot.pos - shot.vel.normalized() * 4.;
            let (xx, yy) = project(tail);
            p.line(
                xx,
                yy,
                x,
                y,
                if shot.hostile {
                    [120, 180, 127]
                } else if shot.kind == 1 {
                    [221, 131, 72]
                } else {
                    [127, 181, 172]
                },
            );
            if shot.hostile {
                p.dot(x, y, [177, 212, 147]);
            } else {
                prop(p, (x, y), 10);
            }
        }
    }
    p.visibility_floor = 0;
    for mote in &game.motes {
        if !candidate(p, game, mote.pos, (ox, oy)) {
            continue;
        }
        let (x, y) = project(mote.pos);
        if current {
            style76::mote(p, mote, (ox, oy));
        } else {
            p.dot(
                x,
                y,
                match mote.kind {
                    1 => [213, 136, 73],
                    2 => [211, 175, 103],
                    3 => [126, 185, 132],
                    4 => [199, 170, 103],
                    _ => [129, 128, 101],
                },
            );
        }
    }
    // No fullscreen flash or random camera shake: small, bounded authored cues.
    for cue in &game.feedback.cues {
        if current && p.quiet && cue.kind == CueKind::Land {
            continue;
        }
        if p.quiet
            && matches!(
                cue.kind,
                CueKind::Cast
                    | CueKind::Hit
                    | CueKind::Damage
                    | CueKind::Cache
                    | CueKind::Seal
                    | CueKind::Rest
                    | CueKind::Step
                    | CueKind::Splash
                    | CueKind::Bubble
            )
        {
            continue;
        }
        if !candidate(p, game, cue.pos, (ox, oy)) {
            continue;
        }
        if current
            && (style76::cue(p, game, cue, (ox, oy)) || effects77::cue(p, game, cue, (ox, oy)))
        {
            continue;
        }
        if graphics73::cue(p, game, cue, (ox, oy)) {
            continue;
        }
        let (x, y) = project(cue.pos);
        let age = 1. - cue.remaining / cue.duration;
        let (radius, color) = match cue.kind {
            CueKind::Cast => (2, [222, 201, 151]),
            CueKind::Hit => (2 + (age * 3.) as i32, [208, 193, 145]),
            CueKind::Blast => (3 + (age * 14.) as i32, [194, 145, 94]),
            CueKind::Damage => (6 + (age * 5.) as i32, [176, 112, 101]),
            CueKind::Cache => (3 + (age * 8.) as i32, [185, 167, 108]),
            CueKind::Seal => (4 + (age * 12.) as i32, [133, 181, 166]),
            CueKind::Land => (3 + (age * 5.) as i32, [111, 120, 113]),
            CueKind::Step => (2 + (age * 2.) as i32, [93, 108, 101]),
            CueKind::Splash => (2 + (age * 7.) as i32, [82, 146, 158]),
            CueKind::Bubble => (1, [107, 167, 174]),
            CueKind::Rest => (4 + (age * 10.) as i32, [150, 177, 136]),
        };
        let fade = (0.55 + 0.45 * (1. - age)).clamp(0., 1.);
        let color = color.map(|v| (v as f32 * fade) as u8);
        if cue.kind == CueKind::Blast {
            draw_blast_wave(p, cue, (x, y), age, color);
        } else if cue.kind == CueKind::Land {
            p.line(x - radius, y, x - 2, y, color);
            p.line(x + 2, y, x + radius, y, color);
        } else {
            for (dx, dy) in [(radius, 0), (-radius, 0), (0, radius), (0, -radius)] {
                p.dot(x + dx, y + dy, color);
                if radius > 3 {
                    p.dot(x + dx - dy.signum(), y + dy + dx.signum(), color);
                }
            }
        }
    }
    p.terrain_clip = clip;
    p.visibility_floor = previous_floor;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Cave {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.pos = V2::new(100.5, 100.5);
        g
    }
    fn frame(g: &Cave) -> Vec<u8> {
        let mut bytes = vec![19; WIDTH * HEIGHT * 4];
        let mut p = Paint::new(&mut bytes);
        art52::emissives(&mut p, g, 0, 0);
        draw(&mut p, g, 0, 0);
        assert!(
            p.terrain_clip.is_none(),
            "hero must not inherit object mask"
        );
        bytes
    }
    #[test]
    fn solid_endpoints_and_one_cell_walls_hide_anchors() {
        let mut g = scene();
        let at = V2::new(140.5, 100.5);
        assert!(visible(&g, at, (0, 0)));
        for x in [100, 120, 140] {
            g.field.put(x, 100, Matter::Rock);
            assert!(!visible(&g, at, (0, 0)), "wall x={x}");
            g.field.put(x, 100, Matter::Air);
        }
    }
    #[test]
    fn corner_sampling_agrees_with_enemy_perception() {
        let mut g = scene();
        let at = V2::new(110.5, 110.5);
        assert!(visible(&g, at, (0, 0)));
        for (x, y) in [(101, 100), (100, 101)] {
            g.field.put(x, y, Matter::Rock);
            assert_eq!(
                visible(&g, at, (0, 0)),
                cave::sight::clear(&g.field, g.pos, at)
            );
            g.field.put(x, y, Matter::Air);
        }
    }
    #[test]
    fn visibility_handles_vertical_horizontal_same_cell_and_all_octants() {
        let g = scene();
        for dx in [-60., 0., 60.] {
            for dy in [-60., 0., 60.] {
                let at = g.pos + V2::new(dx, dy);
                assert!(clear(&g.field, g.pos, at), "{dx}/{dy}");
                assert!(clear(&g.field, at, g.pos));
            }
        }
    }
    #[test]
    fn rendering_visibility_is_not_the_short_flask_nozzle_range() {
        let mut g = scene();
        g.pos = V2::new(20.5, 20.5);
        assert!(visible(&g, V2::new(380.5, 210.5), (0, 0)));
        assert!(!cave::flask::visible(
            &g.field,
            g.pos,
            V2::new(380.5, 210.5)
        ));
    }
    #[test]
    fn liquids_gases_are_not_solid_walls_and_terrain_edits_are_immediate() {
        let mut g = scene();
        let at = V2::new(140.5, 100.5);
        for m in [
            Matter::Rock,
            Matter::Soil,
            Matter::Wood,
            Matter::Sand,
            Matter::Crystal,
            Matter::Bedrock,
            Matter::Water,
            Matter::Oil,
            Matter::Steam,
            Matter::Smoke,
            Matter::Fire,
            Matter::Air,
        ] {
            g.field.put(120, 100, m);
            assert_eq!(visible(&g, at, (0, 0)), !m.solid(), "{m:?}");
        }
    }
    #[test]
    fn invalid_offscreen_and_extreme_targets_are_rejected() {
        let mut g = scene();
        for at in [
            V2::new(f32::NAN, 0.),
            V2::new(f32::INFINITY, 20.),
            V2::new(1e30, 1e30),
            V2::new(-30., 100.),
            V2::new(420., 100.),
        ] {
            assert!(!visible(&g, at, (0, 0)));
        }
        assert!(!clear(&g.field, g.pos, V2::new(1100., 1600.)));
        g.pos.x = f32::NAN;
        assert!(!visible(&g, V2::new(100., 100.), (0, 0)));
    }
    #[test]
    fn hidden_object_layer_including_lights_status_and_warnings_draws_nothing() {
        let mut g = scene();
        let at = V2::new(140.5, 100.5);
        g.world.seals = [at; 3];
        g.world.benches = vec![at];
        g.world.exit = at;
        for c in &mut g.world.caches {
            c.pos = at;
            c.taken = false;
        }
        for o in &mut g.offers {
            o.pos = at;
            o.price = 0;
            o.taken = false;
        }
        g.foes.truncate(1);
        let f = &mut g.foes[0];
        f.pos = at;
        f.warning = 0.5;
        f.flash = 0.1;
        f.coating.burning = 2.;
        f.locked_aim = V2::new(-1., 0.);
        g.shots.push(cave::Shot {
            pos: at,
            vel: V2::new(-30., 0.),
            kind: 0,
            hostile: false,
            life: 1.,
            damage: 9.,
            bounced: 0,
            flight: Default::default(),
            hit_mask: 0,
        });
        g.feedback.push(at, CueKind::Hit);
        // Includes the light source's own halo before the meaningful layer.
        g.field.rect(120, 3, 1, 210, Matter::Bedrock);
        assert_eq!(frame(&g), vec![19; WIDTH * HEIGHT * 4]);
        let before = g.field.cells.clone();
        g.field.rect(120, 85, 1, 32, Matter::Air);
        assert_ne!(frame(&g), vec![19; WIDTH * HEIGHT * 4]);
        g.field.rect(120, 85, 1, 32, Matter::Bedrock);
        assert_eq!(g.field.cells, before);
        assert_eq!(frame(&g), vec![19; WIDTH * HEIGHT * 4]);
    }
    #[test]
    fn sprite_lines_and_dots_cannot_overpaint_surviving_solid_terrain() {
        let mut g = scene();
        g.field.rect(110, 80, 2, 40, Matter::Rock);
        let mut bytes = vec![27; WIDTH * HEIGHT * 4];
        let mut p = Paint::new(&mut bytes);
        p.terrain_clip = Some((&g.field, 0, 0));
        art52::prop(&mut p, (105, 100), 0);
        p.line(99, 100, 115, 100, [230; 3]);
        p.dot(110, 101, [240; 3]);
        for y in 80..120 {
            for x in 110..112 {
                assert_eq!(
                    &bytes[(y * WIDTH + x) * 4..(y * WIDTH + x) * 4 + 4],
                    &[27; 4]
                );
            }
        }
        assert_ne!(
            &bytes[(100 * WIDTH + 105) * 4..(100 * WIDTH + 105) * 4 + 4],
            &[27; 4]
        );
    }
    #[test]
    fn warning_line_stops_at_cover_without_resuming_behind_it() {
        let mut g = scene();
        g.field.put(110, 100, Matter::Rock);
        let tip = warning_tip(&g.field, g.pos, V2::new(1., 0.));
        assert!(tip.x < 110.);
        assert!(tip.x >= 109.);
        g.field.put(110, 100, Matter::Air);
        assert_eq!(
            warning_tip(&g.field, g.pos, V2::new(1., 0.)),
            g.pos + V2::new(22., 0.)
        );
    }
    #[test]
    fn world_locked_clipping_uses_camera_origin_not_screen_cell_coordinates() {
        let mut g = scene();
        g.field.put(510, 600, Matter::Rock);
        let mut bytes = vec![27; WIDTH * HEIGHT * 4];
        let mut p = Paint::new(&mut bytes);
        p.terrain_clip = Some((&g.field, 500, 500));
        p.dot(10, 100, [200; 3]);
        p.dot(11, 100, [200; 3]);
        assert_eq!(bytes[(100 * WIDTH + 10) * 4], 27);
        assert_eq!(bytes[(100 * WIDTH + 11) * 4], 200);
    }
}
#[cfg(test)]
mod comparisons {
    use super::*;
    fn scene(mode: usize) -> (Cave, (i32, i32)) {
        let mut g = Cave::new([0, 42, 778, 123456][mode % 4]);
        if mode < 4 {
            g.pos = g.world.rooms[[8, 26, 48, 78][mode]].center;
        } else {
            g.field = cave::Field::empty();
            g.pos = V2::new(600.5, 600.5);
            if mode == 5 {
                g.field.rect(620, 490, 1, 220, Matter::Bedrock);
            }
            let template = g.foes[0];
            g.foes = (0..64)
                .map(|i| {
                    let mut a = template;
                    a.pos = g.pos + V2::new(30. + (i % 8) as f32 * 14., (i / 8) as f32 * 12. - 40.);
                    a.warning = 0.4;
                    a.flash = 0.1;
                    a
                })
                .collect();
        }
        let cam = camera_at(g.pos);
        let origin = (
            cam.x.round() as i32 - WIDTH as i32 / 2,
            cam.y.round() as i32 - HEIGHT as i32 / 2,
        );
        (g, origin)
    }
    #[test]
    fn unobstructed65_pixels_change_only_inside_documented74_anatomy_and_are_read_only() {
        let (mut g, origin) = scene(4);
        // Put every offscreen object outside the canvas; all visible enemies
        // and warnings are unobstructed. 74 explicitly adds anatomy inside a10x8 envelope.
        g.world.seals = [V2::new(20., 20.); 3];
        g.world.exit = V2::new(20., 20.);
        g.world.benches.clear();
        g.offers.clear();
        g.world.caches.clear();
        let before = (g.tick, g.field.turn, g.pos, g.aim, g.gold);
        let cells = g.field.cells.clone();
        let mut old = vec![19; WIDTH * HEIGHT * 4];
        let mut new = old.clone();
        reference65::draw(&mut Paint::new(&mut old), &g, origin.0, origin.1);
        draw(&mut Paint::new(&mut new), &g, origin.0, origin.1);
        let mut changed = 0;
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let a = (y * WIDTH + x) * 4;
                if old[a..a + 4] != new[a..a + 4] {
                    changed += 1;
                    assert!(
                        g.foes.iter().any(|f| {
                            let fx = f.pos.x.round() as i32 - origin.0;
                            let fy = f.pos.y.round() as i32 - origin.1;
                            (x as i32 - fx).abs() <= 10 && (y as i32 - fy).abs() <= 8
                        }),
                        "unintended art change at{x},{y}"
                    );
                }
            }
        }
        assert!(changed > 0);
        assert_eq!(before, (g.tick, g.field.turn, g.pos, g.aim, g.gold));
        assert_eq!(g.field.cells, cells);
    }
    #[test]
    #[ignore = "paired optimized CPU kernel measurement, not phone/FPS"]
    fn paired_object_layer_cpu66() {
        use std::{hint::black_box, time::Instant};
        let mut rows = vec![];
        for mode in 0..6 {
            let (g, origin) = scene(mode);
            let mut bytes = vec![19; WIDTH * HEIGHT * 4];
            let mut old = vec![];
            let mut new = vec![];
            let mut run = |current: bool| {
                let t = Instant::now();
                for _ in 0..40 {
                    let mut p = Paint::new(black_box(&mut bytes));
                    if current {
                        draw(&mut p, black_box(&g), origin.0, origin.1);
                    } else {
                        reference65::draw(&mut p, black_box(&g), origin.0, origin.1);
                    }
                    black_box(&p.data);
                }
                t.elapsed().as_secs_f64() * 1000. / 40.
            };
            run(false);
            run(true);
            for i in 0..15 {
                if i % 2 == 0 {
                    old.push(run(false));
                    new.push(run(true));
                } else {
                    new.push(run(true));
                    old.push(run(false));
                }
            }
            let pct = |a: &[f64], p: usize| {
                let mut a = a.to_vec();
                a.sort_by(f64::total_cmp);
                a[(a.len() - 1) * p / 100]
            };
            rows.push(
                serde_json::json!({"mode":mode,"seed":g.world.seed,"enemies":g.foes.len(),
                "old_ms":old,"new_ms":new,"old_p50_ms":pct(&old,50),"new_p50_ms":pct(&new,50),
                "old_p95_ms":pct(&old,95),"new_p95_ms":pct(&new,95)}),
            );
        }
        let path = std::env::var("EMBERFIELD_VIEW_AUDIT66").expect("output path");
        let report = serde_json::json!({"status":"PASS","scope":"paired meaningful-object draw kernel, 4 generated views + 64 actors in open/covered synthetic arena; not full frame, GPU, phone or FPS","samples_per_scene":15,"frames_per_sample":40,"scenes":rows});
        std::fs::write(path, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
        eprintln!("VIEW66_CPU_PASS {report}");
    }
}
