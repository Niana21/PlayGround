//! Debug desktop inspection of an unedited generated seam, not natural arrival.
use super::*;
use emberfield_sim::cave_world::{
    Province, nature,
    seams::{self, Seam},
};
fn chosen(g: &Cave) -> Seam {
    let index = std::env::var("EMBERFIELD_SEAM_LAB64")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(5);
    let f = nature::rasterize_base(&g.world);
    seams::plan(&g.world, &f)
        .into_iter()
        .find(|s| s.province == Province::ALL[index])
        .expect("selected seed has province seam")
}
pub(super) fn prepare(g: &mut Cave) {
    let s = chosen(g);
    g.pos = s.left();
    g.vel = V2::ZERO;
    g.aim = V2::new(1., 0.);
    g.foes.clear();
    g.flora = Default::default();
    g.offers.clear();
    g.world.benches.clear();
    for c in &mut g.world.caches {
        c.taken = true;
    }
    eprintln!(
        "SEAM64_PREPARED seed{} {:?};relocatedstart;enemies/florasuppressed;naturalfield/starterstats/regen/fuelunchanged;NOTnaturalarrival",
        g.world.seed, s
    );
}
pub(super) fn audit(state: Res<Run>, mut seam: Local<Option<Seam>>, mut last: Local<Option<u32>>) {
    if std::env::var_os("EMBERFIELD_SEAM_LAB64").is_none() {
        return;
    }
    let s = seam.get_or_insert_with(|| chosen(&state.cave));
    let g = &state.cave;
    if last.is_some_and(|t| t == g.tick) {
        return;
    }
    *last = Some(g.tick);
    let mut soil = 0;
    let mut rock = 0;
    for y in s.y - 11..=s.y + 11 {
        for x in s.x..s.x + s.width {
            match g.field.get(x, y) {
                Matter::Soil => soil += 1,
                Matter::Rock => rock += 1,
                _ => {}
            }
        }
    }
    let clear = (s.x - 4..=s.x + s.width + 4).all(|x| !g.blocked(V2::new(x as f32, s.y as f32)));
    eprintln!(
        "SEAM64_AUDIT {}",
        serde_json::json!({"tick":g.tick,"seed":g.world.seed,"province":format!("{:?}",s.province),"rect":[s.x,s.y,s.width,23],"hero":[g.pos.x,g.pos.y],"vel":[g.vel.x,g.vel.y],"hp":g.hp,"fuel":g.fuel,"grounded":g.grounded,"soil":soil,"rock":rock,"corridor_clear":clear,"camera":[state.cam.x,state.cam.y],"aim":[g.aim.x,g.aim.y],"menu":state.menu,"paused":state.paused,"wand":state.wand})
    );
}
