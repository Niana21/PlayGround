use super::*;
fn body(kind: BodyKind) -> Branch {
    Branch::new(
        V2::new(100., 90.),
        V2::new(100., 105.),
        V2::new(18., 0.),
        41,
        kind,
    )
}
fn bed() -> Field {
    let mut f = Field::empty();
    f.rect(15, 140, 250, 10, Matter::Bedrock);
    f
}
#[test]
fn gravity_and_rotation_are_finite() {
    let mut f = bed();
    let mut b = body(BodyKind::Wood);
    for t in 0..90 {
        if b.tick(&mut f, V2::new(220., 120.), V2::ZERO, t) {
            break;
        }
        assert!(b.pos.finite() && b.spin.is_finite());
    }
    assert!(b.pos.y > 100.);
}
#[test]
fn wood_buoyancy_and_bone_sinking_differ() {
    let mut f = Field::empty();
    f.rect(30, 30, 200, 200, Matter::Water);
    let mut wood = body(BodyKind::Wood);
    let mut bone = body(BodyKind::Bone);
    for t in 0..15 {
        wood.tick(&mut f, V2::ZERO, V2::ZERO, t);
        bone.tick(&mut f, V2::ZERO, V2::ZERO, t);
    }
    assert!(wood.vel.y < 0. && bone.vel.y > 0.);
}
#[test]
fn high_speed_does_not_tunnel_floor() {
    let mut f = bed();
    let mut b = body(BodyKind::Bone);
    b.vel.y = 130.;
    for t in 0..100 {
        b.tick(&mut f, V2::ZERO, V2::ZERO, t);
        assert!(b.point(0.).y < 141. && b.point(1.).y < 141.);
    }
}
#[test]
fn off_center_impulse_spins_more_than_centre() {
    let mut a = body(BodyKind::Wood);
    let mut b = a.clone();
    a.spin = 0.;
    b.spin = 0.;
    a.impulse(a.pos, V2::new(35., 0.));
    b.impulse(b.point(1.), V2::new(35., 0.));
    assert!(a.spin.abs() < 0.01 && b.spin.abs() > 0.1);
}
#[test]
fn sleep_is_not_an_air_timeout() {
    let mut f = Field::empty();
    let mut b = body(BodyKind::Wood);
    for t in 0..200 {
        assert!(!b.tick(&mut f, V2::ZERO, V2::ZERO, t));
    }
    assert!(!f.cells.iter().any(|c| c.mat == Matter::Wood));
}
#[test]
fn water_cools_hot_body() {
    let mut f = Field::empty();
    f.rect(30, 30, 200, 200, Matter::Water);
    let mut b = body(BodyKind::Wood);
    b.heat = 640.;
    for t in 0..15 {
        b.tick(&mut f, V2::ZERO, V2::ZERO, t);
    }
    assert!(b.heat < 100. && b.fuel > 0.9);
}
#[test]
fn stationary_bones_can_be_kicked() {
    let mut f = bed();
    let mut b = Branch::new(
        V2::new(90., 139.),
        V2::new(100., 139.),
        V2::ZERO,
        1,
        BodyKind::Bone,
    );
    b.rest = 45;
    b.tick(&mut f, V2::new(95., 131.), V2::new(70., 0.), 1);
    assert!(b.vel.x > 0.);
}
#[test]
fn resting_bone_wakes_without_support() {
    let mut f = Field::empty();
    let mut b = body(BodyKind::Bone);
    b.rest = 45;
    b.vel = V2::ZERO;
    b.tick(&mut f, V2::ZERO, V2::ZERO, 1);
    assert!(b.vel.y > 0. && b.rest < 45);
}
#[test]
fn procedural_anatomy_is_not_one_mirrored_skeleton() {
    let mut shapes = std::collections::BTreeSet::new();
    for seed in 0..64 {
        let b = crate::cave_world::nature::ruins::skeleton(V2::ZERO, seed);
        assert!(b.len() > 12 && b.len() < 80);
        shapes.insert(format!("{b:?}"));
    }
    assert_eq!(shapes.len(), 64);
}
#[test]
fn bullet_detaches_real_bone_without_creating_wood() {
    let mut c = Cave::new(41);
    let r = c.flora.remnants.iter().find(|r| !r.mine).unwrap();
    let at = (r.bones[0].a + r.bones[0].b) * 0.5;
    assert!(c.flora.hit(at, false, 30.));
    assert!(c.flora.branches.iter().any(|b| b.kind == BodyKind::Bone));
}

#[test]
fn flat_support_manifold_sleeps_rods_of_varied_angles_and_lengths() {
    for kind in [BodyKind::Wood, BodyKind::Bone] {
        for i in 0..16 {
            let mut f = Field::empty();
            f.rect(0, 140, W as i32, 10, Matter::Bedrock);
            let mut b = body(kind);
            b.pos.x = 500.;
            b.angle = i as f32 * 0.37;
            b.length = 8. + i as f32 * 1.6;
            b.vel = V2::new(-80., -12.);
            b.spin = -1.2;
            let mut settled = false;
            for t in 0..900 {
                if b.tick(&mut f, V2::ZERO, V2::ZERO, t) || b.rest >= 45 {
                    settled = true;
                    break;
                }
            }
            assert!(settled, "{kind:?} angle{i}: {b:?}");
        }
    }
}
