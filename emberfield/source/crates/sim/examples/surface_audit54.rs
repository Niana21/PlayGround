//! Actual-controls surface entry/ridge probes; no hero/field edits.
use emberfield_sim::{
    cave::{Cave, Controls, H, Matter, W, surface},
    cave_world::{COUNT, GENERATOR_VERSION},
};
fn main() {
    let mut rows = Vec::new();
    for seed in [0, 1, 2, 41, 42, 778, u32::MAX] {
        let mut c = Cave::new(seed);
        let x = c.world.rooms[c.world.start_room].center.x;
        let start = c.pos;
        let mut entered = None;
        for tick in 0..300 {
            let axis = if c.pos.y < 195. {
                (x + 64. - c.pos.x).signum()
            } else {
                0.
            };
            c.step(Controls {
                axis,
                ..Controls::default()
            });
            assert!(!c.blocked(c.pos));
            assert_eq!(c.fuel, 100.);
            if c.pos.y > surface::HEIGHT as f32 + 20. {
                entered = Some(tick);
                break;
            }
        }
        assert!(entered.is_some(), "seed{seed} {:?}", c.pos);
        let mut jet = Cave::new(seed);
        let mut min_y = jet.pos.y;
        for _ in 0..300 {
            jet.step(Controls {
                axis: 1.,
                thrust: true,
                ..Controls::default()
            });
            min_y = min_y.min(jet.pos.y);
            assert!(jet.pos.y >= 12.);
            assert!(!jet.blocked(jet.pos));
            if jet.pos.y < 130. {
                assert!(jet.pos.x < x + 107.);
            }
        }
        for y in 5..130 {
            assert_eq!(jet.field.get(x as i32 + 110, y), Matter::Bedrock);
        }
        rows.push(serde_json::json!({"seed":seed,"start":[start.x,start.y],"walk_entry_tick":entered.unwrap(),"walk_end":[c.pos.x,c.pos.y],"no_jump_or_thrust":true,"fuel_unchanged":true,"jet_min_y":min_y,"jet_end":[jet.pos.x,jet.pos.y],"ridge_joined_to_top":true}));
    }
    let j = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","generator_version":GENERATOR_VERSION,"dimensions":[W,H],"rooms":COUNT,"old_dimensions":[896,1152],"area_ratio":(W*H)as f64/(896.*1152.),"cell_bytes":std::mem::size_of::<emberfield_sim::cave::Cell>(),"material_field_bytes":W*H*std::mem::size_of::<emberfield_sim::cave::Cell>(),"active_window":[449,257],"controls_only":true,"no_teleport_heal_or_field_edits":true,"worlds":rows,"physical_android_tested":false,"minimum_120fps_verified":false,"limits":"Seven-seed bounded surface controls probe, not allseed proof; bounded custom valley is intentionally more restrictive than Noita's open overworld"});
    std::fs::write(
        std::env::args().nth(1).expect("output"),
        serde_json::to_string_pretty(&j).unwrap() + "\n",
    )
    .unwrap();
    println!("PASS7surfacewalks/noFlight/7ridgejetprobes/1184x1728/96rooms");
}
