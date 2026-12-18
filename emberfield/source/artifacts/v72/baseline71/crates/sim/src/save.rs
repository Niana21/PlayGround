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
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let bytes = serde_json::to_vec_pretty(self)?;
        let temp = path.with_extension("tmp");
        let mut file = std::fs::File::create(&temp)?;
        use std::io::Write;
        file.write_all(&bytes)?;
        file.sync_all()?;
        std::fs::rename(&temp, path)?;
        #[cfg(unix)]
        if let Some(parent) = path.parent() {
            std::fs::File::open(parent)?.sync_all()?;
        }
        Ok(())
    }
}
