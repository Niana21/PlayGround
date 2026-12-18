use emberfield_sim::{Balance, Game, V2};
#[test]
fn rapid_volleys_allow_the_recovery_pose_without_reducing_fire_rate() {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    let mut g = Game::new(41, b);
    g.player.haste = 5.0;
    g.player.shots = 1;
    g.time_stop = 1000.0;
    g.spawn_enemy(0, g.player.pos + V2::new(180.0, 0.0));
    g.enemies[0].hp = 1_000_000.0;
    let mut reached_recovery = false;
    let mut fired = std::collections::BTreeSet::new();
    for _ in 0..30 {
        g.tick(V2::ZERO);
        for b in &g.bolts {
            fired.insert(b.id);
        }
        if g.player.attack_flash > 0.0 && g.player.attack_flash < 0.055 {
            reached_recovery = true;
        }
    }
    assert!(
        fired.len() >= 6,
        "the regression fixture must actually fire repeated volleys"
    );
    assert!(
        reached_recovery,
        "rapid volleys keep restarting the pose before recovery"
    );
}
