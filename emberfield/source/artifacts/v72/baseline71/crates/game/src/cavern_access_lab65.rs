//! Desktop-only real-client staging/roundtrip inspections. Prepared landing
//! arrival with isolated actors, not natural surface arrival or phone proof.
use super::*;
use emberfield_sim::cave_world::{
    nature,
    seams::{self, Seam, access::Access},
};
fn selected(g: &Cave) -> (Seam, Access) {
    let f = nature::rasterize_base(&g.world);
    let ss = seams::plan(&g.world, &f);
    let index = std::env::var("EMBERFIELD_ACCESS_LAB65")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    let s = ss
        .get(index)
        .expect("inspection requires an existing seam index")
        .clone();
    let a = seams::access::inspect(&f, &s).unwrap();
    (s, a)
}
fn reversed() -> bool {
    std::env::var_os("EMBERFIELD_ACCESS_RIGHT65").is_some()
}
pub(super) fn prepare(g: &mut Cave) {
    let (s, a) = selected(g);
    g.pos = if reversed() { a.right } else { a.left };
    g.vel = V2::ZERO;
    g.foes.clear();
    g.flora = Default::default();
    g.offers.clear();
    g.world.benches.clear();
    for c in &mut g.world.caches {
        c.taken = true;
    }
    eprintln!(
        "ACCESS65_PREPARED seed{} {s:?} {a:?};nativefloorarrival;actorssuppressed;stockterrain/stats/fuel;NOTnaturalarrival",
        g.world.seed
    );
}
pub(super) fn audit(
    state: Res<Run>,
    mut chosen: Local<Option<(Seam, Access)>>,
    mut last: Local<Option<u32>>,
) {
    if std::env::var_os("EMBERFIELD_ACCESS_LAB65").is_none() {
        return;
    }
    let (s, a) = chosen.get_or_insert_with(|| selected(&state.cave));
    let g = &state.cave;
    if last.is_some_and(|t| t == g.tick) {
        return;
    }
    *last = Some(g.tick);
    let clear = (s.x - 4..=s.x + s.width + 4).all(|x| !g.blocked(V2::new(x as f32, s.y as f32)));
    let (home, away) = if reversed() {
        (a.right, a.left)
    } else {
        (a.left, a.right)
    };
    eprintln!(
        "ACCESS65_AUDIT {}",
        serde_json::json!({"tick":g.tick,"seed":g.world.seed,"province":format!("{:?}",s.province),"rect":[s.x,s.y,s.width,23],"home":[home.x,home.y],"away":[away.x,away.y],"right":reversed(),"hero":[g.pos.x,g.pos.y],"vel":[g.vel.x,g.vel.y],"hp":g.hp,"fuel":g.fuel,"grounded":g.grounded,"corridor_clear":clear,"camera":[state.cam.x,state.cam.y],"menu":state.menu,"paused":state.paused})
    );
}
