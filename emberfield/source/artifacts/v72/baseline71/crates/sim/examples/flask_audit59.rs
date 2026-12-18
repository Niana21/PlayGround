//! Bounded finite-transfer and consequence comparisons. Prepared, not natural play.
use emberfield_sim::{
    V2,
    cave::{
        Field, Matter,
        flask::{Action, CAPACITY, Flask},
        thermal,
    },
};
fn count(f: &Field, m: Matter) -> usize {
    f.cells.iter().filter(|c| c.mat == m).count()
}
fn energy(f: &Field, b: &Flask) -> u64 {
    f.cells.iter().map(|c| c.enthalpy() as u64).sum::<u64>() + b.enthalpy()
}
fn main() {
    let mut rows = vec![];
    for mat in [Matter::Water, Matter::Oil] {
        let mut f = Field::empty();
        let mut b = Flask::default();
        f.rect(90, 95, 105, 70, Matter::Bedrock);
        f.rect(92, 97, 101, 66, Matter::Air);
        f.rect(93, 143, 98, 20, mat);
        let n = count(&f, mat);
        let e = energy(&f, &b);
        let mut moved = 0;
        for t in 0..720 {
            let (pos, aim, action) = if t < 240 {
                (V2::new(135.5, 153.5), V2::new(1., 0.), Action::Fill)
            } else if t < 480 {
                (V2::new(135.5, 110.5), V2::new(0., 1.), Action::Pour)
            } else {
                (V2::new(135.5, 153.5), V2::new(1., 0.), Action::Fill)
            };
            moved += b.tick(&mut f, pos, aim, action);
            f.tick(V2::new(140., 130.));
            assert_eq!(count(&f, mat) + b.amount(), n, "{mat:?}tick{t}");
            assert_eq!(energy(&f, &b), e);
        }
        assert!(moved >= CAPACITY * 2);
        assert!(b.amount() > 0);
        rows.push(serde_json::json!({"scene":format!("finite_roundtrip_{mat:?}"),"ticks":720,"initial_mass":n,"final_world":count(&f,mat),"final_vessel":b.amount(),"transferred":moved,"exact_mass_each_tick":true,"exact_enthalpy_each_tick":true}));
    }
    // Same small burning timber and thermal state, one with transported finite
    // water, one control. No spawned water in the treatment after carry begins.
    let mut f = Field::empty();
    f.rect(90, 95, 180, 75, Matter::Bedrock);
    f.rect(92, 97, 176, 71, Matter::Air);
    f.rect(98, 150, 2, 18, Matter::Rock);
    f.rect(117, 150, 2, 18, Matter::Rock);
    f.rect(100, 156, 17, 12, Matter::Water);
    let mut b = Flask::default();
    for _ in 0..180 {
        b.tick(&mut f, V2::new(100.5, 166.5), V2::new(1., 0.), Action::Fill);
        f.tick(V2::new(140., 145.));
    }
    assert!(b.amount() > 80);
    let collected = b.amount();
    // Seal a remote reservoir, so only the carried water can reach the timber.
    f.rect(119, 97, 3, 71, Matter::Bedrock);
    f.rect(166, 149, 2, 19, Matter::Rock);
    f.rect(189, 149, 2, 19, Matter::Rock);
    f.rect(174, 164, 8, 4, Matter::Wood);
    for x in 174..182 {
        f.ignite(x, 164);
    }
    let mut control = f.clone();
    let mut treated = f;
    let mut control_burn_peak = 0;
    let mut treatment_burn_peak = 0;
    let mut max_steam = 0;
    let initial_total =
        count(&treated, Matter::Water) + count(&treated, Matter::Steam) + b.amount();
    let mut history = vec![];
    for t in 0..360 {
        // Local drop over the burning cap. The held position is intentionally fixed
        // for isolated physics, not advertised as an actual player route.
        b.tick(
            &mut treated,
            V2::new(178.5, 132.5),
            V2::new(0., 1.),
            Action::Pour,
        );
        treated.tick(V2::new(178., 145.));
        control.tick(V2::new(178., 145.));
        let burn = |f: &Field| {
            f.cells
                .iter()
                .filter(|c| c.mat == Matter::Wood && c.life > 0)
                .count()
        };
        control_burn_peak = control_burn_peak.max(burn(&control));
        treatment_burn_peak = treatment_burn_peak.max(burn(&treated));
        max_steam = max_steam.max(count(&treated, Matter::Steam));
        assert_eq!(
            count(&treated, Matter::Water) + count(&treated, Matter::Steam) + b.amount(),
            initial_total
        );
        if [0, 29, 89, 179, 359].contains(&t) {
            history.push(serde_json::json!({"tick":t+1,"treated_wood":count(&treated,Matter::Wood),"control_wood":count(&control,Matter::Wood),"treated_burning":burn(&treated),"control_burning":burn(&control),"vessel":b.amount(),"steam":count(&treated,Matter::Steam)}));
        }
    }
    let saved = count(&treated, Matter::Wood) as i32 - count(&control, Matter::Wood) as i32;
    assert!(saved > 0, "no actual rescue: {history:?}");
    assert_eq!(b.amount(), 0);
    rows.push(serde_json::json!({"scene":"finite_carried_water_vs_same_fire_without_pour","collected":collected,"water_equivalent_each_tick_conserved":true,"saved_wood_cells":saved,"peak_steam":max_steam,"control_peak_burning_wood":control_burn_peak,"treated_peak_burning_wood":treatment_burn_peak,"samples":history}));
    // Oil transfer retains original remaining chemical energy, never refills fuel.
    let mut f = Field::empty();
    f.rect(100, 120, 24, 10, Matter::Oil);
    let mut b = Flask::default();
    let fuel_before: u64 = f.cells.iter().map(|c| c.fuel as u64).sum();
    for t in 0..100 {
        let pos = V2::new(95.5, 124.5);
        b.tick(&mut f, pos, V2::new(1., 0.), Action::Fill);
        f.tick(V2::new(110., 130.));
        if t > 40 {
            break;
        }
    }
    let fuel_after: u64 = f.cells.iter().map(|c| c.fuel as u64).sum::<u64>()
        + b.contents().iter().map(|c| c.fuel as u64).sum::<u64>();
    assert_eq!(fuel_before, fuel_after);
    assert!(f.cells.iter().all(|c| c.heat <= thermal::MAX_HEAT));
    let result = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","scenes":rows,"capacity":CAPACITY,"new_materials":0,"new_rooms":0,"scope":"Prepared isolated finite scenes; live gravity/thermal/material ticks; not Android, not natural traversal; vessel is single-liquid and inert bounded inventory, no chemistry/pressure/bottle throwing","physical_android_tested":false,"minimum_120fps_verified":false});
    std::fs::write(
        std::env::args().nth(1).expect("JSON path"),
        serde_json::to_string_pretty(&result).unwrap() + "\n",
    )
    .unwrap();
    println!("PASS2x720finite_roundtrip_ticks+360water/firecontrolcomparison/oilfuelconserved");
}
