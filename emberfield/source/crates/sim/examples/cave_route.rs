//! Controls-only audit across generated maps. No healing/teleport/material edits.
use emberfield_sim::{
    V2,
    cave::{Cave, Controls, Outcome},
};
// Optional navigation anchors may be buried by finite moving sand. Aim for
// the actual free surface above them, never alter terrain/teleport/heal, and
// never move a required seal/exit goal to fake progression.
fn target(g: &Cave, at: V2, rest: bool) -> V2 {
    if g.world.seals.contains(&at) || at == g.world.exit || at == g.world.spawn {
        return at;
    }
    if rest {
        for dy in 0..=64 {
            for sign in [-1., 1.] {
                let p = at + V2::new(0., dy as f32 * sign);
                if !g.blocked(p) && g.blocked(p + V2::new(0., 2.)) {
                    return p;
                }
            }
        }
    }
    // The player has actually landed on a new sediment surface above an
    // optional anchor. Do not insist on entering solid sediment underneath it.
    if g.grounded && (at.x - g.pos.x).abs() < 6. && at.y > g.pos.y + 8. && at.y - g.pos.y < 72. {
        return V2::new(at.x, g.pos.y);
    }
    if !g.blocked(at) {
        return at;
    }
    for dy in 1..=72 {
        let p = at + V2::new(0., -(dy as f32));
        if !g.blocked(p) && (!rest || g.blocked(p + V2::new(0., 2.))) {
            return p;
        }
    }
    at
}
// Local terrain-aware pilot, not gameplay AI. Searches actual actor-clear
// cells; outputs only ordinary movement/thrust/fire through Controls.
fn steer(g: &Cave, goal: V2, safe: bool) -> V2 {
    fn clear(g: &Cave, a: V2, b: V2) -> bool {
        let d = b - a;
        let n = (d.length() / 2.).ceil().max(1.) as usize;
        (0..=n).all(|i| !g.blocked(a + d * (i as f32 / n as f32)))
    }
    if clear(g, g.pos, goal) {
        return goal;
    }
    use std::{cmp::Reverse, collections::BinaryHeap};
    const N: usize = 57;
    const C: usize = N / 2;
    let start = C * N + C;
    let pos = |i: usize| g.pos + V2::new((i % N) as f32 - C as f32, (i / N) as f32 - C as f32) * 4.;
    let h = |i: usize| ((pos(i) - goal).length() * 10.) as u32;
    let mut dist = vec![u32::MAX; N * N];
    let mut prev = vec![usize::MAX; N * N];
    let mut open = BinaryHeap::new();
    let mut free = vec![None; N * N];
    dist[start] = 0;
    open.push(Reverse((h(start), 0, start)));
    let mut best = start;
    while let Some(Reverse((_, cost, i))) = open.pop() {
        if cost != dist[i] {
            continue;
        }
        if h(i) < h(best) {
            best = i;
        }
        if h(i) < 50 {
            best = i;
            break;
        }
        for dy in -1_i32..=1 {
            for dx in -1_i32..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let x = (i % N) as i32 + dx;
                let y = (i / N) as i32 + dy;
                if x < 0 || y < 0 || x >= N as i32 || y >= N as i32 {
                    continue;
                }
                let j = y as usize * N + x as usize;
                let pass = *free[j].get_or_insert_with(|| !g.blocked(pos(j)));
                if !pass || !clear(g, pos(i), pos(j)) {
                    continue;
                }
                let next =
                    cost + if dx == 0 || dy == 0 { 40 } else { 57 } + if dy < 0 { 4 } else { 0 };
                if next < dist[j] {
                    dist[j] = next;
                    prev[j] = i;
                    open.push(Reverse((next + h(j), next, j)));
                }
            }
        }
    }
    if best == start {
        return goal;
    }
    let mut route = vec![best];
    let mut i = best;
    while prev[i] != start && prev[i] != usize::MAX {
        i = prev[i];
        route.push(i);
    }
    route.reverse();
    if !safe {
        return pos(route[route.len().min(3) - 1]);
    }
    // An A* polyline is not automatically a clear straight shortcut. Choose
    // only a swept-body-visible lookahead, otherwise the pilot cuts corners
    // into new steep cave walls and mistakes that for an impossible route.
    route
        .iter()
        .take(6)
        .rev()
        .find_map(|i| {
            let p = pos(*i);
            clear(g, g.pos, p).then_some(p)
        })
        .unwrap_or(goal)
}
fn main() {
    let seeds = std::env::args()
        .skip(1)
        .map(|s| s.parse::<u32>().unwrap())
        .collect::<Vec<_>>();
    let seeds = if seeds.is_empty() { vec![41] } else { seeds };
    for seed in seeds {
        escape(&mut Cave::new(seed));
    }
}
pub fn escape(g: &mut Cave) -> usize {
    let goals = g.world.audit_route();
    follow(g, goals)
}
pub fn follow(g: &mut Cave, goals: Vec<emberfield_sim::cave_world::RoutePoint>) -> usize {
    let seed = g.world.seed;
    let mut i = 0;
    let mut recharge = false;
    let mut done = 0;
    let mut pilot = g.pos;
    let mut last_goal = 0;
    let mut idle = 0_u32;
    let safe = std::env::var("EMBERFIELD_ROUTE_SAFE").is_ok();
    println!("PILOT_POLICY swept_lookahead={safe}");
    for tick in 0..42000 {
        let destination = target(g, goals[i].pos, goals[i].rest);
        let d = destination - g.pos;
        if (d.length_sq() < (if goals[i].rest { 144. } else { 64. })
            || (g.grounded && d.x.abs() < 6. && d.y > 0. && d.y < 24.))
            && (!goals[i].rest || (g.grounded && g.fuel > 96.))
            && i + 1 < goals.len()
        {
            i += 1;
        }
        if i == last_goal {
            idle += 1;
        } else {
            idle = 0;
            last_goal = i;
        }
        let digging = idle > 180;
        let dig_shot = digging && idle.is_multiple_of(180);
        let raw = target(g, goals[i].pos, goals[i].rest);
        if tick % 6 == 0 || (pilot - g.pos).length_sq() < 16. {
            pilot = steer(g, raw, safe);
        }
        let d = pilot - g.pos;
        let enemy = g
            .foes
            .iter()
            .filter(|f| {
                (f.pos - g.pos).length_sq() < 90_f32.powi(2) && g.field.line_clear(g.pos, f.pos)
            })
            .min_by(|a, b| {
                (a.pos - g.pos)
                    .length_sq()
                    .total_cmp(&(b.pos - g.pos).length_sq())
            });
        let aim = enemy.map(|f| f.pos - g.pos).unwrap_or(if digging {
            raw - g.pos
        } else {
            V2::new(d.x.signum(), 0.)
        });
        let obstacle = d.x.abs() > 5. && g.blocked(g.pos + V2::new(d.x.signum() * 3., 0.));
        if g.grounded && g.fuel < 30. {
            recharge = true;
        }
        if g.fuel > 96. {
            recharge = false;
        }
        let landing = goals[i].rest
            && (raw - g.pos).x.abs() < 2.
            && (raw - g.pos).y > -14.
            && (raw - g.pos).y < 12.;
        let desired = (d.y * 2.4).clamp(-40., 65.);
        let thrust = !recharge
            && !landing
            && g.fuel > 0.
            && (obstacle || (g.vel.y > desired && (!g.grounded || d.y < -1.)));
        g.step(Controls {
            axis: if recharge {
                0.
            } else {
                (d.x / 2.5).clamp(-1., 1.)
            },
            jump: thrust && g.grounded,
            thrust,
            fire: enemy.is_some() || dig_shot,
            aim,
            wand: if dig_shot { 2 } else { 0 },
        });
        if tick % 600 == 0 {
            println!(
                "seed{seed} tick{tick} goal{i}/{} pos{:?} target{:?} hp{} fuel{} raw{raw:?} pilot{pilot:?} grounded{} idle{idle}",
                goals.len(),
                g.pos,
                goals[i],
                g.hp,
                g.fuel,
                g.grounded
            );
        }
        if g.outcome != Outcome::Playing {
            done = tick;
            break;
        }
    }
    println!(
        "SEED {seed} OUTCOME {:?} tick{done} seals{:?} hp{}",
        g.outcome, g.relics, g.hp
    );
    if g.outcome != Outcome::Escaped && std::env::var("EMBERFIELD_ROUTE_DUMP").is_ok() {
        let mut text = String::new();
        for y in (g.pos.y as i32 - 90)..(g.pos.y as i32 + 100) {
            text.push_str(&format!("{y:04} "));
            for x in (g.pos.x as i32 - 60)..(g.pos.x as i32 + 85) {
                text.push(if x == g.pos.x as i32 && y == g.pos.y as i32 {
                    '@'
                } else {
                    match g.field.get(x, y) {
                        emberfield_sim::cave::Matter::Air => ' ',
                        emberfield_sim::cave::Matter::Sand => 's',
                        emberfield_sim::cave::Matter::Soil => 'd',
                        emberfield_sim::cave::Matter::Wood => 'w',
                        emberfield_sim::cave::Matter::Water => '~',
                        _ => '#',
                    }
                });
            }
            text.push('\n');
        }
        std::fs::write("/var/tmp/ember-route-failure.txt", text).unwrap();
    }
    assert_eq!(
        g.outcome,
        Outcome::Escaped,
        "seed{seed} pos{:?} target{} {:?} fuel{}",
        g.pos,
        i,
        goals[i],
        g.fuel
    );
    done
}
