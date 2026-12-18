use crate::{arsenal::Hero, world::Biome};
use serde::{Deserialize, Serialize};
use std::{io, path::Path};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    Ru,
    En,
}
impl Language {
    pub fn other(self) -> Self {
        match self {
            Self::Ru => Self::En,
            Self::En => Self::Ru,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    Low,
    #[default]
    Balanced,
    High,
}
impl Quality {
    pub fn next(self) -> Self {
        match self {
            Self::Low => Self::Balanced,
            Self::Balanced => Self::High,
            Self::High => Self::Low,
        }
    }
    pub fn fx_limit(self) -> usize {
        match self {
            Self::Low => 12,
            Self::Balanced => 40,
            Self::High => 80,
        }
    }
}
fn yes() -> bool {
    true
}
fn fps() -> u16 {
    60
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub version: u32,
    pub best_seconds: u32,
    pub total_kills: u64,
    pub runs: u32,
    pub low_fx: bool,
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub quality: Quality,
    #[serde(default = "fps")]
    pub fps_limit: u16,
    #[serde(default = "yes")]
    pub show_damage: bool,
    #[serde(default = "yes")]
    pub screen_shake: bool,
    #[serde(default = "yes")]
    pub show_joystick: bool,
    #[serde(default)]
    pub large_controls: bool,
    #[serde(default)]
    pub biome: Biome,
    #[serde(default)]
    pub hero: Hero,
    #[serde(default = "yes")]
    pub lighting: bool,
    #[serde(default)]
    pub embers: u64,
    #[serde(default)]
    pub talents: [u8; 6],
    #[serde(default = "yes")]
    pub particles: bool,
    #[serde(default)]
    pub high_contrast: bool,
    #[serde(default)]
    pub reduced_flashes: bool,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            version: 4,
            best_seconds: 0,
            total_kills: 0,
            runs: 0,
            low_fx: false,
            language: Language::Ru,
            quality: Quality::Balanced,
            fps_limit: 60,
            show_damage: true,
            screen_shake: true,
            show_joystick: true,
            large_controls: false,
            biome: Biome::Forest,
            hero: Hero::default(),
            lighting: true,
            embers: 0,
            talents: [0; 6],
            particles: true,
            high_contrast: false,
            reduced_flashes: false,
        }
    }
}
impl Profile {
    pub fn decode(data: &str) -> Result<Self, String> {
        let mut p: Self = serde_json::from_str(data).map_err(|e| e.to_string())?;
        if !(1..=4).contains(&p.version) {
            return Err(format!("Unsupported profile version {}", p.version));
        }
        if p.version == 1 {
            p.quality = if p.low_fx {
                Quality::Low
            } else {
                Quality::Balanced
            };
            p.version = 4;
        }
        p.version = 4;
        if p.talents.iter().any(|n| *n > 5) {
            return Err("Invalid talent rank".into());
        }
        if ![30, 60].contains(&p.fps_limit) {
            return Err("Invalid FPS limit".into());
        }
        Ok(p)
    }
    pub fn reset_settings(&mut self) {
        let old = self.clone();
        *self = Self::default();
        self.best_seconds = old.best_seconds;
        self.total_kills = old.total_kills;
        self.runs = old.runs;
        self.language = old.language;
        self.biome = old.biome;
        self.hero = old.hero;
        self.embers = old.embers;
        self.talents = old.talents;
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        Self::decode(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)
    }
    pub fn store(&self, path: &Path) -> io::Result<()> {
        // A bare relative filename has an empty parent (""). Use the current
        // directory explicitly so directory creation and Unix fsync both work.
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(parent)?;
        let bytes = serde_json::to_vec_pretty(self)?;
        let temp = path.with_extension("tmp");
        let mut file = std::fs::File::create(&temp)?;
        use std::io::Write;
        file.write_all(&bytes)?;
        file.sync_all()?;
        std::fs::rename(&temp, path)?;
        #[cfg(unix)]
        std::fs::File::open(parent)?.sync_all()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_TEST_FILE: AtomicU64 = AtomicU64::new(0);

    fn relative_test_path() -> PathBuf {
        let id = NEXT_TEST_FILE.fetch_add(1, Ordering::Relaxed);
        PathBuf::from(format!(
            ".emberfield-profile-test-{}-{id}.json",
            std::process::id()
        ))
    }

    fn encoded_with(field: &str, value: serde_json::Value) -> String {
        let mut profile = serde_json::to_value(Profile::default()).unwrap();
        profile[field] = value;
        profile.to_string()
    }

    #[test]
    fn version_one_migrates_legacy_low_fx_and_applies_defaults() {
        let profile = Profile::decode(
            r#"{"version":1,"best_seconds":12,"total_kills":34,"runs":5,"low_fx":true}"#,
        )
        .unwrap();

        assert_eq!(profile.version, 4);
        assert_eq!(profile.quality, Quality::Low);
        assert_eq!(profile.fps_limit, 60);
        assert!(profile.show_damage);
        assert!(profile.lighting);
        assert_eq!(profile.best_seconds, 12);
        assert_eq!(profile.total_kills, 34);
        assert_eq!(profile.runs, 5);
    }

    #[test]
    fn supported_intermediate_versions_migrate_to_current_version() {
        for version in [2, 3] {
            let profile = Profile::decode(&encoded_with(
                "version",
                serde_json::Value::from(version),
            ))
            .unwrap();
            assert_eq!(profile.version, 4);
        }
    }

    #[test]
    fn decoder_rejects_unsupported_versions_and_invalid_settings() {
        for version in [0, 5] {
            assert!(Profile::decode(&encoded_with(
                "version",
                serde_json::Value::from(version),
            ))
            .is_err());
        }

        let mut talents = serde_json::to_value(Profile::default()).unwrap();
        talents["talents"][3] = serde_json::Value::from(6);
        assert!(Profile::decode(&talents.to_string()).is_err());

        assert!(Profile::decode(&encoded_with(
            "fps_limit",
            serde_json::Value::from(45),
        ))
        .is_err());
    }

    #[test]
    fn reset_settings_preserves_progress_and_resets_preferences() {
        let mut profile = Profile {
            best_seconds: 321,
            total_kills: 654,
            runs: 7,
            language: Language::En,
            embers: 900,
            talents: [1, 2, 3, 4, 5, 0],
            quality: Quality::High,
            fps_limit: 30,
            show_damage: false,
            screen_shake: false,
            ..Profile::default()
        };

        profile.reset_settings();

        assert_eq!(profile.best_seconds, 321);
        assert_eq!(profile.total_kills, 654);
        assert_eq!(profile.runs, 7);
        assert_eq!(profile.language, Language::En);
        assert_eq!(profile.embers, 900);
        assert_eq!(profile.talents, [1, 2, 3, 4, 5, 0]);
        assert_eq!(profile.quality, Quality::Balanced);
        assert_eq!(profile.fps_limit, 60);
        assert!(profile.show_damage);
        assert!(profile.screen_shake);
    }

    #[test]
    fn store_and_load_support_a_bare_relative_filename() {
        let path = relative_test_path();
        let profile = Profile {
            best_seconds: 123,
            total_kills: 456,
            ..Profile::default()
        };

        let result = profile.store(&path);
        assert!(result.is_ok(), "store failed for relative path: {result:?}");
        let loaded = Profile::load(&path).unwrap();
        assert_eq!(loaded, profile);

        std::fs::remove_file(&path).unwrap();
    }
}
