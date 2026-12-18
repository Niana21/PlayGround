use super::*;
fn fire() -> Contact {
    Contact {
        risk: 8,
        ignites: true,
        ..Default::default()
    }
}
fn water() -> Contact {
    Contact {
        water: true,
        ..Default::default()
    }
}
fn oil() -> Contact {
    Contact {
        oil: true,
        ..Default::default()
    }
}
fn actor(kind: u8) -> Foe {
    Foe {
        stagger: 0.,
        poise_wait: 0.,
        recovery: 0.,
        coating: Default::default(),
        pos: V2::new(100., 100.),
        origin: V2::new(100., 100.),
        hp: creatures::health(kind),
        cooldown: 0.,
        phase: 0.,
        kind,
        warning: 0.,
        locked_aim: V2::new(1., 0.),
        flash: 0.,
        memory: 0.,
        last_seen: V2::new(150., 100.),
        waypoint: V2::new(100., 100.),
        rethink: 0.,
    }
}
fn arena(kind: u8) -> Cave {
    let mut c = Cave::fixture(41);
    c.field = Field::empty();
    c.field.rect(70, 114, 180, 3, Matter::Bedrock);
    c.pos = V2::new(170., 105.);
    c.foes = vec![actor(kind)];
    c.flora = flora::Flora::default();
    c.offers.clear();
    for x in &mut c.world.caches {
        x.taken = true;
    }
    c
}
#[test]
fn dry_contact_ignites_only_susceptible_roles() {
    for kind in 0..5 {
        let mut s = Coating::default();
        s.tick(fire(), kind);
        assert_eq!(s.on_fire(), kind != 4);
    }
}
#[test]
fn afterburn_persists_in_cool_air_then_ends() {
    let mut s = Coating::default();
    s.tick(fire(), 0);
    let mut sum = 0.;
    for _ in 0..180 {
        sum += s.tick(Contact::default(), 0);
    }
    assert!(sum > 3. && sum < 4.);
    assert!(!s.on_fire());
    assert_eq!(s.tick(Contact::default(), 0), 0.);
}
#[test]
fn oil_without_heat_never_hurts_or_ignites() {
    let mut s = Coating::default();
    for _ in 0..100 {
        assert_eq!(s.tick(oil(), 0), 0.);
        assert!(!s.on_fire());
    }
    assert_eq!(s.oil, 1.);
}
#[test]
fn carried_oil_increases_finite_afterburn() {
    let mut d = Coating::default();
    let mut o = Coating::default();
    o.tick(oil(), 0);
    d.tick(fire(), 0);
    o.tick(fire(), 0);
    let (mut ds, mut os) = (0., 0.);
    for _ in 0..240 {
        ds += d.tick(Contact::default(), 0);
        os += o.tick(Contact::default(), 0);
    }
    assert!(os > ds * 3. && os < 18.);
    assert!(!o.on_fire());
}
#[test]
fn water_immediately_extinguishes_without_extra_damage() {
    let mut s = Coating {
        wet: 0.,
        oil: 1.,
        blood: 0.,
        burning: 3.,
    };
    assert_eq!(s.tick(water(), 0), 0.);
    assert_eq!(s.wet, 1.);
    assert!(!s.on_fire());
}
#[test]
fn water_washes_oil_over_time_not_an_infinite_flag() {
    let mut s = Coating {
        wet: 0.,
        oil: 1.,
        blood: 0.,
        burning: 0.,
    };
    for _ in 0..12 {
        s.tick(water(), 0);
    }
    assert_eq!(s.oil, 0.);
    assert_eq!(s.wet, 1.);
}
#[test]
fn wetness_delays_ignition_but_heat_eventually_drains_it() {
    let mut s = Coating::default();
    s.tick(water(), 0);
    for _ in 0..8 {
        s.tick(fire(), 0);
        assert!(!s.on_fire());
    }
    for _ in 0..20 {
        s.tick(fire(), 0);
    }
    assert!(s.on_fire());
}
#[test]
fn continuous_water_wins_over_adjacent_oil_and_fire() {
    let mut s = Coating {
        wet: 0.,
        oil: 1.,
        blood: 0.,
        burning: 3.,
    };
    let c = Contact {
        water: true,
        oil: true,
        ..fire()
    };
    for _ in 0..90 {
        s.tick(c, 0);
        assert!(!s.on_fire());
    }
    assert_eq!(s.oil, 0.);
}
#[test]
fn coatings_dry_in_bounded_active_time() {
    let mut s = Coating {
        wet: 1.,
        oil: 1.,
        blood: 0.,
        burning: 0.,
    };
    for _ in 0..400 {
        s.tick(Contact::default(), 0);
    }
    assert_eq!(s, Coating::default());
}
#[test]
fn no_double_damage_standing_in_fire() {
    for kind in 0..5 {
        let mut s = Coating {
            wet: 0.,
            oil: 1.,
            blood: 0.,
            burning: 0.,
        };
        for _ in 0..120 {
            assert!((s.tick(fire(), kind) - 8. * STEP).abs() < 0.00001);
        }
    }
}
#[test]
fn scald_is_not_ignition_and_is_not_negated_by_wetness() {
    let mut s = Coating {
        wet: 1.,
        oil: 0.,
        blood: 0.,
        burning: 0.,
    };
    let d = s.tick(
        Contact {
            water: true,
            risk: 4,
            ..Default::default()
        },
        0,
    );
    assert_eq!(d, 4. * STEP);
    assert!(!s.on_fire());
}
#[test]
fn mineral_guard_has_no_persistent_combustion_but_takes_old_contact_damage() {
    let mut s = Coating {
        wet: 0.,
        oil: 1.,
        blood: 0.,
        burning: 3.,
    };
    assert_eq!(s.tick(fire(), 4), 8. * STEP);
    assert!(!s.on_fire());
    assert_eq!(s.tick(Contact::default(), 4), 0.);
}
#[test]
fn contact_probe_cannot_stain_through_solid_wall() {
    let mut f = Field::empty();
    f.rect(103, 94, 1, 14, Matter::Bedrock);
    f.rect(104, 94, 2, 14, Matter::Oil);
    let c = Contact::sample(&f, V2::new(100., 100.));
    assert!(c.buried);
    assert!(!c.oil && !c.water && !c.ignites);
}
#[test]
fn no_material_aura_outside_actual_body() {
    let mut f = Field::empty();
    f.put(104, 100, Matter::Oil);
    f.put(100, 105, Matter::Water);
    f.put(96, 100, Matter::Fire);
    let c = Contact::sample(&f, V2::new(100., 100.));
    assert_eq!(c, Contact::default());
}
#[test]
fn read_only_probe_and_status_do_not_change_mass_heat_or_fuel() {
    let mut f = Field::empty();
    f.rect(97, 96, 7, 9, Matter::Oil);
    let before = f.cells.clone();
    let c = Contact::sample(&f, V2::new(100., 100.));
    let mut s = Coating::default();
    for _ in 0..30 {
        s.tick(c, 0);
    }
    assert_eq!(f.cells, before);
    assert_eq!(s.oil, 1.);
}
#[test]
fn single_body_cell_of_water_is_actual_contact() {
    let mut f = Field::empty();
    f.put(103, 104, Matter::Water);
    let c = Contact::sample(&f, V2::new(100., 100.));
    assert!(c.water && !c.buried);
}
#[test]
fn invalid_coordinates_and_coatings_remain_bounded() {
    let f = Field::empty();
    for p in [
        V2::new(f32::NAN, 4.),
        V2::new(0., 0.),
        V2::new(W as f32, 80.),
    ] {
        let c = Contact::sample(&f, p);
        assert!(c.buried);
    }
    let mut s = Coating {
        wet: f32::NAN,
        oil: f32::INFINITY,
        blood: 0.,
        burning: f32::NAN,
    };
    s.tick(Contact::default(), 0);
    assert_eq!(s, Coating::default());
}
#[test]
fn buried_actor_takes_only_previous_crushing_damage() {
    let mut s = Coating {
        wet: 0.,
        oil: 1.,
        blood: 0.,
        burning: 3.,
    };
    assert_eq!(
        s.tick(
            Contact {
                buried: true,
                risk: 8,
                ..Default::default()
            },
            0
        ),
        12. * STEP
    );
}
#[test]
fn cold_ranged_behavior_and_stats_are_unchanged() {
    let mut c = arena(1);
    let hp = c.foes[0].hp;
    c.step(Controls::default());
    assert_eq!(c.foes[0].hp, hp);
    assert!(c.foes[0].warning > 0.);
    assert_eq!(c.foes[0].coating, Coating::default());
}
#[test]
fn persistent_fire_cancels_all_attack_roles_without_speed_boost() {
    for kind in 1..5 {
        let mut c = arena(kind);
        c.foes[0].coating.burning = 0.9;
        c.foes[0].warning = 0.5;
        c.step(Controls::default());
        if kind != 4 {
            assert_eq!(c.foes[0].warning, 0.);
            assert!(c.shots.is_empty());
            assert!(c.foes[0].cooldown >= 0.6);
        } else {
            assert!(c.foes[0].warning > 0.);
        }
    }
}
#[test]
fn burning_cancels_committed_dash() {
    let mut c = arena(3);
    c.foes[0].warning = -0.3;
    c.foes[0].coating.burning = 1.;
    let p = c.foes[0].pos;
    c.step(Controls::default());
    assert_eq!(c.foes[0].warning, 0.);
    assert!((c.foes[0].pos - p).length_sq() < (110. * STEP).powi(2));
}
#[test]
fn attack_recovers_after_fire_expires_with_new_windup() {
    let mut c = arena(1);
    c.foes[0].coating.burning = 0.1;
    for _ in 0..6 {
        c.step(Controls::default());
        assert!(c.shots.is_empty());
    }
    assert!(!c.foes[0].coating.on_fire());
    for _ in 0..35 {
        c.step(Controls::default());
    }
    assert!(c.foes[0].warning > 0. || !c.shots.is_empty());
}
#[test]
fn distant_sleep_freezes_status_as_well_as_previous_enemy_clock() {
    let mut c = arena(0);
    c.foes[0].pos = V2::new(900., 900.);
    c.foes[0].coating = Coating {
        wet: 0.5,
        oil: 0.8,
        blood: 0.,
        burning: 1.,
    };
    let before = c.foes[0];
    for _ in 0..10 {
        c.step(Controls::default());
    }
    assert_eq!(c.foes[0].coating, before.coating);
    assert_eq!(c.foes[0].hp, before.hp);
}
#[test]
fn death_by_afterburn_rewards_once_without_phantom_attacks() {
    let mut c = arena(1);
    c.foes[0].hp = 0.01;
    c.foes[0].coating.burning = 1.;
    let gold = c.gold;
    c.step(Controls::default());
    assert!(c.foes.is_empty() && c.shots.is_empty());
    assert_eq!(c.gold, gold + 8);
    c.step(Controls::default());
    assert_eq!(c.gold, gold + 8);
}
#[test]
fn closed_game_does_not_advance_status() {
    let mut c = arena(0);
    c.foes[0].coating.burning = 1.;
    c.outcome = Outcome::Dead;
    let before = c.foes[0];
    c.step(Controls::default());
    assert_eq!(c.foes[0].coating, before.coating);
    assert_eq!(c.foes[0].hp, before.hp);
}

