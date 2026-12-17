use emberfield_sim::save::Profile;
#[test]
fn old_v4_profile_defaults_to_original_flash_policy() {
    let p = Profile::decode(
        r#"{"version":4,"best_seconds":123,"total_kills":45,"runs":3,"low_fx":false}"#,
    )
    .unwrap();
    assert!(!p.reduced_flashes);
    assert_eq!(p.best_seconds, 123);
    assert_eq!(p.total_kills, 45);
}
#[test]
fn reduced_flashes_roundtrip_and_reset_preserve_progress() {
    let mut p = Profile {
        reduced_flashes: true,
        embers: 123,
        talents: [1, 2, 0, 0, 0, 0],
        ..Profile::default()
    };
    assert_eq!(
        Profile::decode(&serde_json::to_string(&p).unwrap()).unwrap(),
        p
    );
    p.reset_settings();
    assert!(!p.reduced_flashes);
    assert_eq!(p.embers, 123);
    assert_eq!(p.talents, [1, 2, 0, 0, 0, 0]);
}
#[test]
fn earlier_versions_also_default_to_original_policy() {
    for version in 1..=3 {
        let data = format!(
            r#"{{"version":{version},"best_seconds":7,"total_kills":8,"runs":2,"low_fx":true}}"#
        );
        let p = Profile::decode(&data).unwrap();
        assert_eq!(p.version, 4);
        assert!(!p.reduced_flashes);
        assert_eq!(p.runs, 2);
    }
}
