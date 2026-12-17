//! In-world interaction hand: a squeezing open-hand prompt drawn right next to
//! a reachable wand (or the bottom descent gate), with a matching touch target
//! that follows the same projected position. Android-first: one tap takes the
//! nearby find and leaves the previous wand lying where it was found.
use super::*;

#[derive(Component)]
pub(super) struct InteractHint;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Spot {
    Offer(usize),
    Reclaim,
    Descend,
}

/// Nearest reachable interaction right now: a wand find beats reclaiming the
/// retained previous wand; the bottom portal is open without seals.
pub(super) fn spot(game: &Cave) -> Option<(Spot, V2)> {
    if game.outcome != Outcome::Playing {
        return None;
    }
    let mut best = None;
    let mut best_d = f32::MAX;
    for (i, o) in game.offers.iter().enumerate() {
        if !game.offer_in_reach(i) {
            continue;
        }
        let d = (o.pos - game.pos).length_sq();
        if d < best_d {
            best_d = d;
            best = Some((o.pos, Spot::Offer(i)));
        }
    }
    if best.is_none() && game.exchange_in_reach() {
        let (p, _) = game.exchange.as_ref().unwrap();
        best = Some((*p, Spot::Reclaim));
    }
    if let Some((p, s)) = best {
        return Some((s, p + V2::new(0., -15.)));
    }
    if game.deep_gate_open() {
        return Some((Spot::Descend, game.pos + V2::new(0., -30.)));
    }
    None
}

pub(super) fn setup(commands: &mut Commands) {
    commands.spawn((
        InteractHint,
        Button,
        Node {
            position_type: PositionType::Absolute,
            width: px(46),
            height: px(46),
            ..default()
        },
        // Invisible touch target: the single visible ring is the pulsing gold
        // circle drawn around the hand in the world canvas, so the prompt is
        // one circle, not two.
        BackgroundColor(Color::NONE),
        bevy::ui::FocusPolicy::Pass,
        GlobalZIndex(7),
        Action::Resume,
    ));
}

/// Per-frame: follow the projected world position of the current spot, swap in
/// the matching action, and hide whenever menus pause the world.
#[allow(clippy::type_complexity)]
pub(super) fn update(
    mut hint: Query<(&mut Action, &mut Node, &mut Visibility), With<InteractHint>>,
    state: Res<Run>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    let Ok((mut action, mut node, mut vis)) = hint.single_mut() else {
        return;
    };
    let visible =
        !state.menu && !state.paused && state.focused && state.cave.outcome == Outcome::Playing;
    let Some((spot, at)) = spot(&state.cave).filter(|_| visible) else {
        vis.set_if_neq(Visibility::Hidden);
        let mut n = node.clone();
        n.left = px(-9999.);
        n.top = px(-9999.);
        node.set_if_neq(n);
        return;
    };
    let next = match spot {
        Spot::Offer(i) => Action::TakeNearby(i),
        Spot::Reclaim => Action::Reclaim,
        Spot::Descend => Action::Descend,
    };
    if *action != next {
        *action = next;
    }
    let cam = camera_at(visual_position(&state));
    let ox = cam.x.round() - HALF_W;
    let oy = cam.y.round() - HALF_H;
    let cx = at.x.round() - ox;
    let cy = at.y.round() - oy;
    let (scale, offset) = fit(
        window.physical_width() as f32,
        window.physical_height() as f32,
    );
    let k = window.scale_factor();
    let mut n = node.clone();
    n.left = px((offset.x + cx * scale) / k - 23.);
    n.top = px((offset.y + cy * scale) / k - 23.);
    node.set_if_neq(n);
    vis.set_if_neq(Visibility::Visible);
}

