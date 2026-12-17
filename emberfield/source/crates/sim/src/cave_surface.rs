//! Original bounded surface valley and descending entry. Unlike Noita's open
//! overworld, this deliberately enforces the user's down-only progression.
use super::*;
use crate::cave_world::World;
pub const HEIGHT: i32 = 192;
pub const GROUND: i32 = 158;
pub fn start(w: &World) -> V2 {
    V2::new(w.rooms[w.start_room].center.x - 210., (GROUND - 9) as f32)
}
pub fn route(w: &World) -> Vec<V2> {
    let c = w.rooms[w.start_room].center;
    vec![
        start(w),
        V2::new(c.x - 20., (GROUND - 9) as f32),
        V2::new(c.x + 25., (GROUND - 9) as f32),
        V2::new(c.x + 64., 190.),
        V2::new(c.x + 64., c.y),
        c,
    ]
}
/// Shared exterior profile. Broad shelves and battered faces, not one diagonal
/// half-plane. The right massif still joins the bounded world's top shell.
pub fn ridge_y(cx: i32, x: i32) -> i32 {
    const PROFILE: [(i32, i32); 10] = [
        (-36, 158),
        (-19, 144),
        (-9, 141),
        (3, 111),
        (22, 99),
        (28, 79),
        (49, 66),
        (61, 32),
        (88, 18),
        (106, -24),
    ];
    let dx = x - cx;
    if dx < PROFILE[0].0 {
        return GROUND;
    }
    for edge in PROFILE.windows(2) {
        let [(ax, ay), (bx, by)] = [edge[0], edge[1]];
        if dx <= bx {
            return ay + (by - ay) * (dx - ax) / (bx - ax);
        }
    }
    -24
}
/// Analytic sky domain is shared by generation and backdrop. Actual solid/liquid
/// masking is still checked by the renderer; this is NOT an object reveal mask.
pub fn exterior(w: &World, x: i32, y: i32) -> bool {
    let cx = w.rooms[w.start_room].center.x as i32;
    let left = cx - 440 + (GROUND - y).max(0) / 8;
    (5..GROUND).contains(&y) && x > left && x < cx + 106 && y < ridge_y(cx, x)
}
pub fn build(w: &World, f: &mut Field) {
    let cx = w.rooms[w.start_room].center.x as i32;
    for y in 5..HEIGHT {
        for x in 5..W as i32 - 5 {
            let left = cx - 440 + (GROUND - y).max(0) / 8;
            // The thin exterior buttress is hard; the interior is ordinary
            // mineable Rock, continuous with the subsurface below HEIGHT.
            let m = if exterior(w, x, y) {
                Matter::Air
            } else if x > left
                && !(cx + 106..=cx + 110).contains(&x)
                && (y >= GROUND || y >= ridge_y(cx, x) + 5)
            {
                Matter::Rock
            } else {
                Matter::Bedrock
            };
            f.put(x, y, m);
        }
    }
    // True finite topsoil over competent destructible rock. A slow thickness
    // field avoids a perfectly repeated4px sandwich; the walking grade stays.
    for x in cx - 410..cx - 5 {
        let depth = 4 + crate::cave_world::geology::noise(w.seed ^ 0x544f5053, x, 0, 63, 1) / 256;
        f.rect(x, GROUND, 1, depth, Matter::Soil);
    }
    carve_entry(w, f);
    // Enlarged vaulted mouth; all original swept-body route remains included.
    for dx in -31_i32..=33 {
        let roof = 119 + dx * dx / 110;
        f.rect(cx + dx, roof, 1, (GROUND - roof + 1).max(0), Matter::Air);
    }
    // A lintel sunk into the real arch and one side support OUTSIDE the actor
    // tube. Not a drawn passable post; mining/fire changes these actual cells.
    f.rect(cx - 21, 126, 57, 3, Matter::Wood);
    f.rect(cx + 52, 128, 3, 61, Matter::Wood);
    // Keep every approach point traversable even where the new arch meets it.
    carve_entry(w, f);
}
pub fn carve_entry(w: &World, f: &mut Field) {
    for pair in route(w).windows(2) {
        let d = pair[1] - pair[0];
        let n = d.length().ceil().max(1.) as usize;
        for j in 0..=n {
            let p = pair[0] + d * (j as f32 / n as f32);
            f.rect(
                p.x.floor() as i32 - 11,
                p.y.floor() as i32 - 15,
                23,
                25,
                Matter::Air,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn larger_map_and_all_surface_routes_fit_the_actual_actor() {
        assert_eq!((W, H), (1184, 1728));
        for seed in [0, 1, 2, 41, 42, 778, u32::MAX] {
            let c = Cave::new(seed);
            assert!(c.pos.y < HEIGHT as f32);
            assert!(!c.blocked(c.pos));
            for pair in route(&c.world).windows(2) {
                let d = pair[1] - pair[0];
                let n = d.length().ceil() as usize;
                for j in 0..=n {
                    assert!(
                        !c.blocked(pair[0] + d * (j as f32 / n.max(1) as f32)),
                        "seed{seed}"
                    );
                }
            }
        }
    }
    #[test]
    fn ridge_and_left_cliff_join_indestructible_top_boundary() {
        for seed in [0, 41, 778] {
            let c = Cave::new(seed);
            let x = c.world.rooms[c.world.start_room].center.x as i32;
            for y in 5..130 {
                assert_eq!(c.field.get(x + 110, y), Matter::Bedrock);
                assert_eq!(c.field.get(x - 450, y), Matter::Bedrock);
            }
            assert!(c.world.seals.iter().all(|p| p.y > HEIGHT as f32 + 300.));
        }
    }
    #[test]
    fn ordinary_controls_can_enter_without_flight_or_terrain_edits() {
        let mut c = Cave::new(41);
        let x = c.world.rooms[c.world.start_room].center.x;
        for _ in 0..200 {
            let axis = if c.pos.y < 195. {
                (x + 64. - c.pos.x).signum()
            } else if c.pos.y > c.world.rooms[c.world.start_room].center.y - 16. {
                (x - c.pos.x).signum()
            } else {
                0.
            };
            c.step(Controls {
                axis,
                ..Controls::default()
            });
            assert!(!c.blocked(c.pos));
            if c.pos.y > HEIGHT as f32 + 20. {
                return;
            }
        }
        panic!("entry not reached {:?}", c.pos);
    }
    #[test]
    fn extended_jetting_cannot_cross_the_ridge_or_ceiling() {
        let mut c = Cave::new(41);
        let cx = c.world.rooms[c.world.start_room].center.x;
        c.foes.clear();
        for _ in 0..240 {
            c.step(Controls {
                axis: 1.,
                thrust: true,
                ..Controls::default()
            });
            assert!(c.pos.x < cx + 107.);
            assert!(c.pos.y >= 12.);
            assert!(!c.blocked(c.pos));
        }
    }
}
