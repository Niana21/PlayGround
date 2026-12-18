//! Reproducible current interpreter audit; prepared recipes, NOT full balance/FPS.
use emberfield_sim::cave_wand::{Rune, Wand};
use serde_json::json;
use std::{env, fs};
fn recipe(name: &str, deck: [Rune; 3], cursor: usize) -> serde_json::Value {
    let mut w = Wand {
        deck,
        cursor,
        ..Wand::starter(0)
    };
    let p = w.preview();
    let receipt = w.cast();
    assert_eq!(receipt, Some(p));
    json!({"name":name,"deck":deck.map(|r|r.name()),"cursor_before":cursor,"slots":&p.slots[..p.reads],"wrapped":p.wrapped,"mana_cost":p.cost,"cast_delay":p.cast_delay,"recharge":p.recharge_time,"wait_after":w.wait(),"projectiles":p.projectiles().iter().map(|s|json!({"kind":s.kind,"speed":s.speed,"damage":s.damage})).collect::<Vec<_>>()})
}
fn main() {
    let mut states = 0;
    let mut valid = 0;
    let mut max_reads = 0;
    let mut max_shots = 0;
    let mut max_mana = 0_f32;
    for a in Rune::ALL {
        for b in Rune::ALL {
            for c in Rune::ALL {
                for cursor in 0..3 {
                    let w = Wand {
                        deck: [a, b, c],
                        cursor,
                        ..Wand::starter(0)
                    };
                    let p = w.preview();
                    let before = w.clone();
                    let mut trial = w.clone();
                    let actual = trial.cast();
                    assert!(p.reads <= 3 && p.count <= 2);
                    max_reads = max_reads.max(p.reads);
                    max_shots = max_shots.max(p.count);
                    max_mana = max_mana.max(p.cost);
                    if p.count > 0 {
                        valid += 1;
                        assert_eq!(actual, Some(p));
                        assert_eq!(trial.mana, before.mana - p.cost);
                        let mut poor = w.clone();
                        poor.mana = p.cost - 0.01;
                        let available = poor.preview_available();
                        let mana = poor.mana;
                        assert_eq!(poor.cast().is_some(), available.count > 0);
                        assert_eq!(poor.mana, mana - available.cost);
                        let mut full = w.clone();
                        assert!(full.cast_with_capacity(p.count - 1).is_none());
                        assert_eq!(full, w);
                    } else {
                        assert!(actual.is_none());
                        assert_eq!(trial.mana, w.mana - p.cost);
                        assert!(trial.recharging());
                    }
                    assert_eq!(w, before);
                    states += 1;
                }
            }
        }
    }
    let recipes = vec![
        recipe("mixed", [Rune::Twin, Rune::Spark, Rune::Ember], 0),
        recipe("wrap", [Rune::Spark, Rune::Twin, Rune::Ember], 1),
        recipe("focus-after", [Rune::Spark, Rune::Twin, Rune::Focus], 1),
        recipe("power-bomb", [Rune::Power, Rune::Twin, Rune::Bomb], 0),
        recipe("rhythm", [Rune::Haste, Rune::Power, Rune::Spark], 0),
        recipe("reload-not-sum", [Rune::Spark; 3], 2),
    ];
    let report = json!({"status":"PASS","version":env!("CARGO_PKG_VERSION"),"unique_decks":343,"cursor_states_checked":states,"castable_states":valid,"modifier_only_states":states-valid,"max_reads_per_cast":max_reads,"max_projectiles_observed":max_shots,"max_mana_cost":max_mana,"all_valid_preview_receipts_equal":true,"available_mana_plan_commits":true,"all_insufficient_capacity_noop":true,"recipes":recipes,"scope":"Current fixed3-card non-shuffle interpreter; per-card mana, explicit spell/wand draws, prepared recipe checks not Noita parity/fullrun balance/hardwareFPS","physical_android_tested":false,"minimum_120fps_verified":false});
    let path = env::args().nth(1).expect("output JSON path");
    fs::write(path, serde_json::to_string_pretty(&report).unwrap() + "\n").unwrap();
    println!("PASS343decks/1029cursors: bounded reads/preview/mana/capacity,6recipes");
}
