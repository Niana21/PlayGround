//! Desktop-only finite cover excavation; no test driver injected into Android.
use super::*;
pub(super) fn prepare(g: &mut Cave) {
    g.field = cave::Field::empty();
    g.flora = Default::default();
    g.offers.clear();
    g.world.benches.clear();
    g.world.seals = [V2::new(50., 50.); 3];
    g.world.exit = V2::new(50., 50.);
    for c in &mut g.world.caches {
        c.taken = true;
    }
    g.world.caches[0].pos = V2::new(505.5, 511.5);
    g.world.caches[0].taken = false;
    g.pos = V2::new(420.5, 511.5);
    g.vel = V2::ZERO;
    g.aim = V2::new(1., 0.);
    g.field.rect(280, 520, 410, 9, Matter::Bedrock);
    g.field.rect(448, 474, 4, 46, Matter::Bedrock);
    g.field.rect(448, 498, 4, 22, Matter::Soil);
    let mut f = g.foes[0];
    f.pos = V2::new(480.5, 511.5);
    f.origin = f.pos;
    f.kind = 1;
    f.hp = cave::creatures::health(1);
    f.cooldown = 0.;
    f.warning = 0.;
    f.memory = 0.;
    f.last_seen = f.pos;
    f.waypoint = f.pos;
    f.rethink = 0.;
    f.coating = Default::default();
    g.foes = vec![f];
    eprintln!(
        "COVER66_PREPARED finitebedrockwall/soilwindow;normalSparkandshooter;NOTnaturalworld"
    );
}
pub(super) fn audit(state: Res<Run>, mut last: Local<Option<u32>>) {
    if std::env::var_os("EMBERFIELD_COVER_LAB66").is_none() {
        return;
    }
    let g = &state.cave;
    if *last == Some(g.tick) {
        return;
    }
    *last = Some(g.tick);
    let origin = (
        state.cam.x.round() as i32 - WIDTH as i32 / 2,
        state.cam.y.round() as i32 - HEIGHT as i32 / 2,
    );
    let soil = (498..520)
        .flat_map(|y| (448..452).map(move |x| (x, y)))
        .filter(|&(x, y)| g.field.get(x, y) == Matter::Soil)
        .count();
    eprintln!(
        "COVER66_AUDIT {}",
        serde_json::json!({"tick":g.tick,"hero":[g.pos.x,g.pos.y],
        "camera":[state.cam.x,state.cam.y],"soil":soil,"hp":g.hp,"gold":g.gold,
        "foes":g.foes.iter().map(|f|serde_json::json!({"pos":[f.pos.x,f.pos.y],
            "hp":f.hp,"visible":view66::visible(g,f.pos,origin),"warning":f.warning,"memory":f.memory})).collect::<Vec<_>>(),
        "cache_visible":view66::visible(g,g.world.caches[0].pos,origin),"cache_taken":g.world.caches[0].taken,
        "friendly_shots":g.shots.iter().filter(|s|!s.hostile).count(),"hostile_shots":g.shots.iter().filter(|s|s.hostile).count()})
    );
}
