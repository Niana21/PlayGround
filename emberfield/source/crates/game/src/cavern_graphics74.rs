//! Original simulation-linked pixel additions. No copied game assets or RNG consumption.
use super::*;
/// Title-only ripples and slowly moving mist. Never ticks/reads undiscovered terrain.
#[cfg(test)]
pub(super) fn title_motion(data: &mut [u8], frame: u64) {
    let mut p = Paint::new(data);
    p.opacity = 48;
    // Sky-only haze: never stamp horizontal water/mist lines into the massif
    // or the near tree silhouettes of the original title illustration.
    for i in 0..3 {
        let x = ((frame / 5) as i32 + i * 117).rem_euclid(430) - 40;
        let y = 120 + i * 11;
        for xx in x..=x + 22 {
            if !(0..WIDTH as i32).contains(&xx) || y >= cave::surface::ridge_y(170, xx) + 27 {
                continue;
            }
            let at = (y as usize * WIDTH + xx as usize) * 4;
            if p.data[at] >= 35 {
                p.dot(xx, y, [88, 104, 109]);
            }
        }
    }
}
/// Exposed pixels of mechanisms, not an omniscient halo or terrain repaint.
pub(super) fn fixtures<'a>(p: &mut Paint<'a>, g: &'a Cave, ox: i32, oy: i32) {
    let clip = p.terrain_clip;
    p.terrain_clip = Some((&g.field, ox, oy));
    let project = |v: V2| (v.x.round() as i32 - ox, v.y.round() as i32 - oy);
    for (i, at) in g.world.seals.iter().enumerate() {
        let (x, y) = project(*at);
        if !onscreen(x, y) {
            continue;
        }
        let spent = g.world.rested[i];
        let c = if spent { [75, 92, 83] } else { [151, 175, 129] };
        // Independent shelter fixture: lamp shutters and folded bench, spent after rest.
        p.line(x - 10, y + 6, x - 5, y + 6, [104, 96, 73]);
        p.line(x - 9, y + 6, x - 9, y + 9, [78, 78, 68]);
        p.line(x - 6, y + 6, x - 6, y + 9, [78, 78, 68]);
        p.line(x - 9, y - 3, x - 9, y + 4, [99, 108, 88]);
        p.dot(x - 9, y - 4, c);
        if !spent {
            p.dot(x - 10, y - 4, c);
            p.dot(x - 8, y - 4, c);
        } else {
            p.line(x - 10, y - 3, x - 8, y - 3, [73, 81, 72]);
        }
    }
    let (x, y) = project(g.world.exit);
    if onscreen(x, y) {
        for i in 0..3 {
            let c = if g.relics[i] {
                [133, 191, 170]
            } else {
                [66, 77, 78]
            };
            let yy = y - 9 + i as i32 * 4;
            p.line(x - 8, yy, x - 5, yy, c);
            p.dot(x - 9, yy + 1, c);
        }
        if g.relics.iter().all(|v| *v) {
            let phase = (g.tick / 6) % 4;
            for i in 0..4 {
                let yy = y - 6 + i * 4;
                p.dot(x + 6 + (phase as i32 + i) % 2, yy, [143, 179, 157]);
            }
        }
    }
    p.terrain_clip = clip;
}
fn onscreen(x: i32, y: i32) -> bool {
    x >= -20 && y >= -20 && x < WIDTH as i32 + 20 && y < HEIGHT as i32 + 20
}
pub(super) fn trail<'a>(p: &mut Paint<'a>, g: &'a Cave, ox: i32, oy: i32) {
    let clip = p.terrain_clip;
    p.terrain_clip = Some((&g.field, ox, oy));
    for at in &g.fieldwork.trace {
        let x = at.x as i32 - ox;
        let y = at.y as i32 - oy;
        if onscreen(x, y) {
            p.dot(x, y, [74, 108, 103]);
        }
    }
    for (i, at) in g.fieldwork.marks.iter().enumerate() {
        let x = at.x as i32 - ox;
        let y = at.y as i32 - oy;
        if onscreen(x, y) {
            p.line(x, y - 5, x, y + 3, [162, 165, 118]);
            p.line(x, y - 5, x + 4, y - 4, [190, 178, 122]);
            for j in 0..=i {
                p.dot(x - 3 + j as i32, y + 5, [177, 173, 125]);
            }
        }
    }
    p.terrain_clip = clip;
}
/// Pose-specific lower body: the actual kick timer, no second hit event.
pub(super) fn hero_action(p: &mut Paint, g: &Cave, (x, y): (i32, i32)) {
    if g.fieldwork.kick_age > 0. {
        let phase = ((0.2 - g.fieldwork.kick_age) * 30.).clamp(0., 5.) as usize;
        const EXT: [i32; 6] = [2, 5, 9, 10, 6, 2];
        let side = if g.facing_left { -1 } else { 1 };
        p.line(x, y + 1, x + side * EXT[phase], y + 4, [157, 146, 100]);
        p.line(
            x + side * EXT[phase],
            y + 4,
            x + side * (EXT[phase] + 3),
            y + 4,
            [83, 99, 87],
        );
    }
}
/// Different appendage motion per anatomy, driven by real warning/recovery/stagger.
pub(super) fn anatomy(p: &mut Paint, f: &cave::Foe, (x, y): (i32, i32), tick: u32) {
    let warning = f.warning > 0.;
    let reco = f.recovery > 0.;
    let side = if f.locked_aim.x < 0. { -1 } else { 1 };
    match f.kind {
        0 => {
            let spread = if warning {
                7
            } else if reco {
                3
            } else {
                5 + (tick / 8 % 2) as i32
            };
            p.line(x - 4, y - 2, x - spread, y - 4, [104, 133, 119]);
            p.line(x + 4, y - 2, x + spread, y - 4, [104, 133, 119]);
        }
        1 => {
            let extension = if warning {
                9
            } else if reco {
                4
            } else {
                6
            };
            p.line(x + side * 3, y, x + side * extension, y + 1, [154, 135, 99]);
            p.dot(x + side * extension, y, [180, 155, 110]);
        }
        2 => {
            let phase = if warning {
                2
            } else if reco {
                0
            } else {
                (tick / 10 % 2) as i32
            };
            for dx in [-5, 0, 5] {
                p.line(x + dx, y + 2, x + dx, y + 4 + phase, [123, 137, 96]);
                p.dot(x + dx, y + 5 + phase, [164, 159, 108]);
            }
        }
        3 => {
            let n = if f.warning < 0. {
                7
            } else if warning {
                2
            } else {
                4
            };
            for sign in [-1, 1] {
                p.line(x + sign * 2, y + 3, x + sign * n, y + 6, [154, 124, 111]);
                p.dot(x + sign * n, y + 7, [179, 151, 122]);
            }
        }
        _ => {
            let gap = if f.stagger > 0. { 2 } else { 0 };
            for sign in [-1, 1] {
                p.line(
                    x + sign * (4 + gap),
                    y - 3,
                    x + sign * (7 + gap),
                    y,
                    [141, 137, 160],
                );
                p.line(
                    x + sign * (7 + gap),
                    y,
                    x + sign * (5 + gap),
                    y + 4,
                    [99, 113, 128],
                );
            }
        }
    }
}
/// Modifier glyphs belong to the already visible projectile, never a target marker.
pub(super) fn flight(p: &mut Paint, s: &cave::Shot, (x, y): (i32, i32)) {
    if s.flight.homing {
        p.dot(x - 2, y - 2, [176, 161, 193]);
        p.dot(x + 2, y + 2, [176, 161, 193]);
    }
    if s.flight.bounces > 0 {
        p.line(x - 2, y + 2, x, y + 4, [157, 181, 149]);
        p.line(x, y + 4, x + 2, y + 2, [157, 181, 149]);
    }
    if s.flight.pierce > 0 {
        p.dot(x - 2, y, [196, 176, 127]);
        p.dot(x + 2, y, [196, 176, 127]);
    }
}
/// Refraction is of already rendered terrain/background only; actors are drawn later.
/// Both destination and displaced sample MUST be Water. Never moves wall pixels.
pub(super) fn liquids(p: &mut Paint, g: &Cave, ox: i32, oy: i32) {
    let mut row = [0u8; WIDTH * 4];
    for sy in 1..HEIGHT as i32 - 1 {
        let wy = oy + sy;
        let offset = sy as usize * WIDTH * 4;
        row.copy_from_slice(&p.data[offset..offset + WIDTH * 4]);
        for sx in 1..WIDTH as i32 - 1 {
            let wx = ox + sx;
            let mat = g.field.get(wx, wy);
            if mat == Matter::Water
                && g.field.get(wx, wy - 1) == mat
                && g.field.get(wx, wy + 1) == mat
            {
                let dx = if (wx.div_euclid(11) + wy.div_euclid(7) + (g.tick / 5) as i32)
                    .rem_euclid(4)
                    < 2
                {
                    -1
                } else {
                    1
                };
                if g.field.get(wx + dx, wy) != mat
                    || p.pixel_alpha(sx, sy) == 0
                    || p.pixel_alpha(sx + dx, sy) == 0
                {
                    continue;
                }
                let a = sx as usize * 4;
                let b = (sx + dx) as usize * 4;
                for channel in 0..3 {
                    let diff = (row[b + channel] as i16 - row[a + channel] as i16).clamp(-8, 8);
                    let alpha = p.pixel_alpha(sx, sy) as i32 * p.opacity as i32 / 255;
                    p.data[offset + a + channel] =
                        (row[a + channel] as i32 + diff as i32 * alpha / 510) as u8;
                }
            } else if mat == Matter::Oil
                && g.field.get(wx, wy - 1) == Matter::Air
                && (wx + (g.tick / 6) as i32).rem_euclid(13) < 4
            {
                p.dot(sx, sy, [109, 87, 112]);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn title_motion_is_bounded_deterministic_and_separate() {
        let mut a = vec![0; WIDTH * HEIGHT * 4];
        landscape75::title(&mut a, 41);
        let original = a.clone();
        let mut b = a.clone();
        title_motion(&mut a, 99);
        title_motion(&mut b, 99);
        assert_eq!(a, b);
        assert_ne!(a, original);
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let i = (y * WIDTH + x) * 4;
                if y as i32 >= cave::surface::ridge_y(170, x as i32) + 27 || original[i] < 35 {
                    assert_eq!(&a[i..i + 4], &original[i..i + 4]);
                }
            }
        }
    }
    #[test]
    fn markers_and_fixtures_respect_zero_visibility() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.world.seals = [V2::new(90., 90.); 3];
        g.world.exit = V2::new(100., 100.);
        g.fieldwork.add_mark(V2::new(100., 100.));
        g.fieldwork.add_trace(V2::new(100., 100.));
        let mut b = vec![77; WIDTH * HEIGHT * 4];
        let before = b.clone();
        let zero = vec![0; WIDTH * HEIGHT];
        let mut p = Paint::new(&mut b);
        p.visibility = Some(&zero);
        fixtures(&mut p, &g, 0, 0);
        trail(&mut p, &g, 0, 0);
        assert_eq!(b, before);
    }
    #[test]
    fn liquid_optics_never_changes_solids_or_world() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.field.rect(70, 70, 70, 60, Matter::Water);
        g.field.rect(90, 80, 5, 40, Matter::Rock);
        g.field.rect(150, 80, 30, 20, Matter::Oil);
        let world = g.field.cells.clone();
        let mut b = vec![0; WIDTH * HEIGHT * 4];
        for (y, row) in b.chunks_exact_mut(WIDTH * 4).enumerate() {
            for (x, p) in row.chunks_exact_mut(4).enumerate() {
                p.copy_from_slice(&[(x % 200) as u8, (y % 180) as u8, 90, 255]);
            }
        }
        let before = b.clone();
        liquids(&mut Paint::new(&mut b), &g, 0, 0);
        let mut changed = 0;
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let i = (y * WIDTH + x) * 4;
                if b[i..i + 4] != before[i..i + 4] {
                    changed += 1;
                    assert!(g.field.get(x as i32, y as i32).liquid());
                }
            }
        }
        assert!(changed > 0);
        assert_eq!(world, g.field.cells);
    }
}
