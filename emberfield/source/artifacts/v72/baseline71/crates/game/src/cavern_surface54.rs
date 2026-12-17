//! Original surface palette/forest silhouettes and worn physical masonry skin.
use super::*;
pub(super) fn sky(g: &Cave, x: i32, y: i32) -> Option<[u8; 3]> {
    if !(5..cave::surface::GROUND).contains(&y) {
        return None;
    }
    let cx = g.world.rooms[g.world.start_room].center.x as i32;
    if y >= 158 - ((x - cx - 8).max(0) * 8 / 5) || x <= cx - 440 + (158 - y).max(0) / 8 {
        return None;
    }
    let t = y.clamp(0, 158) as u16;
    let mut c = [
        (54 + t * 37 / 158) as u8,
        (57 + t * 31 / 158) as u8,
        (83 + t * 26 / 158) as u8,
    ];
    // Quiet angular mountain ranges, then a nearer tree line. All coordinates
    // are world-locked; no camera-relative noise, no sampled reference pixels.
    let far = 84 + noise(g.world.seed ^ 0x534b5931, x, 0, 79, 1) / 24;
    let near = 112 + noise(g.world.seed ^ 0x534b5932, x, 0, 49, 1) / 34;
    if y > far {
        c = [55, 58, 78];
    }
    if y > near {
        c = [39, 50, 61];
    }
    c = look57::forest(g.world.seed, x, y, c);
    Some(c)
}
pub(super) fn skin(g: &Cave, x: i32, y: i32, m: Matter, c: [u8; 3]) -> [u8; 3] {
    if y < cave::surface::HEIGHT && m == Matter::Bedrock {
        let grain =
            hash(g.world.seed ^ (x as u32).wrapping_mul(197) ^ (y as u32).wrapping_mul(787));
        let body = noise(g.world.seed ^ 0x53544f4e, x, y, 21, 13);
        let mut col = if body < 350 {
            [27, 32, 37]
        } else if grain.is_multiple_of(23) {
            [52, 61, 62]
        } else {
            [36, 44, 49]
        };
        if g.field.get(x, y - 1) == Matter::Air {
            col = [73, 87, 73];
        }
        if (y + x.div_euclid(7)).rem_euclid(19) == 0 && body > 530 {
            col = col.map(|c| (c as u16 * 79 / 100) as u8);
        }
        return col;
    }
    if m == Matter::Rock {
        let r = &g.world.rooms[g.world.room_at(V2::new(x as f32, y as f32))];
        let (dx, dy) = (x - r.center.x as i32, y - r.center.y as i32);
        if r.refuge
            && ((30..=34).contains(&dx.abs()) && (-30..=60).contains(&dy)
                || dx.abs() <= 34 && (-32..=-27).contains(&dy))
        {
            let edge =
                dy.rem_euclid(7) == 0 || (dx + (dy.div_euclid(7) % 2) * 5).rem_euclid(11) == 0;
            return if edge {
                c.map(|v| (v as u16 * 62 / 100) as u8)
            } else {
                [
                    c[0].saturating_add(11),
                    c[1].saturating_add(10),
                    c[2].saturating_add(4),
                ]
            };
        }
    }
    c
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn surface_sky_is_world_locked_and_does_not_paint_under_the_ridge() {
        let g = Cave::new(41);
        let x = g.world.spawn.x as i32;
        assert!(sky(&g, x, 70).is_some());
        assert_eq!(sky(&g, x, 70), sky(&g, x, 70));
        assert!(sky(&g, x, 200).is_none());
        assert!(
            sky(
                &g,
                g.world.rooms[g.world.start_room].center.x as i32 + 100,
                120
            )
            .is_none()
        );
    }
    #[test]
    fn surface_stone_has_detail_without_recolouring_deep_bedrock() {
        let g = Cave::new(41);
        assert_eq!(skin(&g, 20, 800, Matter::Bedrock, [11; 3]), [11; 3]);
        assert_ne!(skin(&g, 20, 70, Matter::Bedrock, [11; 3]), [11; 3]);
    }
    #[test]
    fn refuge_masonry_skin_does_not_change_any_cells() {
        let g = Cave::new(41);
        let old = g.field.cells.clone();
        let r = &g.world.rooms[g.world.start_room];
        for y in -32..50 {
            for x in -35..35 {
                let _ = skin(
                    &g,
                    r.center.x as i32 + x,
                    r.center.y as i32 + y,
                    Matter::Rock,
                    [45, 55, 65],
                );
            }
        }
        assert_eq!(g.field.cells, old);
    }
}
