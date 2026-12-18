//! Frozen original collision oracle: prevent hot-path optimisations changing contact semantics.
use emberfield_sim::{
    V2,
    stage::{self, CELL, Region, region},
    world::{Biome, Geometry},
};
fn blocked(seed: u64, b: Biome, p: V2, r: f32) -> bool {
    let cx = (p.x / CELL).floor() as i32;
    let cy = (p.y / CELL).floor() as i32;
    for y in cy - 1..=cy + 1 {
        for x in cx - 1..=cx + 1 {
            if region(seed, b, x, y) == Region::Wall
                && p.x > x as f32 * CELL - r
                && p.x < (x + 1) as f32 * CELL + r
                && p.y > y as f32 * CELL - r
                && p.y < (y + 1) as f32 * CELL + r
            {
                return true;
            }
        }
    }
    false
}
fn reference_resolve(seed: u64, b: Biome, pos: V2, r: f32) -> V2 {
    if !blocked(seed, b, pos, r) {
        return pos;
    }
    let cx = (pos.x / CELL).floor() as i32;
    let cy = (pos.y / CELL).floor() as i32;
    // Resolve the UNION, not each adjoining tile independently: sequential
    // projections can oscillate forever inside a two-cell-thick wall.
    for ring in 1i32..=7 {
        let mut best = None;
        let mut distance = f32::INFINITY;
        for y in cy - ring..=cy + ring {
            for x in cx - ring..=cx + ring {
                if region(seed, b, x, y) == Region::Wall {
                    continue;
                }
                let p = V2::new(
                    pos.x.clamp(x as f32 * CELL + r, (x + 1) as f32 * CELL - r),
                    pos.y.clamp(y as f32 * CELL + r, (y + 1) as f32 * CELL - r),
                );
                let d = (p - pos).length_sq();
                if d < distance && !blocked(seed, b, p, r) {
                    distance = d;
                    best = Some(p);
                }
            }
        }
        if let Some(p) = best {
            return p;
        }
    }
    pos // unreachable with the guaranteed 12-cell road network and current radii
}

#[test]
fn collision_fast_path_matches_original_across_48000_queries() {
    for b in Biome::ALL {
        for seed in [1, 42, 999, u64::MAX] {
            for n in 0..1500 {
                let p = V2::new(
                    n as f32 * 17.37 - 11000.0,
                    (n as f32 * 0.371).sin() * 5000.0,
                );
                let r = [4.0, 10.0, 15.0, 30.0][n % 4];
                assert_eq!(
                    stage::resolve(seed, b, p, r),
                    reference_resolve(seed, b, p, r),
                    "{b:?} {seed} {n}"
                );
            }
        }
    }
}
#[test]
fn cached_neighbourhood_reuse_and_seed_changes_match_fresh_cache() {
    let mut shared = Geometry::default();
    for b in Biome::ALL {
        for seed in [1, 42, 999] {
            for n in 0..40 {
                let p = V2::new(400.0 + n as f32 * 3.0, 450.0);
                let v = V2::new(-20.0, 40.0);
                for _ in 0..5 {
                    let mut fresh = Geometry::default();
                    assert_eq!(
                        shared.move_actor(seed, b, p, v, V2::ZERO, 15.0, true),
                        fresh.move_actor(seed, b, p, v, V2::ZERO, 15.0, true)
                    );
                }
            }
        }
    }
}