#[test]
fn single_hot_spell_does_not_erase_full_wet_protection() {
    let mut s = Coating {
        wet: 1.,
        oil: 0.,
        blood: 0.,
        burning: 0.,
    };
    s.heat_hit(0, 1.);
    assert!(!s.on_fire());
    assert_eq!(s.wet, 0.75);
    s.heat_hit(0, 0.);
    assert_eq!(s.wet, 0.75);
}
#[test]
fn confirmed_ember_hit_ignites_oiled_enemy_in_empty_air() {
    let mut c = arena(1);
    c.foes[0].coating.oil = 1.;
    c.shots.push(Shot {
        pos: V2::new(98., 100.),
        vel: V2::new(30., 0.),
        life: 1.,
        kind: 1,
        hostile: false,
        damage: 1.,
        bounced: 0,
        flight: Default::default(),
        hit_mask: 0,
    });
    c.step(Controls::default());
    assert!(c.foes[0].coating.on_fire());
    assert!(c.foes[0].coating.burning > 3.);
    assert_eq!(c.foes[0].warning, 0.);
}
#[test]
fn cold_projectile_does_not_ignite_oil() {
    let mut c = arena(1);
    c.foes[0].coating.oil = 1.;
    c.shots.push(Shot {
        pos: V2::new(98., 100.),
        vel: V2::new(30., 0.),
        life: 1.,
        kind: 0,
        hostile: false,
        damage: 1.,
        bounced: 0,
        flight: Default::default(),
        hit_mask: 0,
    });
    c.step(Controls::default());
    assert!(!c.foes[0].coating.on_fire());
}
#[test]
fn close_actor_hit_does_not_jump_a_thin_wall() {
    let mut c = arena(1);
    c.foes[0].pos = V2::new(106., 100.);
    c.field.rect(102, 90, 1, 20, Matter::Bedrock);
    let before = c.foes[0].hp;
    c.shots.push(Shot {
        pos: V2::new(101., 100.),
        vel: V2::new(12., 0.),
        life: 1.,
        kind: 1,
        hostile: false,
        damage: 1.,
        bounced: 0,
        flight: Default::default(),
        hit_mask: 0,
    });
    c.step(Controls::default());
    assert!(!c.foes[0].coating.on_fire());
    assert_eq!(c.foes[0].hp, before);
}
#[test]
fn hot_blast_uses_existing_shield_map_for_status_too() {
    let mut c = arena(1);
    c.foes[0].hp = 100.;
    c.field.rect(105, 85, 1, 30, Matter::Bedrock);
    c.blast(V2::new(110., 100.), 10, true);
    assert!(!c.foes[0].coating.on_fire());
    assert_eq!(c.foes[0].hp, 100.);
    c.field.rect(105, 85, 1, 30, Matter::Air);
    c.blast(V2::new(110., 100.), 10, true);
    assert!(c.foes[0].coating.on_fire());
    assert!(c.foes[0].hp < 100.);
}
#[test]
fn blood_contact_coats_slowly_dries_and_water_washes_it() {
    let mut f = Field::empty();
    f.rect(90, 120, 12, 2, Matter::Blood);
    let c = Contact::body(&f, V2::new(95., 118.), 4);
    assert!(c.blood);
    let mut s = Coating::default();
    s.surface_tick(c, 0);
    assert_eq!(s.blood, 1.);
    assert_eq!(s.name(), "В КРОВИ");
    let mut dried = s;
    for _ in 0..400 {
        dried.surface_tick(Contact::default(), 0);
    }
    assert!(dried.blood < ACTIVE);
    assert_eq!(dried.name(), "");
    s.surface_tick(water(), 0);
    for _ in 0..40 {
        s.surface_tick(water(), 0);
    }
    assert!(s.blood < ACTIVE);
    assert_eq!(s.name(), "МОКРЫЙ");
}
#[test]
fn blood_coating_is_inert_fuel_wise() {
    let mut s = Coating::default();
    s.surface_tick(
        Contact {
            blood: true,
            ..Default::default()
        },
        0,
    );
    assert_eq!(s.blood, 1.);
    for _ in 0..100 {
        assert_eq!(s.tick(Contact::default(), 0), 0.);
        assert!(!s.on_fire());
    }
}
#[test]
fn blood_coating_never_hides_simultaneous_oil_status() {
    let mut s = Coating::default();
    s.surface_tick(
        Contact {
            blood: true,
            oil: true,
            ..Default::default()
        },
        0,
    );
    assert_eq!(s.oil, 1.);
    assert_eq!(s.blood, 1.);
    assert_eq!(s.name(), "В МАСЛЕ");
}
