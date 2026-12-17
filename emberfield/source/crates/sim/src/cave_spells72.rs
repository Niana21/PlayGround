//! Original bounded spell physics. Does not model Noita's closed engine.
use super::*;
/// Digging never admits heat, triggers an explosion or removes hard/bedrock.
/// Each candidate must be reachable before mutation: no digging behind cover.
pub fn dig(f: &mut Field, p: V2) -> usize {
    if !p.finite() {
        return 0;
    }
    let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
    let mut cells = [0usize; 29];
    let mut count = 0;
    for dy in -3i32..=3 {
        for dx in -3i32..=3 {
            if dx * dx + dy * dy > 9 {
                continue;
            }
            let (xx, yy) = (x + dx, y + dy);
            let m = f.get(xx, yy);
            if matches!(m, Matter::Soil | Matter::Sand | Matter::Wood)
                && xx >= 3
                && yy >= 3
                && xx < W as i32 - 3
                && yy < H as i32 - 3
                && dig_access(f, p, V2::new(xx as f32 + 0.5, yy as f32 + 0.5))
            {
                cells[count] = yy as usize * W + xx as usize;
                count += 1;
            }
        }
    }
    for i in &cells[..count] {
        f.cells[*i] = Cell::default();
    }
    count
}
fn dig_access(f: &Field, a: V2, b: V2) -> bool {
    // Short fixed ray. Soft material can be cut, hard cells always stop it.
    let d = b - a;
    let n = (d.length() / 0.25).ceil().max(1.) as usize;
    let hard = |x, y| {
        matches!(
            f.get(x, y),
            Matter::Bedrock | Matter::Rock | Matter::Crystal
        )
    };
    let mut prev = (a.x.floor() as i32, a.y.floor() as i32);
    if hard(prev.0, prev.1) {
        return false;
    }
    for i in 1..=n {
        let p = a + d * (i as f32 / n as f32);
        let at = (p.x.floor() as i32, p.y.floor() as i32);
        if hard(at.0, at.1)
            || (at.0 != prev.0 && at.1 != prev.1 && (hard(at.0, prev.1) || hard(prev.0, at.1)))
        {
            return false;
        }
        prev = at;
    }
    true
}
/// A short segment also checks both side cells at an exact diagonal corner.
pub fn obstruction(f: &Field, a: V2, b: V2) -> bool {
    if !a.finite() || !b.finite() {
        return true;
    }
    let d = b - a;
    // Called only by the existing <=0.4cell integration substep. Do not
    // retroactively collide with a grain which moved onto the starting point
    // between ticks; check every newly entered cell, including corner ties.
    if d.x.abs() > 1. || d.y.abs() > 1. {
        return true;
    }
    let (x, y) = (a.x.floor() as i32, a.y.floor() as i32);
    let (xx, yy) = (b.x.floor() as i32, b.y.floor() as i32);
    if f.get(xx, yy).solid() {
        return true;
    }
    if x != xx && y != yy {
        let tx = ((if d.x > 0. { x + 1 } else { x }) as f32 - a.x) / d.x;
        let ty = ((if d.y > 0. { y + 1 } else { y }) as f32 - a.y) / d.y;
        if (tx - ty).abs() < 0.00001 {
            return f.get(xx, y).solid() || f.get(x, yy).solid();
        }
        return if tx < ty {
            f.get(xx, y).solid()
        } else {
            f.get(x, yy).solid()
        };
    }
    false
}
pub fn bounce(f: &Field, shot: &mut Shot, next: V2) {
    let x = f
        .get(next.x.floor() as i32, shot.pos.y.floor() as i32)
        .solid();
    let y = f
        .get(shot.pos.x.floor() as i32, next.y.floor() as i32)
        .solid();
    if x {
        shot.vel.x = -shot.vel.x * 0.8;
    }
    if y {
        shot.vel.y = -shot.vel.y * 0.8;
    }
    if !x && !y {
        shot.vel = shot.vel * -0.8;
    }
    shot.bounced = shot.bounced.saturating_add(1);
}
pub fn accelerate(field: &Field, foes: &[Foe], shot: &mut Shot) {
    shot.vel.y = (shot.vel.y + shot.flight.gravity * STEP).clamp(-240., 240.);
    if shot.hostile || !shot.flight.homing {
        return;
    }
    // Closest first, then at most 8 LOS checks. No allocation/sort/global map.
    let mut near = [(f32::INFINITY, V2::ZERO); 8];
    for (i, f) in foes.iter().enumerate() {
        if f.hp <= 0. || (i < 128 && shot.hit_mask & (1u128 << i) != 0) {
            continue;
        }
        let d = (f.pos - shot.pos).length_sq();
        if d >= 56_f32.powi(2) {
            continue;
        }
        if let Some(k) = near.iter().position(|v| d < v.0) {
            for j in (k + 1..8).rev() {
                near[j] = near[j - 1];
            }
            near[k] = (d, f.pos);
        }
    }
    for (d, p) in near {
        if !d.is_finite() {
            break;
        }
        if flask::visible(field, shot.pos, p) {
            shot.vel += (p - shot.pos).normalized() * (90. * STEP);
            let speed = shot.vel.length();
            if speed > 240. {
                shot.vel = shot.vel * (240. / speed);
            }
            break;
        }
    }
}
/// Enemy indices shift on removal; keep already-hit identities aligned.
pub fn remove_target(mask: u128, i: usize) -> u128 {
    if i >= 128 {
        return mask;
    }
    let low = mask & ((1u128 << i) - 1);
    let high = if i == 127 { 0 } else { (mask >> (i + 1)) << i };
    low | high
}
#[cfg(test)]
#[path = "cave_spells72_tests.rs"]
mod tests;
