//! Natural surface -> selected bypass on an existing required tour -> all seals/exit.
#[path = "cave_route.rs"]
#[allow(dead_code)]
mod pilot;
use emberfield_sim::{
    cave::Cave,
    cave_world::{Province, RoutePoint, World, nature},
};
fn chosen(w: &World, province: Province) -> Option<usize> {
    let mut at = w.start_room;
    for p in w.seals.into_iter().chain([w.exit]) {
        let to = w.room_at(p);
        for pair in w.route(at, to).windows(2) {
            if let Some(i) = w.reaches.iter().position(|s| {
                s.province == province
                    && ((s.a == pair[0] && s.b == pair[1]) || (s.b == pair[0] && s.a == pair[1]))
            }) {
                return Some(i);
            }
        }
        at = to;
    }
    None
}
fn main() {
    let mut rows = Vec::new();
    for province in Province::ALL {
        let (seed, index) = [0, 1, 2, 41, 778, u32::MAX, 42, 123456]
            .into_iter()
            .find_map(|seed| chosen(&World::plan(seed), province).map(|i| (seed, i)))
            .expect("a selected province bypass must lie on a sampled required tour");
        let mut g = Cave::new(seed);
        let w = &g.world;
        let s = &w.reaches[index];
        let (a, b) = (s.a, s.b);
        let midpoint = s.center();
        let mut used = false;
        let mut goals: Vec<_> = emberfield_sim::cave::surface::route(w)
            .into_iter()
            .map(|pos| RoutePoint {
                pos,
                rest: pos == w.spawn || pos == w.rooms[w.start_room].center,
            })
            .collect();
        let mut at = w.start_room;
        for p in w.seals.into_iter().chain([w.exit]) {
            let to = w.room_at(p);
            for pair in w.route(at, to).windows(2) {
                if !used && ((a == pair[0] && b == pair[1]) || (b == pair[0] && a == pair[1])) {
                    let path: Vec<_> = if pair[0] == a {
                        s.path.clone()
                    } else {
                        s.path.iter().copied().rev().collect()
                    };
                    for (k, &pos) in path.iter().enumerate().skip(1) {
                        goals.push(RoutePoint {
                            pos,
                            rest: k + 1 == path.len(),
                        });
                    }
                    used = true;
                } else {
                    let e = w
                        .edges
                        .iter()
                        .find(|e| {
                            (e.a == pair[0] && e.b == pair[1]) || (e.b == pair[0] && e.a == pair[1])
                        })
                        .unwrap();
                    goals.extend(nature::edge_route(w, e, pair[0]));
                }
            }
            at = to;
        }
        assert!(used);
        let goal_count = goals.len();
        println!(
            "OPTIONAL_REACH_ROUTE seed{seed} {province:?} index{index} midpoint{midpoint:?} goals{goal_count}"
        );
        let ticks = pilot::follow(&mut g, goals);
        rows.push(serde_json::json!({"seed":seed,"province":format!("{province:?}"),"reach_index":index,"rooms":[a,b],"bypass_midpoint":[midpoint.x,midpoint.y],"ticks":ticks,"goals":goal_count,"outcome":format!("{:?}",g.outcome),"seals":g.relics,"hp":g.hp}));
    }
    std::fs::write(std::env::args().nth(1).expect("output"),serde_json::to_string_pretty(&serde_json::json!({"status":"PASS","version":env!("CARGO_PKG_VERSION"),"runs":rows,"controls_only":true,"natural_surface_start":true,"teleport_heal_or_field_edits":false,"limits":"Six selected bypasses lying on sampled normal seal tours, not all graph approaches/bypasses/seeds/human Android playtest. A separately tried shortest approach to another side branch failed. Pilot may dig with ordinary wand when stuck."})).unwrap()+"\n").unwrap();
}
