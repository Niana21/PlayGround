//! Local flying-enemy steering, finite perception memory and material risk.
//! No omniscient/global pathfinding, gas pressure or NPC rigid-body simulation.
use super::*;
pub const GRID: usize = 25;
pub const NODES: usize = GRID * GRID;
pub const EXPANSIONS: usize = 192;
pub const MEMORY: f32 = 1.4;
pub const THINK: f32 = 0.2;
pub fn awake(p: V2, hero: V2) -> bool {
    p.finite() && hero.finite() && (p - hero).length_sq() < 280_f32.powi(2)
}
/// Physical collision box7x9; every occupied body cell contributes material risk.
fn probe(f: &Field, p: V2) -> (bool, u8) {
    sweep(f, p, p)
}
/// Conservative swept body rectangle. Prevents a clear endpoint from hiding
/// an intervening corner collision; not a point/midpoint-only approximation.
pub(super) fn sweep(f: &Field, a: V2, b: V2) -> (bool, u8) {
    if !a.finite() || !b.finite() {
        return (true, 8);
    }
    let mut solid = false;
    let mut danger = 0;
    for y in (a.y.min(b.y) - 4.).floor() as i32..=(a.y.max(b.y) + 4.).floor() as i32 {
        for x in (a.x.min(b.x) - 3.).floor() as i32..=(a.x.max(b.x) + 3.).floor() as i32 {
            if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
                return (true, 8);
            }
            let c = f.cells[y as usize * W + x as usize];
            solid |= c.mat.solid();
            let r = if c.mat == Matter::Fire
                || (matches!(c.mat, Matter::Wood | Matter::Oil) && c.life > 0)
            {
                8
            } else if c.heat >= thermal::CONTACT {
                6
            } else if c.mat == Matter::Steam && c.heat >= thermal::SCALD {
                4
            } else {
                match c.mat {
                    Matter::Oil => 2,
                    Matter::Water | Matter::Steam | Matter::Smoke => 1,
                    _ => 0,
                }
            };
            danger = danger.max(r);
        }
    }
    (solid, danger)
}
pub fn blocked(f: &Field, p: V2) -> bool {
    probe(f, p).0
}
pub fn risk(f: &Field, p: V2) -> u8 {
    probe(f, p).1
}
pub fn perceive(foe: &mut Foe, hero: V2, visible: bool) {
    if visible && hero.finite() {
        foe.memory = MEMORY;
        foe.last_seen = hero;
    } else {
        foe.memory = (foe.memory - STEP).max(0.);
    }
}
pub struct Plan {
    pub waypoint: V2,
    pub expanded: u16,
}
fn point(start: V2, x: i32, y: i32) -> V2 {
    start + V2::new((x - 12) as f32 * 2., (y - 12) as f32 * 2.)
}
fn permitted(
    f: &Field,
    start: V2,
    x: i32,
    y: i32,
    limit: u8,
    cache: &mut [u8; NODES],
    hazards: &mut [u8; NODES],
) -> bool {
    if !(0..GRID as i32).contains(&x) || !(0..GRID as i32).contains(&y) {
        return false;
    }
    let i = y as usize * GRID + x as usize;
    if cache[i] == 0 {
        let p = point(start, x, y);
        let (solid, r) = probe(f, p);
        hazards[i] = r;
        cache[i] = if !solid && r <= limit { 2 } else { 1 };
    }
    cache[i] == 2
}
pub fn plan(f: &Field, start: V2, goal: V2) -> Plan {
    let stay = || Plan {
        waypoint: start,
        expanded: 0,
    };
    if !start.finite() || !goal.finite() || blocked(f, start) {
        return stay();
    }
    let limit = risk(f, start);
    let delta = goal - start;
    if delta.length_sq() < 0.1 && limit == 0 {
        return stay();
    }
    let direct = start + delta.normalized() * delta.length().min(2.);
    // Cheap clear-space path uses the whole swept box, including corners.
    let (obstacle, exposure) = sweep(f, start, direct);
    if limit == 0 && !obstacle && exposure == 0 {
        return Plan {
            waypoint: direct,
            expanded: 0,
        };
    }
    let mut queue = [0u16; NODES];
    let mut first = [u8::MAX; NODES];
    let mut cache = [0u8; NODES];
    let mut hazards = [0u8; NODES];
    let root = 12 * GRID + 12;
    queue[0] = root as u16;
    first[root] = 8;
    cache[root] = 2;
    hazards[root] = limit;
    let mut dirs = [
        (1, 0),
        (0, 1),
        (-1, 0),
        (0, -1),
        (1, 1),
        (-1, 1),
        (-1, -1),
        (1, -1),
    ];
    dirs.sort_by(|a, b| {
        let score = |(x, y): (i32, i32)| delta.x * x as f32 + delta.y * y as f32;
        score(*b).total_cmp(&score(*a))
    });
    let (mut head, mut tail) = (0, 1);
    let mut best = root;
    let mut best_risk = limit;
    let mut best_distance = delta.length_sq();
    while head < tail && head < EXPANSIONS {
        let i = queue[head] as usize;
        head += 1;
        let (x, y) = ((i % GRID) as i32, (i / GRID) as i32);
        let p = point(start, x, y);
        let distance = (p - goal).length_sq();
        let r = hazards[i];
        if r < best_risk || (r == best_risk && distance + 0.01 < best_distance) {
            best = i;
            best_risk = r;
            best_distance = distance;
        }
        if distance < 0.1 && r == 0 {
            break;
        }
        for (d, &(dx, dy)) in dirs.iter().enumerate() {
            let (nx, ny) = (x + dx, y + dy);
            if !(0..GRID as i32).contains(&nx) || !(0..GRID as i32).contains(&ny) {
                continue;
            }
            let j = ny as usize * GRID + nx as usize;
            if first[j] != u8::MAX {
                continue;
            }
            if !permitted(f, start, nx, ny, limit, &mut cache, &mut hazards) {
                continue;
            }
            if dx != 0
                && dy != 0
                && (!permitted(f, start, x + dx, y, limit, &mut cache, &mut hazards)
                    || !permitted(f, start, x, y + dy, limit, &mut cache, &mut hazards))
            {
                continue;
            }
            first[j] = if i == root { d as u8 } else { first[i] };
            queue[tail] = j as u16;
            tail += 1;
        }
    }
    let waypoint = if best == root {
        start
    } else {
        let (dx, dy) = dirs[first[best] as usize];
        start + V2::new(dx as f32 * 2., dy as f32 * 2.)
    };
    Plan {
        waypoint,
        expanded: head as u16,
    }
}
/// Same movement/replanning policy as published65. Returns work for audits.
/// The experimental failed-plan backoff is not enabled in release66.
pub fn steer(f: &Field, foe: &mut Foe, goal: V2) -> u16 {
    if !foe.pos.finite() || !goal.finite() {
        return 0;
    }
    let mut expanded = 0;
    foe.rethink = (foe.rethink - STEP).max(0.);
    let speed = tempo::foe_speed(foe.kind) * if foe.coating.on_fire() { 1.15 } else { 1. };
    let limit = risk(f, foe.pos);
    let wanted = goal - foe.pos;
    if wanted.length_sq() < 0.001 && limit == 0 {
        foe.waypoint = foe.pos;
        foe.rethink = 0.;
        return 0;
    }
    let reached = (foe.waypoint - foe.pos).length_sq() < 0.0001;
    if foe.rethink <= 0.0001 || reached {
        // A free-space waypoint lasts the whole think interval. The old2cell
        // waypoint ran out early, forcing idle frames and capping real speed.
        let direct = foe.pos + wanted.normalized() * wanted.length().min(speed * THINK + 0.5);
        let (obstacle, exposure) = sweep(f, foe.pos, direct);
        foe.waypoint = if limit == 0 && !obstacle && exposure == 0 {
            direct
        } else {
            let route = plan(f, foe.pos, goal);
            expanded = route.expanded;
            route.waypoint
        };
        foe.rethink = THINK;
    }
    let d = foe.waypoint - foe.pos;
    let delta = d.normalized() * d.length().min(speed * STEP);
    let next = foe.pos + delta;
    let limit = risk(f, foe.pos);
    let (obstacle, exposure) = sweep(f, foe.pos, next);
    if !obstacle && exposure <= limit {
        foe.pos = next;
    } else {
        foe.rethink = 0.;
    }
    expanded
}