/// The squeezing hand itself: pixel art in the world canvas, alternating open
/// palm and fist above the spot, inside a pulsing gold ring. Cosmetic only.
pub(super) fn hand_button(p: &mut Paint, game: &Cave, ox: i32, oy: i32) {
    let Some((_, at)) = spot(game) else {
        return;
    };
    let x = (at.x.round() as i32 - ox) as f32;
    let y = (at.y.round() as i32 - oy) as f32;
    let (xi, yi) = (x.round() as i32, y.round() as i32);
    if xi < -12 || yi < -14 || xi >= WIDTH as i32 + 12 || yi >= HEIGHT as i32 + 14 {
        return;
    }
    let beat = (game.tick % 42) as f32 / 42.;
    let ring = (beat * std::f32::consts::TAU).sin() * 0.5 + 0.5;
    let glow = (96. + ring * 74.) as u8;
    for k in 0..16 {
        let a = k as f32 * std::f32::consts::FRAC_PI_8;
        p.dot(
            xi + (7. * a.cos()).round() as i32,
            yi + (7. * a.sin()).round() as i32,
            [glow, (glow as u16 * 9 / 10) as u8, glow * 2 / 5],
        );
    }
    let fist = (game.tick / 21).is_multiple_of(2);
    let skin = [219, 181, 141];
    let dark = [142, 108, 82];
    let ink = [46, 40, 34];
    let put = |p: &mut Paint, dx: i32, dy: i32, c: [u8; 3]| {
        p.dot(xi + dx, yi - 15 + dy, c);
    };
    if fist {
        for dy in 0..5 {
            for dx in -3..=3 {
                put(p, dx, dy, if dy == 4 && dx.abs() < 2 { dark } else { skin });
            }
        }
        for dx in -3..=3 {
            put(p, dx, -1, ink);
        }
        for dy in 0..3 {
            put(p, -4, dy, dark);
            put(p, 4, dy, dark);
        }
        put(p, 0, 5, ink);
        put(p, -1, 5, dark);
        put(p, 1, 5, dark);
    } else {
        for i in 0..4 {
            let dx = -3 + i * 2;
            for dy in 0..3 {
                put(p, dx, dy, skin);
            }
            put(p, dx, -1, ink);
        }
        for dy in 3..6 {
            for dx in -3..=3 {
                put(p, dx, dy, if dy == 5 { dark } else { skin });
            }
        }
        for dx in -3..=3 {
            put(p, dx, 3, ink);
        }
        put(p, -4, 3, dark);
        put(p, 4, 3, dark);
        put(p, -4, 4, dark);
        put(p, 4, 4, dark);
    }
}

/// Bottom-gate ambience: slow falling motes of deep air above the player while
/// standing in the gate zone, so "the floor opens here" is felt, not told.
pub(super) fn gate_shimmer(p: &mut Paint, game: &Cave, ox: i32, oy: i32) {
    if game.pos.y < cave_depth_gate() || game.outcome != Outcome::Playing {
        return;
    }
    let x = game.pos.x.round() as i32;
    let base = game.pos.y.round() as i32;
    for j in 0..7 {
        let phase = game.tick.wrapping_add((j as u32) * 23) % 74;
        if phase > 52 {
            continue;
        }
        let age = phase as i32;
        let spread = ((j * 37) % 11) - 5;
        let yy = base - 6 - age * 2 / 3;
        let xx = x + spread + (age / 9) * (if j % 2 == 0 { 1 } else { -1 });
        if game.field.get(xx, yy) != Matter::Air {
            continue;
        }
        let bright = if age < 30 { 168 } else { 104 };
        let sx = xx - ox;
        let sy = yy - oy;
        if sx < 0 || sy < 0 || sx >= WIDTH as i32 || sy >= HEIGHT as i32 {
            continue;
        }
        p.dot(sx, sy, [bright, bright, bright * 3 / 4]);
    }
    let all = game.relics.iter().all(|v| *v);
    if all && game.tick.is_multiple_of(14) {
        let ax = x - ox;
        let top = base - 46 - oy;
        for (dy, w) in [(0i32, 5i32), (2, 3), (4, 1)] {
            for dx in -w..=w {
                let sx = ax + dx;
                let sy = top + dy;
                if sx >= 0 && sy >= 0 && sx < WIDTH as i32 && sy < HEIGHT as i32 {
                    p.dot(sx, sy, [212, 186, 110]);
                }
            }
        }
    }
}

fn cave_depth_gate() -> f32 {
    emberfield_sim::cave::depth::DEEP_GATE_Y
}
