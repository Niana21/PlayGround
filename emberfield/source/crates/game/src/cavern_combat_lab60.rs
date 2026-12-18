//! Prepared finite arena for desktop evidence and the shared offline audit.
use emberfield_sim::{
    V2,
    cave::{Cave, Field, Foe, Matter, flask, flora},
};
pub fn prepare(g: &mut Cave, mode: &str) {
    g.field = Field::empty();
    g.flora = flora::Flora::default();
    g.offers.clear();
    for c in &mut g.world.caches {
        c.taken = true;
    }
    g.pos = V2::new(420.5, 511.5);
    g.vel = V2::ZERO;
    g.aim = V2::new(1., 0.);
    g.grounded = false;
    g.field.rect(280, 520, 410, 9, Matter::Bedrock);
    let kind = if mode == "guard" { 4 } else { 2 };
    let x = if mode == "wash" { 444.5 } else { 460.5 };
    // Only wash fixture starts with water transferred from this finite reservoir.
    if mode == "wash" {
        g.field.rect(377, 496, 3, 24, Matter::Rock);
        g.field.rect(405, 496, 3, 24, Matter::Rock);
        g.field.rect(380, 500, 25, 20, Matter::Water);
        for _ in 0..100 {
            g.flask.tick(
                &mut g.field,
                V2::new(385.5, 517.5),
                V2::new(1., 0.),
                flask::Action::Fill,
            );
            g.field.tick(g.pos);
        }
        assert!(g.flask.amount() > 40);
    }
    if matches!(mode, "oil" | "wash" | "guard") {
        g.field.rect(x as i32 - 2, 507, 5, 9, Matter::Oil);
    }
    if mode == "wet" {
        g.field.rect(x as i32 - 2, 507, 5, 9, Matter::Water);
    }
    g.foes = vec![Foe {
        stagger: 0.,
        poise_wait: 0.,
        recovery: 0.,
        coating: Default::default(),
        pos: V2::new(x, 511.),
        origin: V2::new(x, 511.),
        hp: emberfield_sim::cave::creatures::health(kind),
        cooldown: 0.,
        phase: 0.,
        kind,
        warning: 0.,
        locked_aim: V2::new(-1., 0.),
        flash: 0.,
        memory: 0.,
        last_seen: g.pos,
        waypoint: V2::new(x, 511.),
        rethink: 0.,
    }];
}
pub fn sample(g: &Cave) -> serde_json::Value {
    let count = |m| g.field.cells.iter().filter(|c| c.mat == m).count();
    serde_json::json!({"tick":g.tick,"hero":[g.pos.x,g.pos.y],"hp":g.hp,"gold":g.gold,"flask":g.flask.amount(),"water":count(Matter::Water),"steam":count(Matter::Steam),"oil":count(Matter::Oil),"friendly_shots":g.shots.iter().filter(|s|!s.hostile).count(),"hostile_shots":g.shots.iter().filter(|s|s.hostile).count(),"foes":g.foes.iter().map(|f|serde_json::json!({"kind":f.kind,"hp":f.hp,"pos":[f.pos.x,f.pos.y],"wet":f.coating.wet,"oil":f.coating.oil,"burning":f.coating.burning,"warning":f.warning,"cooldown":f.cooldown,"contact_risk":emberfield_sim::cave::combat_materials::Contact::sample(&g.field,f.pos).risk})).collect::<Vec<_>>()})
}
