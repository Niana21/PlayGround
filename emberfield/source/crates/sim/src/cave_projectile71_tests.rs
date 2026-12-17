use super::*;
fn scene() -> Cave {
    let mut c = Cave::fixture(41);
    c.field = Field::empty();
    c.pos = V2::new(100.5, 100.5);
    c.foes.clear();
    c.flora = Default::default();
    c.field.rect(40, 109, 180, 3, Matter::Bedrock);
    c
}
fn hostile(at: V2) -> Shot {
    Shot {
        pos: at,
        vel: V2::ZERO,
        kind: 0,
        hostile: true,
        life: 1.,
        damage: 9.,
        bounced: 0,
        flight: Default::default(),
        hit_mask: 0,
    }
}
#[test]
fn hostile_contact_radius_cannot_damage_player_through_one_cell_wall() {
    let mut c = scene();
    c.field.rect(104, 80, 1, 29, Matter::Bedrock);
    assert!(!c.blocked(c.pos));
    c.shots.push(hostile(V2::new(105.5, 100.5)));
    c.step(Controls::default());
    assert_eq!(c.hp, 100.);
    assert_eq!(c.shots.len(), 1);
}
#[test]
fn unobstructed_hostile_contact_keeps_existing_damage() {
    let mut c = scene();
    c.shots.push(hostile(V2::new(105.5, 100.5)));
    c.step(Controls::default());
    assert_eq!(c.hp, 91.);
    assert!(c.shots.is_empty());
}
#[test]
fn left_hand_one_pixel_wall_has_the_same_shielding_as_right_hand_wall() {
    let mut c = scene();
    c.field.rect(96, 80, 1, 29, Matter::Bedrock);
    assert!(!c.blocked(c.pos));
    c.shots.push(hostile(V2::new(95.5, 100.5)));
    c.step(Controls::default());
    assert_eq!(c.hp, 100.);
    assert_eq!(c.shots.len(), 1);
}
#[test]
fn removing_the_barrier_allows_a_live_projectile_to_hit_on_the_next_tick() {
    let mut c = scene();
    c.field.rect(104, 80, 1, 29, Matter::Bedrock);
    assert!(!c.blocked(c.pos));
    c.shots.push(hostile(V2::new(105.5, 100.5)));
    c.step(Controls::default());
    assert_eq!(c.hp, 100.);
    c.field.rect(104, 80, 1, 29, Matter::Air);
    c.step(Controls::default());
    assert_eq!(c.hp, 91.);
    assert!(c.shots.is_empty());
}
#[test]
fn moving_projectile_collides_with_real_terrain_without_remote_player_damage() {
    let mut c = scene();
    c.field.rect(104, 80, 1, 29, Matter::Bedrock);
    assert!(!c.blocked(c.pos));
    let mut s = hostile(V2::new(110.5, 100.5));
    s.vel = V2::new(-300., 0.);
    c.shots.push(s);
    c.step(Controls::default());
    assert_eq!(c.hp, 100.);
    assert!(c.shots.is_empty());
    assert_eq!(c.field.get(104, 100), Matter::Bedrock);
}
#[test]
fn water_is_not_a_wall_and_two_simultaneous_open_hits_keep_existing_iframes() {
    let mut c = scene();
    c.field.put(104, 100, Matter::Water);
    c.shots.push(hostile(V2::new(105.5, 100.5)));
    c.shots.push(hostile(V2::new(105.5, 100.5)));
    c.step(Controls::default());
    assert_eq!(c.hp, 91.);
    assert!(c.shots.is_empty());
}
#[test]
fn contact_fix_does_not_extend_projectile_radius() {
    let mut c = scene();
    c.shots.push(hostile(V2::new(106.5, 100.5)));
    c.step(Controls::default());
    assert_eq!(c.hp, 100.);
    assert_eq!(c.shots.len(), 1);
}
