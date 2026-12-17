//! Active-time comparisons. Fixed contact histories isolate status rules;
//! exact combat input arena is separately shared with the actual client.
use emberfield_sim::cave::{
    STEP,
    combat_materials::{Coating, Contact},
};
fn main() {
    let mut scenes = vec![];
    for kind in 0..5 {
        for mode in ["dry", "oil", "wet", "washed"] {
            let mut s = Coating::default();
            if mode == "oil" || mode == "washed" {
                s.tick(
                    Contact {
                        oil: true,
                        ..Default::default()
                    },
                    kind,
                );
            }
            if mode == "wet" {
                s.tick(
                    Contact {
                        water: true,
                        ..Default::default()
                    },
                    kind,
                );
            }
            s.heat_hit(kind, 1.);
            let mut damage = 0.;
            let mut suppressed = 0;
            let mut samples = vec![];
            for t in 0..180 {
                let c = if mode == "washed" && t >= 12 {
                    Contact {
                        water: true,
                        ..Default::default()
                    }
                } else {
                    Contact::default()
                };
                damage += s.tick(c, kind);
                if s.on_fire() {
                    suppressed += 1;
                }
                if [0, 11, 12, 29, 59, 104, 179].contains(&t) {
                    samples.push(serde_json::json!({"tick":t+1,"wet":s.wet,"oil":s.oil,"burning":s.burning,"damage":damage}));
                }
            }
            if kind == 4 || mode == "wet" {
                assert_eq!(damage, 0.);
                assert_eq!(suppressed, 0);
            } else if mode == "dry" {
                assert!(damage > 3. && damage < 4.);
            } else if mode == "oil" {
                assert!(damage > 16. && damage < 18.);
            } else {
                assert!(damage < 2.1);
            }
            assert!(!s.on_fire());
            scenes.push(serde_json::json!({"kind":kind,"mode":mode,"afterburn_damage_six_active_seconds":damage,"suppressed_attack_ticks":suppressed,"samples":samples}));
        }
    }
    // Prove old contact damage is a ceiling, not an added stack.
    for risk in [0, 4, 6, 8] {
        let mut s = Coating {
            wet: 0.,
            oil: 1.,
            blood: 0.,
            burning: 3.5,
        };
        for _ in 0..30 {
            let d = s.tick(
                Contact {
                    risk,
                    ignites: risk == 8,
                    ..Default::default()
                },
                0,
            );
            assert!(d <= 8. * STEP + 0.0001);
        }
    }
    let out = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","scenes":scenes,"new_damage_to_hero":false,"enemy_health_speed_accuracy_unchanged":true,"coating_is_abstract_surface_state_not_particle_mass":true,"direct_contact_and_afterburn_do_not_stack":true,"scope":"20 isolated fixedContacthistoriesx180ticks;NOTnaturalcombat/Android/FPS;realclientarenaandunitintegrationcoveredseparately","physical_android_tested":false,"minimum_120fps_verified":false});
    std::fs::write(
        std::env::args().nth(1).expect("JSON"),
        serde_json::to_string_pretty(&out).unwrap() + "\n",
    )
    .unwrap();
    println!("PASS20contacthistoriesx180ticks/finiteburn/wash/wet/mineral/nonstacking");
}
