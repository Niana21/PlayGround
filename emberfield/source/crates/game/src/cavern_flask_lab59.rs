//! Shared finite test arena, compiled into debug desktop and offline examples only.
//! Production world generation never calls this preparation.
use emberfield_sim::{
    V2,
    cave::{Cave, Field, Matter, flora},
};
pub const SOURCE: (i32, i32, i32, i32) = (401, 500, 58, 20);
pub fn prepare(g: &mut Cave, oil: bool) {
    g.field = Field::empty();
    g.foes.clear();
    g.offers.clear();
    g.flora = flora::Flora::default();
    for c in &mut g.world.caches {
        c.taken = true;
    }
    g.pos = V2::new(420.5, 511.5);
    g.vel = V2::ZERO;
    g.aim = V2::new(1., 0.);
    g.grounded = false;
    g.field.rect(280, 520, 410, 9, Matter::Bedrock);
    g.field.rect(397, 497, 4, 24, Matter::Rock);
    g.field.rect(459, 497, 4, 24, Matter::Rock);
    g.field.rect(
        SOURCE.0,
        SOURCE.1,
        SOURCE.2,
        SOURCE.3,
        if oil { Matter::Oil } else { Matter::Water },
    );
    g.field.rect(530, 517, 70, 3, Matter::Rock);
    g.field.rect(536, 509, 12, 8, Matter::Wood);
    // A separate small retained pool shows rejection of a different fill type.
    g.field.rect(610, 511, 34, 9, Matter::Rock);
    g.field.rect(
        613,
        512,
        28,
        5,
        if oil { Matter::Water } else { Matter::Oil },
    );
}
pub fn count(g: &Cave, m: Matter) -> usize {
    g.field.cells.iter().filter(|c| c.mat == m).count()
}
pub fn sample(g: &Cave) -> serde_json::Value {
    let hot = g
        .field
        .cells
        .iter()
        .filter(|c| matches!(c.mat, Matter::Oil | Matter::Wood) && c.life > 0)
        .count();
    serde_json::json!({"tick":g.tick,"hero":[g.pos.x,g.pos.y],"grounded":g.grounded,"fuel":g.fuel,"hp":g.hp,"wetness":g.wetness,"burning":g.burning,"flask_amount":g.flask.amount(),"flask_matter":g.flask.material().map(|m|m.name()),"flask_report":g.flask.report.name(),"flask_wait":g.flask.wait,"flask_heat":g.flask.enthalpy(),"water":count(g,Matter::Water),"steam":count(g,Matter::Steam),"oil":count(g,Matter::Oil),"wood":count(g,Matter::Wood),"burning_cells":hot,"shots":g.shots.len()})
}
