use emberfield_sim::{Balance, Game, Phase, V2, world::Biome};
use std::time::Instant;
fn main() {
    let mut stress = false;
    let mut wide = false;
    let mut seconds = 1800_u32;
    let mut biome = Biome::Forest;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--stress" => stress = true,
            "--wide" => wide = true,
            "--seconds" => {
                seconds = args
                    .next()
                    .expect("--seconds needs a value")
                    .parse()
                    .expect("integer seconds")
            }
            "--biome" => {
                biome = match args.next().as_deref() {
                    Some("forest") => Biome::Forest,
                    Some("desert") => Biome::Desert,
                    Some("frost") => Biome::Frost,
                    Some("mire") => Biome::Mire,
                    Some("crypt") => Biome::Crypt,
                    Some("abyss") => Biome::Abyss,
                    Some("volcano") => Biome::Volcano,
                    Some("storm") => Biome::Storm,
                    _ => panic!("biome must be forest/desert/frost/mire/crypt/abyss/volcano/storm"),
                }
            }
            _ => panic!("unknown argument: {arg}"),
        }
    }
    assert!((1..=3600).contains(&seconds));
    let ticks = seconds as usize * 30;
    let mut balance = Balance::bundled().expect("bundled content");
    balance.run_seconds = seconds as f32 + 1.0;
    balance.boss_at = seconds as f32;
    let mut game = Game::in_biome(20261207, balance, biome);
    if wide {
        game.set_view_half(V2::new(1066.0, 360.0));
    }
    if stress {
        let kinds = emberfield_sim::stage::species(biome);
        for i in 0..800 {
            let a = i as f32 * 2.39996;
            let r = 80.0 + (i % 300) as f32;
            game.spawn_enemy(kinds[i % kinds.len()], V2::new(a.cos() * r, a.sin() * r));
        }
        game.player.orbit = 3;
        game.player.nova = 2;
        game.player.shots = 3;
        game.player.damage = 2.0;
        game.player.lightning = 4;
        game.player.flame = 4;
        game.player.frost = 5;
        game.player.flame = 5;
        game.player.regen = 0.5;
        game.treasures = 1;
        game.player.critical = 0.25;
    }
    let start = Instant::now();
    let mut timings = Vec::with_capacity(ticks);
    let mut peak = 0;
    let mut checks = 0;
    let mut peak_hazards = 0;
    let mut peak_remains = 0;
    for t in 0..ticks {
        game.player.hp = game.player.max_hp;
        while game.phase == Phase::Choosing {
            game.choose(0);
        }
        let at = Instant::now();
        let a = t as f32 * if stress { 0.025 } else { 0.002 };
        if stress && t % 180 == 0 {
            game.dash();
        }
        game.tick(V2::new(a.cos(), a.sin()));
        timings.push(at.elapsed().as_secs_f64() * 1000.0);
        peak = peak.max(game.enemies.len());
        peak_hazards = peak_hazards.max(game.hazards.len());
        peak_remains = peak_remains.max(game.remains.len());
        assert!(
            game.remains
                .iter()
                .all(|p| p.pos.finite() && p.velocity.finite())
        );
        assert!(game.remains.len() <= emberfield_sim::remains::MAX_REMAINS);
        checks += game.metrics.collision_checks;
        assert!(game.player.pos.finite());
        assert!(game.supplies.len() <= emberfield_sim::supplies::MAX_SUPPLIES);
        assert!(
            game.enemies
                .iter()
                .all(|e| e.pos.finite() && e.hp.is_finite())
        );
        assert!(game.hazards.iter().all(|h| h.pos.finite()));
        assert!(
            game.enemies.len() <= game.balance.max_enemies
                && game.hazards.len() <= 128
                && game.gems.len() <= 600
                && game.numbers.len() <= 96
                && game.zones.len() <= 12
                && game.arcs.len() <= 32
                && game.loot.len() <= 32
        );
        assert_ne!(game.phase, Phase::Lost);
    }
    timings.sort_by(f64::total_cmp);
    println!(
        "EMBERFIELD {} headless | stress={stress} biome={biome:?} wide={wide}",
        env!("CARGO_PKG_VERSION")
    );
    println!(
        "ticks={} simulated_seconds={:.0} wall_seconds={:.3}",
        game.ticks,
        game.elapsed,
        start.elapsed().as_secs_f64()
    );
    println!(
        "tick_ms p50={:.4} p95={:.4} p99={:.4} max={:.4}",
        timings[ticks / 2],
        timings[ticks * 95 / 100],
        timings[ticks * 99 / 100],
        timings[ticks - 1]
    );
    println!(
        "peak_enemies={peak} peak_remains={peak_remains} peak_hostile_projectiles={peak_hazards} kills={} gems={} allocated_grid_cells={} collision_checks={checks}",
        game.kills,
        game.gems.len(),
        game.allocated_grid_cells()
    );
    println!(
        "event_spawns={} distant_culls={} priority_returns={}",
        game.metrics.event_spawns, game.metrics.distant_culls, game.metrics.priority_returns
    );
    println!("navigation={:?}", game.navigation_stats());
    println!("NOTE: invulnerable desktop CPU simulation only, not Android FPS or thermal testing.");
}
