//! One finite giant fungal tree rooted in a damp sediment chamber. It spans
//! several vertical chambers of THIS map, not separate generated game floors.
use super::*;
use crate::cave_world::World;
pub fn specimen(w: &World) -> flora::Plant {
    let r = &w.rooms[(crate::cave_world::LAYER_ROWS + 1) * crate::cave_world::COLS
        + (w.seed as usize % crate::cave_world::COLS)];
    let mut p = flora::Plant::new(
        r.center + V2::new(30., 34.),
        flora::Species::Tree,
        hash(w.seed ^ 0x414e4349),
    );
    p.height = 245. + (w.seed % 41) as f32;
    p.growth = 0.86;
    p.moisture = 0.85;
    p.form = habitat::Form::Blue;
    p.ancient = true;
    p
}
pub fn carve(w: &World, f: &mut Field) {
    let mut p = specimen(w);
    p.growth = 1.;
    // A connected organic shaft, not an identical rectangle across three rooms.
    for k in 0..=p.height as i32 {
        let t = k as f32 / p.height;
        let at = p.point(t);
        let radius = 14 + (t * 13.) as i32;
        for dx in -radius..=radius {
            for dy in -2..=2 {
                let (x, y) = (at.x as i32 + dx, at.y as i32 + dy);
                if f.get(x, y) != Matter::Bedrock {
                    f.put(x, y, Matter::Air);
                }
            }
        }
    }
    let r = p.root;
    f.rect(r.x as i32 - 13, r.y as i32, 27, 9, Matter::Soil);
    // A finite side pool supplies the damp-root context without burying the trunk.
    f.rect(r.x as i32 + 16, r.y as i32 - 2, 12, 8, Matter::Rock);
    f.rect(r.x as i32 + 17, r.y as i32 - 1, 10, 5, Matter::Water);
}
pub fn seed(w: &World, f: &Field) -> Option<flora::Plant> {
    let mut p = specimen(w);
    for dy in 0..26 {
        for dx in [0, -3, 3, -6, 6, -10, 10] {
            let (x, y) = (p.root.x as i32 + dx, p.root.y as i32 + dy);
            if f.get(x, y) == Matter::Soil && f.get(x, y - 1) == Matter::Air {
                p.root = V2::new(x as f32, y as f32);
                return Some(p);
            }
        }
    }
    None
}
