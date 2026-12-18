//! Frozen published65 meaningful-object draw block for pixel/CPU comparison.
use super::*;
pub(super) fn draw(p: &mut Paint, game: &Cave, ox: i32, oy: i32) {
    let project = |a: V2| ((a.x.round() as i32 - ox), (a.y.round() as i32 - oy));
    for (i, r) in game.world.seals.iter().enumerate() {
        if game.relics[i] {
            continue;
        }
        let (x, y) = project(*r);
        let by = if (game.tick / 15).is_multiple_of(2) {
            0
        } else {
            1
        };
        art52::prop(p, (x, y + by), 2 + i);
    }
    for bench in &game.world.benches {
        let (bx, by) = project(*bench);
        art52::prop(p, (bx, by), 1);
    }
    for offer in &game.offers {
        if offer.taken || offer.price > 0 {
            continue;
        }
        let (x, y) = project(offer.pos);
        art52::prop(
            p,
            (x, y),
            match offer.name {
                "РОДНИК" => 7,
                "СОСУД" => 8,
                _ => 9,
            },
        );
    }
    for cache in &game.world.caches {
        if !cache.taken {
            let (x, y) = project(cache.pos);
            art52::prop(p, (x, y), 0);
        }
    }
    let (ex, ey) = project(game.world.exit);
    let open = game.relics.iter().all(|v| *v);
    art52::prop(p, (ex, ey), if open { 6 } else { 5 });

    for foe in &game.foes {
        let (x, y) = project(foe.pos);
        if foe.warning > 0. {
            let end = foe.pos + foe.locked_aim * 22.;
            let (xx, yy) = project(end);
            p.line(x, y, xx, yy, [126, 90, 61]);
            p.dot(xx, yy, [230, 172, 103]);
            p.line(x - 2, y - 12, x + 2, y - 12, [222, 164, 105]);
        }
        if foe.flash > 0. {
            p.line(x - 3, y - 9, x + 3, y - 9, [220, 197, 145]);
        }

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
        let stain = foe.coating;
        if stain.on_fire() {
            let phase = (game.tick / 3 + (foe.origin.x as u32) % 3) % 3;
            for (dx, dy) in [(-3, 2), (2, -2), (0, -5)] {
                p.dot(x + dx, y + dy - phase as i32, [238, 151, 69]);
                p.dot(x + dx, y + dy - 1 - phase as i32, [245, 198, 104]);
            }
        } else if stain.wet > 0.2 {
            p.dot(x - 3, y + 3, [78, 161, 181]);
            p.dot(x + 3, y - 2, [126, 195, 197]);
        } else if stain.oil > 0.1 {
            p.dot(x - 3, y + 3, [145, 99, 155]);
            p.dot(x + 3, y - 2, [165, 126, 167]);
        }
        if !stain.name().is_empty() {
            let color = if stain.on_fire() {
                [226, 151, 81]
            } else if stain.wet > 0.2 {
                [93, 175, 185]
            } else {
                [163, 119, 167]
            };
            p.line(x - 3, y - 13, x + 3, y - 13, color);
        }
        if foe.flash > 0. || !foe.coating.name().is_empty() {
            p.line(x - 5, y - 11, x + 5, y - 11, [44, 53, 54]);
            let width = (foe.hp / cave::creatures::health(foe.kind)).clamp(0., 1.) * 10.;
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
        let (x, y) = project(shot.pos);
        if shot.kind == 2 {
            art52::prop(p, (x, y), 11);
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
            art52::prop(p, (x, y), 10);
        }
    }
    for mote in &game.motes {
        let (x, y) = project(mote.pos);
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
    // No fullscreen flash or random camera shake: small, bounded authored cues.
    for cue in &game.feedback.cues {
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
}
