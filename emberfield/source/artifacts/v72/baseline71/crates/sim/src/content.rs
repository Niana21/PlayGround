use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EnemyDef {
    pub id: String,
    pub hp: f32,
    pub speed: f32,
    pub damage: f32,
    pub radius: f32,
    pub xp: u32,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Balance {
    pub run_seconds: f32,
    pub player_speed: f32,
    pub player_hp: f32,
    pub spawn_interval: f32,
    pub max_enemies: usize,
    pub boss_at: f32,
    pub enemies: Vec<EnemyDef>,
}
impl Balance {
    pub fn bundled() -> Result<Self, String> {
        Self::parse(include_str!("../../../assets/data/balance.ron"))
    }
    pub fn parse(text: &str) -> Result<Self, String> {
        let b: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        b.validate()?;
        Ok(b)
    }
    pub fn validate(&self) -> Result<(), String> {
        let valid = |x: f32| x.is_finite() && x > 0.0;
        if ![
            self.run_seconds,
            self.player_speed,
            self.player_hp,
            self.spawn_interval,
            self.boss_at,
        ]
        .into_iter()
        .all(valid)
            || self.boss_at >= self.run_seconds
            || !(1..=5000).contains(&self.max_enemies)
            || self.enemies.len() != 39
        {
            return Err("Invalid global balance values (expected 39 enemy definitions)".into());
        }
        let expected = [
            "husk",
            "stalker",
            "brute",
            "warden",
            "bat",
            "spitter",
            "charger",
            "wisp",
            "splitter",
            "necromancer",
            "sentinel",
            "reaper",
            "leech",
            "thorn",
            "shade",
            "bellkeeper",
            "siren",
            "regent",
            "briarling",
            "spore_archer",
            "glass_scarab",
            "dune_oracle",
            "rime_moth",
            "ice_hunter",
            "mire_pod",
            "blood_leech",
            "ossuary_guard",
            "grave_scribe",
            "reef_ray",
            "tide_stalker",
            "cinder_hound",
            "ash_bloom",
            "spark_wraith",
            "coil_acolyte",
            "glass_matriarch",
            "mire_heart",
            "ossuary_king",
            "tide_leviathan",
            "storm_archon",
        ];
        let mut ids = HashSet::new();
        for (i, e) in self.enemies.iter().enumerate() {
            if e.id != expected[i]
                || !ids.insert(&e.id)
                || ![e.hp, e.speed, e.damage, e.radius].into_iter().all(valid)
                || e.radius > 64.0
                || e.xp == 0
                || e.xp > 100_000
            {
                return Err(format!("Invalid enemy definition: {}", e.id));
            }
        }
        Ok(())
    }
}
