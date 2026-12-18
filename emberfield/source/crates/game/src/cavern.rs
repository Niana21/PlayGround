//! New side-view client; classic profile never read or written here.
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    input::touch::TouchInput,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::{PrimaryWindow, WindowFocused},
    winit::WinitSettings,
};
use emberfield_sim::cave_feedback::CueKind;
use emberfield_sim::cave_world::geology::noise;
use emberfield_sim::{
    V2,
    cave::{self, Cave, Controls, Matter, Outcome, hash},
    cave_world::{Biome, COLS, Province, ROWS},
};
#[cfg(all(debug_assertions, not(target_os = "android")))]
#[path = "cavern_access_lab65.rs"]
mod access_lab65;
#[path = "cavern_art52.rs"]
mod art52;
#[cfg(all(debug_assertions, not(target_os = "android")))]
#[path = "cavern_combat_lab60.rs"]
mod combat_lab60;
#[cfg(all(debug_assertions, not(target_os = "android")))]
#[path = "cavern_cover_lab66.rs"]
mod cover_lab66;
#[cfg(all(debug_assertions, not(target_os = "android")))]
#[path = "cavern_flask_lab59.rs"]
mod flask_lab59;
#[path = "cavern_hud63.rs"]
mod hud63;
#[path = "cavern_icons.rs"]
mod icons;
#[path = "cavern_landscape75.rs"]
mod landscape75;
#[path = "cavern_lighting67.rs"]
mod lighting67;
#[path = "cavern_look57.rs"]
mod look57;
#[cfg(test)]
#[path = "cavern_material70_tests.rs"]
mod material70_tests;
#[path = "cavern_menu79.rs"]
mod menu79;
#[path = "cavern_metrics.rs"]
mod metrics;
#[path = "cavern_motion63.rs"]
mod motion63;
#[cfg(test)]
#[path = "cavern_occlusion67.rs"]
mod occlusion67;
#[path = "cavern_occlusion68.rs"]
mod occlusion68;
#[path = "cavern_organic53.rs"]
mod organic53;
#[path = "cavern_pixel.rs"]
mod pixel;
#[path = "cavern_province55.rs"]
mod province55;
#[path = "cavern_regions56.rs"]
mod regions56;
#[cfg(all(debug_assertions, not(target_os = "android")))]
#[path = "cavern_seam_lab64.rs"]
mod seam_lab64;
#[cfg(test)]
#[path = "shadow68_reference/mod.rs"]
mod shadow68_reference;
#[cfg(test)]
#[path = "cavern_shadow68_tests.rs"]
mod shadow68_tests;
#[cfg(test)]
#[path = "shadow69_reference/mod.rs"]
mod shadow69_reference;
#[cfg(test)]
#[path = "cavern_shadow69_tests.rs"]
mod shadow69_tests;
#[cfg(test)]
#[allow(dead_code)]
#[path = "shadow70_reference_view69.rs"]
mod shadow70_reference_view69;
#[path = "cavern_style76.rs"]
mod style76;
#[path = "cavern_surface54.rs"]
mod surface54;
#[path = "cavern_view66.rs"]
mod view66;
#[path = "cavern_view67.rs"]
mod view67;
#[cfg(test)]
#[path = "cavern_visibility67_tests.rs"]
mod visibility67_tests;
use metrics::Metrics;
#[path = "cavern_sticks.rs"]
mod sticks;
use sticks::{Layout as StickLayout, TwinSticks};
#[path = "cavern_biomes.rs"]
mod biomes;
#[path = "cavern_clock.rs"]
mod clock;
#[path = "cavern_expedition73.rs"]
mod expedition73;
#[path = "cavern_field_ui74.rs"]
mod field_ui74;
#[path = "cavern_forecast73.rs"]
mod forecast73;
#[path = "cavern_forecast74.rs"]
mod forecast74;
#[path = "cavern_graphics73.rs"]
mod graphics73;
#[path = "cavern_graphics74.rs"]
mod graphics74;
#[path = "cavern_interact.rs"]
mod interact;
#[cfg(test)]
#[path = "cavern_raster61_tests.rs"]
mod raster61_tests;
#[cfg(test)]
#[path = "cavern_reference60.rs"]
mod reference60;
#[path = "cavern_touch_ui.rs"]
mod touch_ui;
#[path = "cavern_vitals.rs"]
mod vitals;
#[path = "cavern_wand_ui.rs"]
mod wand_ui;
#[path = "cavern_work.rs"]
mod work;
const WIDTH: usize = 384;
const HEIGHT: usize = 216;
const HALF_W: f32 = WIDTH as f32 * 0.5;
const HALF_H: f32 = HEIGHT as f32 * 0.5;
#[derive(Resource)]
struct Run {
    cave: Cave,
    acc: f64,
    cam: V2,
    menu: bool,
    paused: bool,
    dirty: bool,
    focused: bool,
    wand: usize,
    flask_mode: cave::flask::Action,
    seed: u32,
    layout: Vec2,
    pending_jump: bool,
    block_pointer: bool,
    editor: bool,
    trading: bool,
    chart: bool,
    previous_pos: V2,
}
impl Run {
    fn descend(&mut self) -> bool {
        if !self.cave.descend() {
            return false;
        }
        self.seed = self.cave.world.seed;
        self.previous_pos = self.cave.pos;
        self.cam = camera_at(self.cave.pos);
        self.wand = self.cave.wand;
        self.acc = 0.;
        self.pending_jump = false;
        self.block_pointer = true;
        self.dirty = true;
        self.paused = false;
        self.editor = false;
        self.trading = false;
        self.chart = false;
        eprintln!(
            "DEPTH_ENTERED floor={} seed={} hp={} gold={} mana={}",
            self.cave.depth, self.cave.world.seed, self.cave.hp, self.cave.gold, self.cave.mana
        );
        true
    }

    fn restart(&mut self) {
        self.seed = self.seed.wrapping_add(0x9e3779b9);
        self.begin_seed(self.seed);
    }
    fn retry(&mut self) {
        self.begin_seed(self.cave.run_seed);
    }
    fn begin_seed(&mut self, seed: u32) {
        self.seed = seed;
        self.cave = Cave::new(self.seed);
        eprintln!(
            "WORLD_STARTED seed={} generator={}",
            self.seed,
            emberfield_sim::cave_world::GENERATOR_VERSION
        );
        self.previous_pos = self.cave.pos;
        self.wand = 0;
        self.flask_mode = cave::flask::Action::None;
        self.cam = camera_at(self.cave.pos);
        self.menu = false;
        self.paused = false;
        self.editor = false;
        self.trading = false;
        self.chart = false;
        self.acc = 0.;
        self.pending_jump = false;
        self.block_pointer = true;
        self.dirty = true;
    }
}
#[derive(Resource)]
struct Canvas(Handle<Image>);
#[derive(Resource)]
struct Typeface(Handle<Font>);
#[derive(Component)]
struct ScreenImage;
#[derive(Component)]
struct MenuRoot;
#[derive(Component)]
struct ModalPanel;
#[derive(Component)]
struct Hud;
#[derive(Component)]
struct FlaskHud;
#[derive(Component)]
struct MetricText;
#[derive(Component, Clone, Copy, Debug, PartialEq)]
enum Action {
    Probe,
    Mark,
    Quiet,
    Trace,
    Metered,
    ReserveWater,
    ChooseRune(usize, emberfield_sim::cave_wand::Rune),
    UndoRunes,

    Book(expedition73::Page),
    CloseBook,
    Chapter(i32),
    NextNote,
    Seed(u32),
    NewSelected,
    CommitNew,
    ConfirmTake(usize),
    Reclaim,
    Outlet,
    Douse,
    Home,
    Start,
    Pause,
    Resume,
    Restart,
    Retry,
    Descend,
    Chart,
    Wand(usize),
    Flask(cave::flask::Action),
    Workshop,
    SwapRunes(usize, usize),
    Edit(usize),
    Metrics,
    Take(usize),
    TakeNearby(usize),
    Trade,
}
const INK: Color = Color::srgb(0.055, 0.085, 0.11);
pub fn run() {
    let seed = hash(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u32 ^ (d.as_nanos() >> 32) as u32)
            .unwrap_or(1),
    );
    #[cfg(all(debug_assertions, not(target_os = "android")))]
    let seed = std::env::var("EMBERFIELD_WORLD_SEED")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(seed);
    let game = Cave::new(seed);
    #[cfg(all(debug_assertions, not(target_os = "android")))]
    let game = {
        let mut g = game;
        let inspect = std::env::var("EMBERFIELD_WORLD_INSPECT")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .and_then(|i| g.world.rooms.get(i).map(|r| (i, r.center)));
        if let Some((i, p)) = inspect {
            g.pos = p;
            g.world.discover(g.pos);
            eprintln!("WORLD_INSPECT_PREPARED room={i}");
        }
        if let Ok(site) = std::env::var("EMBERFIELD_REACH_INSPECT") {
            let mut parts = site.split(':');
            let index = parts
                .next()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);
            let mode = parts.next().unwrap_or("center");
            if let Some(s) = g.world.reaches.get(index) {
                g.pos = if mode == "niche" {
                    emberfield_sim::cave_world::reaches::material_site(
                        &g.world,
                        s,
                        &emberfield_sim::cave_world::nature::actor_reserve(&g.world),
                    )
                    .unwrap_or(s.center())
                } else if mode == "entry" {
                    s.path[3]
                } else {
                    s.center()
                };
                g.vel = V2::ZERO;
                g.world.discover(g.pos);
                eprintln!(
                    "REACH_INSPECT_PREPARED index={index} mode={mode}; realterrain/materials;NOTnaturalprogression"
                );
            }
        }
        if let Ok(site) = std::env::var("EMBERFIELD_LOOT_INSPECT") {
            let index = if site == "shop" {
                g.offers.iter().position(|o| o.price > 0)
            } else {
                site.parse::<usize>().ok()
            };
            if let Some(index) = index
                && let Some(offer) = g.offers.get(index)
            {
                g.pos = offer.pos;
                g.gold = std::env::var("EMBERFIELD_LOOT_GOLD")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(100);
                g.world.discover(g.pos);
                eprintln!("LOOT_INSPECT_PREPARED index={index} gold={}", g.gold);
            }
        }

        if let Ok(part) = std::env::var("EMBERFIELD_ANCIENT_INSPECT")
            && let Some(a) = g.flora.plants.iter().find(|p| p.ancient)
        {
            g.pos = a.point(if part == "crown" { 0.80 } else { 0.15 }) + V2::new(-20., -8.);
            g.vel = V2::ZERO;
            g.invuln = 600.;
            eprintln!("ANCIENT_INSPECT_PREPARED realgiant/camera;NOTnaturalprogression");
        }
        if std::env::var("EMBERFIELD_SEDIMENT_LAB").is_ok() {
            g.field = cave::Field::empty();
            g.flora = cave::flora::Flora::default();
            g.foes.clear();
            g.offers.clear();
            g.world.caches.clear();
            g.world.benches.clear();
            g.field.rect(4, 155, 410, 8, Matter::Bedrock);
            // Finite left water tank, and unsupported genuine Sand above it.
            g.field.rect(34, 129, 3, 26, Matter::Rock);
            g.field.rect(114, 129, 3, 26, Matter::Rock);
            g.field.rect(37, 135, 77, 20, Matter::Water);
            g.field.rect(48, 48, 54, 14, Matter::Sand);
            // Loaded weak soil membrane, anchored only at its ends.
            g.field.rect(138, 62, 2, 60, Matter::Rock);
            g.field.rect(190, 62, 2, 60, Matter::Rock);
            g.field.rect(140, 62, 50, 23, Matter::Sand);
            g.field.rect(140, 85, 50, 2, Matter::Soil);
            // An honestly supported thick rock beam: this sand should stay.
            g.field.rect(245, 63, 3, 92, Matter::Rock);
            g.field.rect(315, 63, 3, 92, Matter::Rock);
            g.field.rect(248, 92, 67, 6, Matter::Rock);
            g.field.rect(248, 63, 67, 29, Matter::Sand);
            g.pos = V2::new(215., 146.9);
            g.vel = V2::ZERO;
            g.invuln = 600.;
            eprintln!(
                "SEDIMENT_LAB_PREPARED finite-sand-water/weak-soil/genuine-rock-support;NOTnaturalprogression"
            );
        }
        if std::env::var("EMBERFIELD_WALK_LAB").is_ok() {
            g.field = cave::Field::empty();
            g.flora = cave::flora::Flora::default();
            g.field.rect(5, 140, cave::W as i32 - 10, 15, Matter::Soil);
            for (i, h) in [0, 1, 3, 4, 1, 4, 0, 3, 0].into_iter().enumerate() {
                if h > 0 {
                    g.field
                        .rect(90 + i as i32 * 24, 140 - h, 24, h, Matter::Soil);
                }
            }
            g.field.rect(350, 133, 15, 7, Matter::Rock);
            g.pos = V2::new(65., 131.);
            g.foes.clear();
            g.flora = cave::flora::Flora::default();
            g.offers.clear();
            g.world.caches.clear();
            eprintln!("WALK_LAB_PREPARED nine0to4cellcurbs/7cellbarrier;NOTnaturalprogression");
        }
        if std::env::var("EMBERFIELD_BODY_LAB").is_ok() {
            use cave::bodies::{BodyKind, Branch};
            use emberfield_sim::cave_world::nature::ruins::{Remnant, skeleton};
            g.field = cave::Field::empty();
            g.flora = cave::flora::Flora::default();
            g.field.rect(5, 140, cave::W as i32 - 10, 22, Matter::Soil);
            g.field.rect(250, 113, 71, 47, Matter::Water);
            g.field.rect(249, 113, 1, 48, Matter::Rock);
            g.field.rect(321, 113, 1, 48, Matter::Rock);
            g.field.rect(249, 160, 73, 2, Matter::Rock);
            g.pos = V2::new(130., 131.);
            g.foes.clear();
            g.flora = cave::flora::Flora::default();
            g.offers.clear();
            g.world.caches.clear();
            let root = V2::new(207., 140.);
            g.flora.remnants.push(Remnant {
                root,
                variant: 12344,
                mine: false,
                bones: skeleton(root, 12344),
            });
            g.flora.branches.push(Branch::new(
                V2::new(261., 96.),
                V2::new(282., 94.),
                V2::ZERO,
                44,
                BodyKind::Wood,
            ));
            g.flora.branches.push(Branch::new(
                V2::new(298., 94.),
                V2::new(305., 95.),
                V2::ZERO,
                45,
                BodyKind::Bone,
            ));
            eprintln!("BODY_LAB_PREPARED finitewatertank/wood/bone/skeleton;NOTnaturalprogression");
        }
        if std::env::var("EMBERFIELD_FLORA_LAB").is_ok() {
            use cave::flora::{Flora, Plant, Species};
            g.field = cave::Field::empty();
            g.flora = cave::flora::Flora::default();
            g.field.rect(4, 140, cave::W as i32 - 8, 8, Matter::Soil);
            g.field.rect(4, 148, cave::W as i32 - 8, 4, Matter::Bedrock);
            g.pos = V2::new(150., 131.);
            g.world.caches.clear();
            g.offers.clear();
            g.foes.clear();
            g.flora = Flora::default();
            for (j, species) in [
                Species::Grass,
                Species::Fern,
                Species::Bush,
                Species::Reed,
                Species::Fungus,
                Species::Tree,
            ]
            .into_iter()
            .enumerate()
            {
                let mut a =
                    Plant::new(V2::new(175. + j as f32 * 20., 140.), species, 40 + j as u32);
                a.growth = 0.8;
                g.flora.plants.push(a);
            }
            eprintln!("FLORA_LAB_PREPARED soil/sixspecies;NOTnaturalprogression");
        }
        if std::env::var("EMBERFIELD_DEPTH_LAB").is_ok() {
            g.pos = g.world.exit;
            g.relics = [true; 3];
            g.outcome = Outcome::Escaped;
            g.hp = 43.;
            g.gold = 123;
            g.wands[0].mana = 37.;
            eprintln!("DEPTH_LAB_PREPARED gate/resources;NOTnaturalprogression");
        }
        if let Ok(kind) =
            std::env::var("EMBERFIELD_ENEMY_LAB").map(|s| s.parse::<u8>().unwrap_or(2))
        {
            g.field = cave::Field::empty();
            g.flora = cave::flora::Flora::default();
            g.field.rect(4, 159, cave::W as i32 - 8, 4, Matter::Bedrock);
            g.pos = V2::new(100., 150.);
            g.vel = V2::ZERO;
            g.offers.clear();
            g.world.caches.clear();
            g.world.benches.clear();
            let mut foe = g.foes[0];
            foe.pos = V2::new(195., 144.);
            foe.origin = foe.pos;
            foe.kind = kind.clamp(2, 4);
            foe.hp = cave::creatures::health(foe.kind);
            foe.cooldown = 0.2;
            foe.warning = 0.;
            foe.rethink = 0.;
            foe.waypoint = foe.pos;
            g.foes = vec![foe];
            eprintln!(
                "ENEMY_LAB_PREPARED kind={} emptystrip;NOTnaturalprogression",
                foe.kind
            );
        }
        if std::env::var("EMBERFIELD_TEMPO_LAB").is_ok() {
            g.field = cave::Field::empty();
            g.flora = cave::flora::Flora::default();
            g.field.rect(4, 159, cave::W as i32 - 8, 4, Matter::Bedrock);
            g.pos = V2::new(100., 150.);
            g.vel = V2::ZERO;
            g.foes.clear();
            g.offers.clear();
            g.world.caches.clear();
            g.world.benches.clear();
            eprintln!("TEMPO_LAB_PREPARED cleared strip, no enemies; NOT natural progression");
        }
        if let Ok(mode) = std::env::var("EMBERFIELD_WAND_LAB") {
            use emberfield_sim::cave_wand::Rune;
            g.field = cave::Field::empty();
            g.flora = cave::flora::Flora::default();
            g.field.rect(4, 159, cave::W as i32 - 8, 4, Matter::Bedrock);
            g.pos = V2::new(100., 150.);
            g.vel = V2::ZERO;
            g.foes.clear();
            g.offers.clear();
            g.world.caches.clear();
            g.world.benches = vec![g.pos];
            g.wands[0].deck = if mode == "wrap" {
                [Rune::Spark, Rune::Twin, Rune::Ember]
            } else {
                [Rune::Twin, Rune::Spark, Rune::Ember]
            };
            match mode.as_str() {
                "skip" => {
                    g.wands[0].deck = [Rune::Power, Rune::Spark, Rune::Ember];
                    g.wands[0].mana = 3.;
                    g.wands[0].regen = 0.;
                }
                "partial" => {
                    g.wands[0].deck = [Rune::Twin, Rune::Spark, Rune::Ember];
                    g.wands[0].mana = 7.;
                    g.wands[0].regen = 0.;
                }
                "paid-empty" => {
                    g.wands[0].deck = [Rune::Power, Rune::Spark, Rune::Ember];
                    g.wands[0].mana = 7.;
                    g.wands[0].regen = 0.;
                }
                "no-wrap" => {
                    g.wands[0].deck = [Rune::Spark, Rune::Ember, Rune::Power];
                    g.wands[0].cursor = 2;
                    g.wands[0].mana = 3.;
                    g.wands[0].regen = 0.;
                }
                _ => {}
            }
            g.wands[1].deck = [Rune::Haste, Rune::Power, Rune::Spark];
            if mode == "wrap" {
                g.wands[0].cast();
                g.wands[0].tick(1.);
            }
            eprintln!(
                "WAND_LAB_PREPARED mode={mode}; cleared strip, prepared deck, NOT natural progression"
            );
        }
        if std::env::var("EMBERFIELD_COMBAT_INSPECT").is_ok() {
            g.pos = V2::new(448., 150.);
            g.vel = V2::ZERO;
            g.field.rect(220, 20, 460, 260, Matter::Air);
            g.field.rect(220, 159, 460, 8, Matter::Bedrock);
            let mut foe = g.foes[0];
            foe.pos = g.pos + V2::new(66., 0.);
            foe.origin = foe.pos;
            foe.kind = 1;
            foe.cooldown = 0.6;
            foe.warning = 0.;
            foe.hp = 18.;
            g.foes = vec![foe];
            eprintln!(
                "COMBAT_INSPECT_PREPARED artificial cleared duel arena, not natural progression"
            );
        }
        if std::env::var("EMBERFIELD_BLAST_LAB").is_ok() {
            g.pos = V2::new(448., 150.);
            g.vel = V2::ZERO;
            g.foes.clear();
            g.offers.clear();
            g.world.caches.clear();
            g.world.benches.clear();
            g.field.rect(260, 40, 390, 230, Matter::Air);
            g.field.rect(280, 159, 345, 4, Matter::Bedrock);
            // Left: unbreakable shield. Right: finite-hardness rock slab.
            g.field.rect(348, 105, 3, 54, Matter::Bedrock);
            g.field.rect(356, 145, 28, 14, Matter::Oil);
            g.field.rect(496, 105, 3, 54, Matter::Rock);
            g.field.rect(504, 145, 28, 14, Matter::Oil);
            g.field.rect(324, 145, 16, 14, Matter::Water);
            g.field.rect(562, 110, 35, 2, Matter::Wood);
            g.field.rect(565, 96, 28, 14, Matter::Sand);
            for (x, life) in [(340., 0.7), (488., 1.4)] {
                g.shots.push(cave::Shot {
                    pos: V2::new(x, 156.),
                    vel: V2::ZERO,
                    life,
                    kind: 2,
                    hostile: false,
                    damage: 32.,
                    bounced: 0,
                    flight: Default::default(),
                    hit_mask: 0,
                });
            }
            eprintln!(
                "BLAST_LAB_PREPARED paired artificial timed bombs, Bedrock vs Rock; not natural progression"
            );
        }
        if std::env::var("EMBERFIELD_MATERIAL_LAB").is_ok() {
            g.pos = V2::new(448., 150.);
            g.vel = V2::ZERO;
            g.foes.clear();
            g.offers.clear();
            g.world.caches.clear();
            g.world.benches.clear();
            g.field.rect(260, 40, 390, 230, Matter::Air);
            g.field.rect(426, 159, 30, 4, Matter::Bedrock);
            g.field.rect(280, 120, 96, 50, Matter::Bedrock);
            g.field.rect(282, 121, 92, 47, Matter::Air);
            g.field.rect(282, 148, 92, 18, Matter::Oil);
            g.field.rect(282, 134, 92, 14, Matter::Water);
            g.field.rect(468, 135, 80, 2, Matter::Wood);
            g.field.ignite(500, 135);
            g.field.rect(468, 169, 80, 3, Matter::Bedrock);
            g.field.rect(470, 153, 76, 14, Matter::Oil);
            g.field.ignite(500, 153);
            g.field.rect(580, 88, 38, 22, Matter::Sand);
            g.field.rect(575, 110, 48, 2, Matter::Wood);
            g.field.ignite(600, 110);
            g.field.rect(558, 138, 70, 2, Matter::Rock);
            for x in 558..628 {
                g.field.add_heat(x, 138, 720);
                g.field.add_heat(x, 139, 720);
            }
            g.field.rect(570, 145, 32, 12, Matter::Steam);
            eprintln!(
                "MATERIAL_LAB_PREPARED inverted density tank, burning fuel, supported powder, steam; artificial fixture"
            );
        }
        if let Ok(kind) = std::env::var("EMBERFIELD_FLASK_LAB59") {
            flask_lab59::prepare(&mut g, kind == "oil");
            eprintln!("FLASK_LAB59_PREPARED finite shared vessel fixture;NOTnaturalprogression");
        }
        if let Ok(mode) = std::env::var("EMBERFIELD_COMBAT_LAB60") {
            combat_lab60::prepare(&mut g, &mode);
            eprintln!(
                "COMBAT_LAB60_PREPARED mode={mode};finitefixture;normalenemystats;NOTnaturalplay"
            );
        }
        if std::env::var_os("EMBERFIELD_SEAM_LAB64").is_some() {
            seam_lab64::prepare(&mut g);
        }
        if std::env::var_os("EMBERFIELD_ACCESS_LAB65").is_some() {
            access_lab65::prepare(&mut g);
        }
        if std::env::var_os("EMBERFIELD_COVER_LAB66").is_some() {
            cover_lab66::prepare(&mut g);
        }
        g
    };
    let cam = camera_at(game.pos);
    eprintln!(
        "WORLD_STARTED seed={} generator={}",
        seed,
        emberfield_sim::cave_world::GENERATOR_VERSION
    );
    let mut app = App::new();
    app.insert_resource(ClearColor(INK))
        .insert_resource(Run {
            previous_pos: game.pos,
            cave: game,
            acc: 0.,
            cam,
            menu: true,
            paused: false,
            dirty: true,
            focused: true,
            wand: 0,
            flask_mode: cave::flask::Action::None,
            seed,
            layout: Vec2::ZERO,
            pending_jump: false,
            block_pointer: false,
            editor: false,
            trading: false,
            chart: false,
        })
        .insert_resource({
            let c = DrawCache::default();
            debug_assert!(c.owned_bytes() < 2_000_000);
            c
        })
        .init_resource::<expedition73::Book>()
        .init_resource::<Metrics>()
        .init_resource::<TwinSticks>()
        .insert_resource(touch_ui::Enabled(touch_ui::initially_enabled()))
        .insert_resource(WinitSettings::game())
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: format!("EMBERFIELD / Ashen Depths / {}", env!("CARGO_PKG_VERSION")),
                        resolution: (1536, 864).into(),
                        present_mode: bevy::window::PresentMode::AutoVsync,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_systems(First, metrics::begin)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                buttons,
                controls,
                render,
                hud63::update,
                interface,
                touch_ui::update,
                interact::update,
                vitals::update,
            )
                .chain(),
        );
    #[cfg(all(debug_assertions, not(target_os = "android")))]
    {
        app.add_systems(
            PostUpdate,
            (ui_audit, hud63::audit).after(bevy::ui::UiSystems::PostLayout),
        );
        app.add_systems(PostUpdate, combat_audit);
        app.add_systems(PostUpdate, enemy_audit);
        app.add_systems(PostUpdate, (flora_audit, surface_audit54));
        app.add_systems(PostUpdate, physics_audit48);
        app.add_systems(PostUpdate, sediment_audit50);
        app.add_systems(PostUpdate, wand_audit);
        app.add_systems(PostUpdate, seam_lab64::audit);
        app.add_systems(PostUpdate, access_lab65::audit);
        app.add_systems(PostUpdate, cover_lab66::audit);
        app.add_systems(Last, frame_delay_audit);
        app.add_systems(PostUpdate, (flask_audit59, combat_audit60));
        app.add_systems(PostUpdate, material_audit);
        app.add_systems(PostUpdate, blast_audit);
        app.add_systems(
            PreUpdate,
            (touch_replay, flask_touch_replay59).before(bevy::input::InputSystems),
        );
    }
    app.run();
}
fn safe_layout(window: &Window) -> [f32; 4] {
    crate::display::safe_insets().map(|v| v / window.scale_factor())
}
fn camera_at(p: V2) -> V2 {
    V2::new(
        p.x.clamp(HALF_W, cave::W as f32 - HALF_W),
        (p.y - 10.).clamp(HALF_H, cave::H as f32 - HALF_H),
    )
}
fn biome_index(b: Biome) -> usize {
    match b {
        Biome::Mine => 0,
        Biome::Cistern => 1,
        Biome::Cinders => 2,
    }
}
fn backdrop(game: &Cave, x: i32, y: i32) -> [u8; 3] {
    surface54::sky(game, x, y)
        .unwrap_or_else(|| pixel::background(game.world.seed, x, y, Biome::at(y as f32)))
}
fn chart_panel(
    commands: &mut Commands,
    font: &Handle<Font>,
    state: &Run,
    short: bool,
    insets: [f32; 4],
) {
    let [l, t, r, b] = insets;
    let g = &state.cave;
    let here = g.world.room_at(g.pos);
    commands.spawn((MenuRoot,GlobalZIndex(20),Node{position_type:PositionType::Absolute,width:percent(100),height:percent(100),align_items:AlignItems::Center,justify_content:JustifyContent::FlexEnd,padding:UiRect{left:px(l+12.),top:px(t+12.),right:px(r+12.),bottom:px(b+12.)},..default()},BackgroundColor(Color::srgba(0.025,0.045,0.065,0.77)))).with_children(|root| {
      root.spawn((ModalPanel,Node{width:percent(78),max_width:px(700),padding:UiRect::all(px(10)),row_gap:px(if short {3.}else{7.}),flex_direction:FlexDirection::Column,..default()},BackgroundColor(INK))).with_children(|panel| {
        panel.spawn(text(&format!("АТЛАС · 96 ЗАЛОВ · SEED {}",g.world.seed),font,if short {15.}else{22.}));
        let chart=g.world.chart();
        for row in 0..ROWS {panel.spawn(Node{column_gap:px(3),..default()}).with_children(|line| {for col in 0..COLS {let i=row*COLS+col;let known=chart[i];let label=if i==here {"ТЫ"}else if known.is_some_and(|(_,r)|r){"СТОЛ"}else if known.is_some()&&g.world.landmarks.iter().any(|s|s.room==i){"*"}else if known.is_some()&&g.world.reaches.iter().any(|s|s.a==i||s.b==i){"+"}else if known.is_some(){g.world.rooms[i].province.code()}else{"?"};let c=match known {Some((Biome::Mine,_))=>Color::srgb(0.23,0.25,0.20),Some((Biome::Cistern,_))=>Color::srgb(0.12,0.29,0.32),Some((Biome::Cinders,_))=>Color::srgb(0.32,0.20,0.20),None=>Color::srgb(0.07,0.10,0.13)};
        let linked=|j:usize|known.is_some()&&chart.get(j).is_some_and(|r|r.is_some())&&g.world.edges.iter().any(|e|(e.a==i&&e.b==j)||(e.a==j&&e.b==i));
        let label=format!("{}{}{}",label,if col+1<COLS&&linked(i+1){" >"}else{""},if row+1<ROWS&&linked(i+COLS){" v"}else{""});
        line.spawn((Node{width:percent(100./COLS as f32-0.8),height:px(if short {15.}else{22.}),align_items:AlignItems::Center,justify_content:JustifyContent::Center,..default()},BackgroundColor(c))).with_children(|cell|{cell.spawn(text(&label,font,if short {10.}else{13.}));});}});}
        panel.spawn(text("КР крепи / ОС осыпь / ВД карст / ГР грибы / БЗ базальт / НФ нефть.\n* — место / + — зал с обходом. Только посещённое, не точный рельеф.\n> / v — открытые связи вправо / вниз. Мир на паузе.",font,if short {10.}else{13.}));
        button(panel,font,"ЗАКРЫТЬ / M",Action::Resume);
      });
    });
}
fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut fonts: ResMut<Assets<Font>>,
) {
    commands.spawn((Camera2d, Msaa::Off, bevy::ui_render::UiAntiAlias::Off));
    let mut image = Image::new_fill(
        Extent3d {
            width: WIDTH as u32,
            height: HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[10, 18, 25, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    let handle = images.add(image);
    commands.spawn((
        Sprite {
            image: handle.clone(),
            custom_size: Some(Vec2::new(1280., 720.)),
            ..default()
        },
        ScreenImage,
    ));
    commands.insert_resource(Canvas(handle));
    let font = fonts.add(
        Font::try_from_bytes(include_bytes!("../../../assets/fonts/EmberfieldPixel.ttf").to_vec())
            .expect("embedded pixel font"),
    );
    commands.spawn((
        MetricText,
        Text::new(""),
        TextFont {
            font: font.clone(),
            font_size: 11.,
            ..default()
        },
        TextColor(Color::srgb(0.77, 0.8, 0.7)),
        bevy::ui::FocusPolicy::Pass,
        Node {
            position_type: PositionType::Absolute,
            left: px(14),
            top: px(132),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.04, 0.06, 0.85)),
    ));
    touch_ui::setup(&mut commands, &font);
    interact::setup(&mut commands);
    vitals::setup(&mut commands);
    commands.insert_resource(Typeface(font));
    commands.insert_resource(icons::setup(&mut images));
}
#[allow(clippy::too_many_arguments)]
fn buttons(
    mut book: ResMut<expedition73::Book>,
    mut metrics: ResMut<Metrics>,
    mut state: ResMut<Run>,
    query: Query<(
        Entity,
        &Interaction,
        &Action,
        &ComputedNode,
        &UiGlobalTransform,
    )>,
    parents: Query<&ChildOf>,
    modals: Query<(), With<ModalPanel>>,
    mut events: MessageReader<TouchInput>,
    window: Single<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
) {
    // Bevy0.17 UI focus uses first_pressed_position: a held left stick would
    // otherwise swallow the third finger. Hit-test START by its own pointer.
    let modal = state.menu || state.paused || state.cave.outcome != Outcome::Playing;
    let eligible = |mut entity: Entity| {
        if !modal {
            return true;
        }
        for _ in 0..24 {
            if modals.contains(entity) {
                return true;
            }
            let Ok(parent) = parents.get(entity) else {
                return false;
            };
            entity = parent.parent();
        }
        false
    };
    let mut chosen = None;
    for event in events.read() {
        if event.phase != bevy::input::touch::TouchPhase::Started {
            continue;
        }
        let point = event.position * window.scale_factor();
        let hit = query
            .iter()
            .filter(|(entity, _, _, node, tr)| {
                eligible(*entity) && !node.is_empty() && node.contains_point(**tr, point)
            })
            .max_by_key(|(_, _, _, node, _)| node.stack_index());
        if let Some((_, _, action, _, _)) = hit {
            chosen = Some(*action);
            break;
        }
    }
    if chosen.is_none() && mouse.just_pressed(MouseButton::Left) {
        chosen = query
            .iter()
            .filter(|(entity, interaction, _, _, _)| {
                eligible(*entity) && **interaction == Interaction::Pressed
            })
            .max_by_key(|(_, _, _, node, _)| node.stack_index())
            .map(|(_, _, action, _, _)| *action);
    }
    if let Some(action) = chosen {
        match action {
            Action::Probe | Action::Mark => {
                let was_menu = state.menu;
                if book.page != expedition73::Page::None {
                    book.close(&mut state);
                }
                if !was_menu && state.cave.outcome == Outcome::Playing {
                    state.paused = false;
                    if matches!(action, Action::Probe) {
                        state.cave.request_probe();
                    } else {
                        state.cave.request_mark();
                    }
                    state.block_pointer = true;
                }
            }
            Action::Metered => {
                state.cave.flask.metered = !state.cave.flask.metered;
                state.dirty = true;
            }
            Action::ReserveWater => {
                state.cave.flask.keep_water = !state.cave.flask.keep_water;
                state.dirty = true;
            }
            Action::Quiet => {
                book.quiet = !book.quiet;
                state.dirty = true;
            }
            Action::Trace => {
                book.show_trace = !book.show_trace;
                state.dirty = true;
            }
            Action::ChooseRune(slot, rune) => {
                let wand = state.wand;
                if state.cave.set_rune(wand, slot, rune) {
                    book.close(&mut state);
                    state.editor = true;
                    state.paused = true;
                    state.dirty = true;
                }
            }
            Action::UndoRunes => {
                if state.cave.undo_runes() {
                    state.dirty = true;
                }
            }
            Action::Book(page) => book.open(page, &mut state),
            Action::CloseBook => book.close(&mut state),
            Action::Chapter(delta) => {
                book.chapter = (book.chapter as i32 + delta)
                    .clamp(0, state.cave.journey.chapter() as i32)
                    as usize;
                state.dirty = true;
            }
            Action::NextNote => {
                book.note = (book.note + 1) % cave::journey73::NOTES.len();
                state.dirty = true;
            }
            Action::Seed(seed) => {
                book.selected = Some(seed);
                state.dirty = true;
            }
            Action::NewSelected => {
                book.selected = Some(book.selected.unwrap_or(state.seed));
                if state.cave.tick > 0 && state.cave.outcome == Outcome::Playing {
                    book.open(expedition73::Page::Restart, &mut state);
                } else {
                    let seed = book.selected.unwrap_or(state.seed);
                    state.begin_seed(seed);
                    book.page = expedition73::Page::None;
                }
            }
            Action::CommitNew => {
                let seed = book
                    .selected
                    .unwrap_or_else(|| hash(state.seed.wrapping_add(0x9e3779b9)));
                state.begin_seed(seed);
                book.page = expedition73::Page::None;
            }
            Action::ConfirmTake(index) => {
                let slot = state.wand;
                if state.cave.take_offer(index, slot) {
                    book.close(&mut state);
                    state.editor = true;
                    state.trading = true;
                    state.paused = true;
                    state.dirty = true;
                }
            }
            Action::Reclaim => {
                let slot = state.wand;
                if state.cave.reclaim_wand(slot) {
                    state.dirty = true;
                }
            }
            Action::Outlet => {
                state.cave.flask.outlet = state.cave.flask.outlet.next();
                state.dirty = true;
            }
            Action::Douse => {
                state.flask_mode = cave::flask::Action::Douse;
                book.close(&mut state);
                state.paused = false;
            }
            Action::Home => {
                state.menu = true;
                state.paused = true;
                state.acc = 0.;
                state.pending_jump = false;
                state.block_pointer = true;
                state.dirty = true;
            }
            Action::Start => {
                book.page = expedition73::Page::None;
                state.block_pointer = true;
                state.menu = false;
                state.editor = false;
                state.trading = false;
                state.chart = false;
                state.paused = false;
                state.acc = 0.;
                state.pending_jump = false;
                state.dirty = true;
            }
            Action::Pause => {
                state.editor = false;
                state.trading = false;
                state.chart = false;
                state.paused = true;
                state.acc = 0.;
                state.pending_jump = false;
                state.dirty = true;
            }
            Action::Resume => {
                state.block_pointer = true;
                state.editor = false;
                state.trading = false;
                state.chart = false;
                state.paused = false;
                state.acc = 0.;
                state.pending_jump = false;
                state.dirty = true;
            }
            Action::Descend => {
                state.descend();
            }
            Action::Restart => state.restart(),
            Action::Retry => {
                state.retry();
                book.page = expedition73::Page::None;
            }
            Action::Chart => {
                state.chart = true;
                state.editor = false;
                state.trading = false;
                state.paused = true;
                state.acc = 0.;
                state.pending_jump = false;
                state.block_pointer = true;
                state.dirty = true;
            }
            Action::Flask(mode) => {
                state.flask_mode = mode;
                state.block_pointer = true;
                state.dirty = true;
            }
            Action::Wand(i) => {
                state.flask_mode = cave::flask::Action::None;
                state.wand = i;
                info!("WAND_SELECTED slot={}", i);
                state.dirty = true;
            }
            Action::Workshop => {
                state.trading = false;
                state.paused = true;
                state.editor = true;
                state.chart = false;
                state.dirty = true;
                state.block_pointer = true;
            }
            Action::Trade => {
                state.trading = true;
                state.editor = true;
                state.paused = true;
                state.dirty = true;
            }
            Action::Take(index) => {
                if state.cave.offer_in_reach(index) {
                    book.open(expedition73::Page::Take(index), &mut state);
                }
            }
            Action::TakeNearby(index) => {
                state.block_pointer = true;
                let slot = state.wand;
                if state.cave.offer_in_reach(index) && state.cave.take_offer(index, slot) {
                    let at = state.cave.offers[index].pos;
                    state.cave.spark(at, 3, 12);
                    state.dirty = true;
                }
            }
            Action::Metrics => {
                metrics.enabled = !metrics.enabled;
                state.dirty = true;
            }
            Action::SwapRunes(a, b) => {
                let w = state.wand;
                if state.cave.swap_runes(w, a, b) {
                    state.dirty = true;
                }
            }
            Action::Edit(slot) => {
                if state.cave.can_edit() {
                    book.open(expedition73::Page::Palette(slot, 0), &mut state);
                }
            }
        }
    }
}
/// Full-screen mapping shared by aim and renderer. The canvas always covers
/// the whole window: the longer axis fits exactly and the shorter axis is
/// symmetrically cropped, so no side or letterbox bars are ever visible.
/// Non-integer resize keeps nearest sharp, while integer windows have equal
/// physical pixel widths.
fn fit(w: f32, h: f32) -> (f32, Vec2) {
    let scale = (w / WIDTH as f32).max(h / HEIGHT as f32).max(0.01);
    (
        scale,
        Vec2::new(
            (w - WIDTH as f32 * scale) * 0.5,
            (h - HEIGHT as f32 * scale) * 0.5,
        ),
    )
}
#[allow(clippy::too_many_arguments)]
fn controls(
    mut book: ResMut<expedition73::Book>,
    mut metrics: ResMut<Metrics>,
    mut clock_active: Local<bool>,
    mut sticks: ResMut<TwinSticks>,
    mut touch_events: MessageReader<TouchInput>,
    #[allow(unused_variables)] ui_interactions: Query<&Interaction, With<Button>>,
    mut state: ResMut<Run>,
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut focus: MessageReader<WindowFocused>,
) {
    for ev in focus.read() {
        state.focused = ev.focused;
        sticks.cancel_all();
        if !ev.focused {
            state.paused = true;
            state.acc = 0.;
            state.pending_jump = false;
            state.block_pointer = true;
            state.dirty = true;
        }
    }
    if book.page != expedition73::Page::None {
        sticks.cancel_all();
        touch_events.clear();
        state.acc = 0.;
        state.pending_jump = false;
        *clock_active = false;
        if keys.just_pressed(KeyCode::Escape) {
            book.close(&mut state);
        }
        return;
    }
    if !state.menu && (keys.just_pressed(KeyCode::KeyJ) || keys.just_pressed(KeyCode::KeyB)) {
        let page = if keys.just_pressed(KeyCode::KeyB) {
            expedition73::Page::Vessel
        } else {
            expedition73::Page::Journal
        };
        book.open(page, &mut state);
        sticks.cancel_all();
        state.acc = 0.;
        *clock_active = false;
        return;
    }
    if keys.just_pressed(KeyCode::KeyM) && !state.menu && state.cave.outcome == Outcome::Playing {
        state.chart = !state.chart;
        state.editor = false;
        state.trading = false;
        state.paused = state.chart;
        state.dirty = true;
        state.acc = 0.;
        state.pending_jump = false;
        state.block_pointer = true;
    }
    if keys.just_pressed(KeyCode::Tab) && !state.menu && state.cave.outcome == Outcome::Playing {
        state.chart = false;
        state.editor = !state.editor;
        state.trading = false;
        state.paused = state.editor;
        state.dirty = true;
        state.acc = 0.;
        state.block_pointer = true;
    }
    for (slot, key) in [KeyCode::KeyZ, KeyCode::KeyX, KeyCode::KeyC]
        .into_iter()
        .enumerate()
    {
        if state.editor && keys.just_pressed(key) {
            let w = state.wand;
            if state.cave.edit_rune(w, slot) {
                state.dirty = true;
            }
        }
    }
    if keys.just_pressed(KeyCode::Escape) && !state.menu {
        state.editor = false;
        state.trading = false;
        state.chart = false;
        state.paused = !state.paused;
        state.block_pointer = true;
        state.pending_jump = false;
        state.acc = 0.;
        state.dirty = true;
    }
    if state.menu && keys.just_pressed(KeyCode::Enter) && state.cave.outcome == Outcome::Playing {
        state.menu = false;
        state.paused = false;
        state.block_pointer = true;
        state.dirty = true;
        state.acc = 0.;
    }
    if keys.just_pressed(KeyCode::Enter)
        && !state.menu
        && (state.cave.outcome == Outcome::Escaped || state.cave.deep_gate_open())
    {
        state.descend();
    }
    if keys.just_pressed(KeyCode::KeyR) && state.cave.outcome != Outcome::Playing {
        state.restart();
    }
    if keys.just_pressed(KeyCode::Digit1) {
        state.flask_mode = cave::flask::Action::None;
        state.wand = 0;
        state.dirty = true;
    }
    if keys.just_pressed(KeyCode::Digit2) {
        state.flask_mode = cave::flask::Action::None;
        state.wand = 1;
        state.dirty = true;
    }
    if keys.just_pressed(KeyCode::Digit3) {
        state.flask_mode = cave::flask::Action::None;
        state.wand = 2;
        state.dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        state.flask_mode = cave::flask::Action::None;
        state.wand = (state.wand + 2) % 3;
        state.dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyE) {
        state.flask_mode = cave::flask::Action::None;
        state.wand = (state.wand + 1) % 3;
        state.dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyG) {
        state.flask_mode = cave::flask::Action::Fill;
        state.dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyF) {
        state.flask_mode = cave::flask::Action::Pour;
        state.dirty = true;
    }
    let size = Vec2::new(window.width(), window.height());
    if state.layout != size {
        state.layout = size;
        state.dirty = true;
    }
    let mut axis = 0.;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        axis -= 1.;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        axis += 1.;
    }
    let mut jump = keys.just_pressed(KeyCode::Space)
        || keys.just_pressed(KeyCode::KeyW)
        || keys.just_pressed(KeyCode::ArrowUp);
    let mut thrust = keys.pressed(KeyCode::Space)
        || keys.pressed(KeyCode::KeyW)
        || keys.pressed(KeyCode::ArrowUp);
    let w = window.width().max(1.);
    let h = window.height().max(1.);
    if !mouse.pressed(MouseButton::Left) && touches.iter().next().is_none() {
        state.block_pointer = false;
    }
    let mut pointer: Option<Vec2> = None;
    let mut fire = false;
    #[cfg(not(target_os = "android"))]
    if let Some(p) = window.cursor_position() {
        pointer = Some(p);
        fire = mouse.pressed(MouseButton::Left)
            && p.y > 100.
            && p.x > 12.
            && p.x < w - 12.
            && !ui_interactions.iter().any(|i| *i != Interaction::None);
    }
    sticks.configure(
        StickLayout::new(size, safe_layout(&window)),
        !state.menu
            && !state.paused
            && state.focused
            && state.cave.outcome == Outcome::Playing
            && !state.block_pointer,
    );
    for event in touch_events.read() {
        sticks.feed(event.id, event.phase, event.position);
    }
    let stick = sticks.signal();
    if sticks.owned(0) {
        axis = stick.axis;
    }
    thrust |= stick.thrust;
    jump |= stick.jump;
    fire |= stick.fire;
    if state.block_pointer {
        fire = false;
        pointer = None;
    }
    if state.menu || state.paused || !state.focused || state.cave.outcome != Outcome::Playing {
        state.cave.fieldwork.request_kick = false;
        state.cave.fieldwork.request_probe = false;
        state.cave.fieldwork.request_mark = false;
        state.pending_jump = false;
        state.previous_pos = state.cave.pos;
        state.acc = 0.;
        *clock_active = false;
        return;
    }
    if keys.just_pressed(KeyCode::KeyK) {
        state.cave.request_kick();
    }
    if keys.just_pressed(KeyCode::KeyT) {
        state.cave.request_probe();
    }
    if keys.just_pressed(KeyCode::KeyV) {
        state.cave.request_mark();
    }
    let aim = if let Some(direction) = stick.aim {
        V2::new(direction.x, direction.y)
    } else if let Some(p) = pointer {
        motion63::pointer_aim(p, Vec2::new(w, h), state.cam, visual_position(&state))
    } else {
        state.cave.aim
    };
    let wall = if *clock_active {
        time.delta_secs_f64()
    } else {
        *clock_active = true;
        0.
    };
    let budget = clock::advance(state.acc, wall);
    state.acc = budget.remaining;
    let wand = state.wand;
    let flask_action = if fire {
        state.flask_mode
    } else {
        cave::flask::Action::None
    };
    let wand_fire = fire && state.flask_mode == cave::flask::Action::None;
    state.pending_jump |= jump;
    let mut once = state.pending_jump;
    let sim_start = std::time::Instant::now();
    let mut executed = 0;
    for _ in 0..budget.steps {
        state.previous_pos = state.cave.pos;
        let before = state.cave.outcome;
        state.cave.step_with_flask(
            Controls {
                axis,
                jump: once,
                thrust,
                aim,
                fire: wand_fire,
                wand,
            },
            flask_action,
        );
        once = false;
        state.pending_jump = false;
        executed += 1;
        if before != state.cave.outcome {
            state.dirty = true;
            state.acc = 0.;
            break;
        }
    }
    metrics.clock(executed, state.acc, budget.dropped);
    metrics.sim(sim_start.elapsed().as_secs_f32() * 1000.);
    let visual = visual_position(&state);
    let goal = V2::new(
        (visual.x + state.cave.aim.x * 20.).clamp(HALF_W, cave::W as f32 - HALF_W),
        (visual.y - 10.).clamp(HALF_H, cave::H as f32 - HALF_H),
    );
    let alpha = 1. - (-time.delta_secs() * 10.).exp();
    state.cam = state.cam + (goal - state.cam) * alpha;
}
/// One fixed-tick interpolation latency, no physics extrapolation through walls.
fn visual_position(state: &Run) -> V2 {
    if state.menu || state.paused || state.cave.outcome != Outcome::Playing {
        return state.cave.pos;
    }
    state.previous_pos
        + (state.cave.pos - state.previous_pos) * (state.acc / clock::STEP).clamp(0., 1.) as f32
}
fn palette(m: Matter) -> [[u8; 3]; 5] {
    match m {
        Matter::Rock => [
            [29, 32, 34],
            [49, 54, 54],
            [67, 72, 71],
            [91, 96, 91],
            [126, 130, 117],
        ],
        Matter::Soil => [
            [38, 29, 26],
            [68, 50, 35],
            [98, 72, 46],
            [126, 99, 65],
            [159, 131, 88],
        ],
        Matter::Sand => [
            [77, 61, 42],
            [120, 97, 62],
            [158, 131, 85],
            [182, 155, 104],
            [208, 181, 125],
        ],
        Matter::Wood => [
            [27, 29, 34],
            [48, 40, 36],
            [77, 60, 44],
            [106, 84, 58],
            [145, 120, 79],
        ],
        Matter::Water => [
            [15, 34, 58],
            [23, 54, 78],
            [32, 83, 108],
            [61, 132, 153],
            [125, 192, 191],
        ],
        Matter::Oil => [
            [24, 25, 37],
            [34, 32, 44],
            [47, 40, 51],
            [69, 52, 65],
            [96, 72, 82],
        ],
        Matter::Fire => [
            [92, 46, 43],
            [145, 69, 43],
            [198, 103, 52],
            [227, 151, 74],
            [243, 199, 116],
        ],
        Matter::Steam => [
            [28, 43, 49],
            [39, 57, 62],
            [56, 74, 76],
            [75, 92, 89],
            [103, 117, 104],
        ],
        Matter::Smoke => [
            [23, 29, 37],
            [34, 40, 47],
            [46, 51, 56],
            [61, 65, 65],
            [83, 86, 79],
        ],
        Matter::Crystal => [
            [22, 38, 43],
            [34, 64, 64],
            [58, 99, 89],
            [96, 138, 111],
            [151, 181, 134],
        ],
        Matter::Bedrock => [
            [15, 23, 31],
            [22, 32, 39],
            [31, 43, 48],
            [43, 56, 57],
            [60, 73, 69],
        ],
        Matter::Lava => [
            [61, 20, 14],
            [102, 32, 16],
            [158, 52, 20],
            [214, 94, 28],
            [247, 178, 64],
        ],
        Matter::Acid => [
            [18, 42, 20],
            [32, 74, 26],
            [58, 118, 32],
            [106, 168, 44],
            [178, 232, 84],
        ],
        Matter::Sludge => [
            [26, 30, 18],
            [42, 50, 26],
            [62, 72, 36],
            [88, 98, 50],
            [122, 132, 72],
        ],
        Matter::Blood => [
            [38, 12, 16],
            [64, 18, 22],
            [96, 26, 28],
            [132, 36, 36],
            [176, 58, 52],
        ],
        Matter::Alcohol => [
            [30, 42, 52],
            [46, 64, 74],
            [70, 92, 100],
            [104, 128, 132],
            [156, 184, 184],
        ],
        Matter::Gunpowder => [
            [26, 25, 24],
            [40, 38, 36],
            [56, 53, 50],
            [76, 72, 68],
            [102, 97, 92],
        ],
        Matter::Air => [[10, 20, 27]; 5],
    }
}
/// Explicit finite lookup table; per-pixel shading never allocates or blurs.
fn shade(m: Matter, index: usize, biome: Biome, level: usize) -> [u8; 3] {
    let level = (level / 4 * 4).min(31);
    let mut c = palette(m)[index];
    if matches!(m, Matter::Rock | Matter::Soil | Matter::Sand) {
        let deep = m == Matter::Rock;
        match biome {
            Biome::Mine => {}
            Biome::Cistern => {
                // Flooded cool tint: strong for rock, softer for loose ground.
                c[0] = c[0].saturating_sub(if deep { 9 } else { 5 });
                c[1] = c[1].saturating_add(if deep { 6 } else { 3 });
                c[2] = c[2].saturating_add(if deep { 20 } else { 12 });
            }
            Biome::Cinders => {
                // Warm ash-and-ember tint.
                c[0] = c[0].saturating_add(if deep { 18 } else { 10 });
                c[1] = c[1].saturating_sub(if deep { 7 } else { 4 });
                c[2] = c[2].saturating_add(if deep { 15 } else { 8 });
            }
        }
    }
    if !matches!(m, Matter::Crystal | Matter::Fire) {
        for (k, v) in c.iter_mut().enumerate() {
            let ambient = if k == 2 {
                46
            } else if k == 1 {
                43
            } else {
                39
            };
            *v = (*v as u16 * (ambient + level as u16 * (100 - ambient) / 31) / 100) as u8;
        }
    }
    c
}

struct Paint<'a> {
    data: &'a mut [u8],
    terrain_clip: Option<(&'a cave::Field, i32, i32)>,
    visibility: Option<&'a [u8]>,
    visibility_floor: u8,
    quiet: bool,
    opacity: u8,
}
impl<'a> Paint<'a> {
    fn new(data: &'a mut [u8]) -> Self {
        Self {
            data,
            terrain_clip: None,
            visibility: None,
            visibility_floor: 0,
            quiet: false,
            opacity: 255,
        }
    }
    fn uncovered(&self, x: i32, y: i32) -> bool {
        self.terrain_clip
            .is_none_or(|(f, ox, oy)| !f.get(ox + x, oy + y).solid())
    }
    fn pixel_alpha(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 || !self.uncovered(x, y) {
            return 0;
        }
        self.visibility.map_or(255, |m| {
            let alpha = m[y as usize * WIDTH + x as usize];
            if alpha == 0 {
                0
            } else {
                alpha.max(self.visibility_floor)
            }
        })
    }
    fn write_pixel(&mut self, x: i32, y: i32, color: [u8; 3]) {
        self.write_coverage(x, y, color, 255);
    }
    fn write_coverage(&mut self, x: i32, y: i32, color: [u8; 3], source: u8) {
        let alpha = ((self.pixel_alpha(x, y) as u32 * source as u32 * self.opacity as u32 + 32512)
            / 65025) as u16;
        if alpha == 0 {
            return;
        }
        let at = (y as usize * WIDTH + x as usize) * 4;
        if alpha == 255 {
            self.data[at..at + 4].copy_from_slice(&[color[0], color[1], color[2], 255]);
            return;
        }
        for (k, c) in color.into_iter().enumerate() {
            self.data[at + k] =
                ((c as u16 * alpha + self.data[at + k] as u16 * (255 - alpha) + 127) / 255) as u8;
        }
        self.data[at + 3] = 255;
    }
    fn dot(&mut self, x: i32, y: i32, c: [u8; 3]) {
        self.write_pixel(x, y, c);
    }
    fn line(&mut self, x: i32, y: i32, xx: i32, yy: i32, c: [u8; 3]) {
        let dx = xx - x;
        let dy = yy - y;
        if dx == 0 && dy == 0 {
            self.dot(x, y, c);
            return;
        }
        let n = dx.abs().max(dy.abs());
        for j in 0..=n {
            self.dot(x + dx * j / n, y + dy * j / n, c);
        }
    }
    fn sprite_tint(
        &mut self,
        at: (i32, i32),
        size: (usize, usize),
        raw: &[u8],
        flip: bool,
        tint: Option<[u8; 3]>,
    ) {
        let (x, y) = at;
        let (w, h) = size;
        let x0 = (-x).max(0) as usize;
        let y0 = (-y).max(0) as usize;
        let x1 = (WIDTH as i32 - x).clamp(0, w as i32) as usize;
        let y1 = (HEIGHT as i32 - y).clamp(0, h as i32) as usize;
        for yy in y0..y1 {
            for xx in x0..x1 {
                let sx = if flip { w - 1 - xx } else { xx };
                let i = (yy * w + sx) * 4;
                if raw[i + 3] != 0 {
                    let color = if let Some(t) = tint {
                        std::array::from_fn(|k| ((raw[i + k] as u16 + t[k] as u16 * 2) / 3) as u8)
                    } else {
                        [raw[i], raw[i + 1], raw[i + 2]]
                    };
                    self.write_coverage(x + xx as i32, y + yy as i32, color, raw[i + 3]);
                }
            }
        }
    }
}
/// World-coordinate ring cache: static decoration only, never material state.
/// Invalidated by seed; moving one pixel computes only the entering row/column.
#[derive(Resource)]
struct DrawCache {
    seed: Option<u32>,
    background: Vec<[u8; 3]>,
    ink: Vec<[u8; 2]>,
    deposits: Vec<cave::habitat::Deposit>,
    province_rows: Vec<(i32, province55::RowStyle)>,
    ink_tags: Vec<(i32, i32)>,
    tags: Vec<(i32, i32)>,
    fire: Vec<u8>,
    shades: Vec<[u8; 3]>,
}
impl Default for DrawCache {
    fn default() -> Self {
        Self {
            seed: None,
            background: vec![[0; 3]; WIDTH * HEIGHT],
            ink: vec![[2; 2]; WIDTH * HEIGHT],
            deposits: vec![cave::habitat::Deposit::Stone; WIDTH * HEIGHT],
            province_rows: vec![(i32::MIN, province55::RowStyle::default()); HEIGHT],
            ink_tags: vec![(i32::MIN, i32::MIN); WIDTH * HEIGHT],
            tags: vec![(i32::MIN, i32::MIN); WIDTH * HEIGHT],
            fire: vec![0; WIDTH * HEIGHT],
            shades: [Biome::Mine, Biome::Cistern, Biome::Cinders]
                .into_iter()
                .flat_map(|b| {
                    [
                        Matter::Air,
                        Matter::Rock,
                        Matter::Soil,
                        Matter::Sand,
                        Matter::Water,
                        Matter::Oil,
                        Matter::Wood,
                        Matter::Fire,
                        Matter::Steam,
                        Matter::Smoke,
                        Matter::Crystal,
                        Matter::Bedrock,
                        Matter::Lava,
                        Matter::Acid,
                        Matter::Sludge,
                        Matter::Blood,
                        Matter::Alcohol,
                        Matter::Gunpowder,
                    ]
                    .into_iter()
                    .flat_map(move |m| {
                        (0..5).flat_map(move |i| (0..32).map(move |l| shade(m, i, b, l)))
                    })
                })
                .collect(),
        }
    }
}
impl DrawCache {
    fn prepare(&mut self, game: &Cave) {
        if self.seed != Some(game.world.seed) {
            self.tags.fill((i32::MIN, i32::MIN));
            self.ink_tags.fill((i32::MIN, i32::MIN));
            self.province_rows
                .fill((i32::MIN, province55::RowStyle::default()));
            self.seed = Some(game.world.seed);
        }
        self.fire.fill(0);
    }
    fn ink(&mut self, game: &Cave, x: i32, y: i32, soil: bool) -> usize {
        let i = y.rem_euclid(HEIGHT as i32) as usize * WIDTH + x.rem_euclid(WIDTH as i32) as usize;
        if self.ink_tags[i] != (x, y) {
            self.ink[i] = [u8::MAX; 2];
            self.deposits[i] = cave::habitat::deposit(game.world.seed, x, y);
            self.ink_tags[i] = (x, y);
        }
        let kind = usize::from(soil);
        if self.ink[i][kind] == u8::MAX {
            self.ink[i][kind] =
                pixel::stratum(game.world.seed, x, y, soil, Biome::at(y as f32)) as u8;
        }
        self.ink[i][kind] as usize
    }

    fn province_row(&mut self, seed: u32, y: i32) -> province55::RowStyle {
        let i = y.rem_euclid(HEIGHT as i32) as usize;
        if self.province_rows[i].0 != y {
            self.province_rows[i] = (y, province55::RowStyle::new(seed, y));
        }
        self.province_rows[i].1
    }
    fn deposit_at(&self, x: i32, y: i32) -> cave::habitat::Deposit {
        let i = y.rem_euclid(HEIGHT as i32) as usize * WIDTH + x.rem_euclid(WIDTH as i32) as usize;
        debug_assert_eq!(self.ink_tags[i], (x, y));
        self.deposits[i]
    }
    fn owned_bytes(&self) -> usize {
        self.background.len() * std::mem::size_of::<[u8; 3]>()
            + self.ink.len() * 2
            + self.ink_tags.len() * 8
            + self.tags.len() * 8
            + self.fire.len()
            + self.shades.len() * 3
            + self.deposits.len() * std::mem::size_of::<cave::habitat::Deposit>()
            + self.province_rows.len() * std::mem::size_of::<(i32, province55::RowStyle)>()
    }
    fn background(&mut self, game: &Cave, x: i32, y: i32) -> [u8; 3] {
        let i = y.rem_euclid(HEIGHT as i32) as usize * WIDTH + x.rem_euclid(WIDTH as i32) as usize;
        if self.tags[i] != (x, y) {
            self.background[i] = backdrop(game, x, y);
            self.tags[i] = (x, y);
        }
        self.background[i]
    }
}
// Granular deposits must not inherit the stone atlas' connected fracture lines.
// World-locked fine grains + broad faint depositional bands, no time flicker.
fn sand_index(seed: u32, x: i32, y: i32, top: bool, side: bool, bottom: bool) -> usize {
    let grain = hash(seed ^ (x as u32).wrapping_mul(137) ^ (y as u32).wrapping_mul(719));
    if top {
        return if grain.is_multiple_of(5) { 4 } else { 3 };
    }
    if side {
        return if grain.is_multiple_of(4) { 3 } else { 2 };
    }
    if bottom {
        return 1;
    }
    let bend = emberfield_sim::cave_world::geology::noise(seed ^ 0x53414e44, x, 0, 57, 1) / 120;
    let band = (y + bend).rem_euclid(13) < 2;
    match grain % 17 {
        0 => 1,
        1..=3 => 3,
        _ => {
            if band {
                3
            } else {
                2
            }
        }
    }
}
fn wood_index(g: &Cave, x: i32, y: i32, top: bool) -> usize {
    if top {
        return 3;
    }
    let horizontal = g.field.get(x - 3, y) == Matter::Wood && g.field.get(x + 3, y) == Matter::Wood;
    let (along, across) = if horizontal { (x, y) } else { (y, x) };
    let h =
        hash((along.div_euclid(11) as u32) ^ ((across as u32).wrapping_mul(737)) ^ g.world.seed);
    if across.rem_euclid(5) == 0 {
        1
    } else if h.is_multiple_of(7) {
        3
    } else {
        2
    }
}
fn mineral_index(seed: u32, x: i32, y: i32, mat: Matter, top: bool) -> usize {
    if top {
        return if mat == Matter::Crystal { 4 } else { 3 };
    }
    if mat == Matter::Crystal {
        let facet = (x + y.div_euclid(9) + noise(seed ^ 45, x, y, 37, 29) / 250).rem_euclid(11);
        match facet {
            0..=2 => 1,
            3..=6 => 2,
            7..=9 => 3,
            _ => 4,
        }
    } else {
        let joint = (y + noise(seed ^ 46, x, 0, 47, 1) / 90).rem_euclid(23);
        if joint == 0 {
            0
        } else if hash(seed ^ (x as u32).wrapping_mul(143) ^ (y as u32).wrapping_mul(787))
            .is_multiple_of(13)
        {
            2
        } else {
            1
        }
    }
}
fn gas_index(seed: u32, x: i32, y: i32, tick: u32, steam: bool) -> usize {
    let mass = noise(
        seed ^ 0x434c4f55,
        x + (tick / 9) as i32,
        y - (tick / 11) as i32,
        9,
        7,
    );
    if mass < 300 {
        1
    } else if mass > 690 && steam {
        3
    } else {
        2
    }
}
fn flame_index(x: i32, y: i32, tick: u32) -> usize {
    look57::flame_index(x, y, tick)
}
fn liquid_index(game: &Cave, x: i32, y: i32, mat: Matter, exposed: bool) -> usize {
    look57::liquid_index(game, x, y, mat, exposed)
}
#[cfg(test)]
fn draw_terrain(game: &Cave, cam: V2, bytes: &mut [u8], cache: &mut DrawCache) {
    draw_terrain_lit(game, cam, bytes, cache, None);
}
fn draw_terrain_lit(
    game: &Cave,
    cam: V2,
    bytes: &mut [u8],
    cache: &mut DrawCache,
    lighting: Option<&lighting67::Lighting>,
) {
    cache.prepare(game);
    let mut p = Paint::new(bytes);
    let ox = cam.x.round() as i32 - WIDTH as i32 / 2;
    let oy = cam.y.round() as i32 - HEIGHT as i32 / 2;
    if let Some(light) = lighting {
        cache.fire.copy_from_slice(&light.warm);
    } else {
        let mut lights = [(0, 0); 24];
        let mut light_count = 0;
        for yy in (0..HEIGHT as i32).step_by(4) {
            for xx in (0..WIDTH as i32).step_by(4) {
                if light_count < 24 && game.field.hot(ox + xx, oy + yy) {
                    lights[light_count] = (ox + xx, oy + yy);
                    light_count += 1;
                }
            }
        }
        // Soft radial max-union: bounded24 lights, never additive washout.
        for &(lx, ly) in &lights[..light_count] {
            let cx = lx - ox;
            let cy = ly - oy;
            for y in (cy - 29).max(0)..=(cy + 29).min(HEIGHT as i32 - 1) {
                let dy = y - cy;
                for x in (cx - 29).max(0)..=(cx + 29).min(WIDTH as i32 - 1) {
                    let dx = x - cx;
                    if dx * dx + dy * dy < 900 {
                        let at = y as usize * WIDTH + x as usize;
                        cache.fire[at] =
                            cache.fire[at].max(((900 - dx * dx - dy * dy) * 255 / 900) as u8);
                    }
                }
            }
        }
    }
    for y in 0..HEIGHT as i32 {
        let wy = oy + y;
        // These values are invariant across the entire scanline. Hoisting them
        // avoids repeating row-coordinate math and biome classification for
        // every solid pixel without changing any per-pixel inputs or output.
        let dy = wy as f32 - game.pos.y;
        let dy2 = dy * dy;
        let biome = Biome::at(wy as f32);
        let biome_index = match biome {
            Biome::Mine => 0,
            Biome::Cistern => 1,
            Biome::Cinders => 2,
        };
        let mut province_row = None;
        for x in 0..WIDTH as i32 {
            let wx = ox + x;
            let mat = game.field.get(wx, wy);
            if mat == Matter::Air {
                let bg = cache.background(game, wx, wy);
                p.dot(
                    x,
                    y,
                    lighting.map_or(bg, |l| l.air_color(y as usize * WIDTH + x as usize, bg)),
                );
                continue;
            }
            let exposed = game.field.get(wx, wy - 1) == Matter::Air;
            let side = game.field.get(wx - 1, wy) == Matter::Air;
            let right = game.field.get(wx + 1, wy) == Matter::Air;
            let underside = game.field.get(wx, wy + 1) == Matter::Air;
            let body = if matches!(mat, Matter::Rock | Matter::Soil) {
                cache.ink(game, wx, wy, mat == Matter::Soil)
            } else {
                2
            };
            let mut index = pixel::rim(
                game.world.seed,
                wx,
                wy,
                [exposed, side, right, underside],
                body,
            );
            if mat == Matter::Sand {
                index = sand_index(game.world.seed, wx, wy, exposed, side, underside);
            }
            if mat == Matter::Wood {
                index = wood_index(game, wx, wy, exposed);
            }
            if mat.liquid() {
                index = liquid_index(game, wx, wy, mat, exposed);
            }
            if matches!(mat, Matter::Crystal | Matter::Bedrock) {
                index = mineral_index(game.world.seed, wx, wy, mat, exposed);
            }
            if matches!(mat, Matter::Steam | Matter::Smoke) {
                index = gas_index(game.world.seed, wx, wy, game.tick, mat == Matter::Steam);
            }
            if mat == Matter::Fire {
                index = flame_index(wx, wy, game.tick);
            }
            let dx = wx as f32 - game.pos.x;
            let distance_sq = dx * dx + dy2;
            let i = y as usize * WIDTH + x as usize;
            let mut hero = lighting.map_or_else(
                || ((1. - (distance_sq / 18000.).min(1.)) * 31.) as usize,
                |l| l.hero[i] as usize,
            );
            // Shadow belongs to the walkable air, not to the rock itself: a
            // slower, floored curve keeps solid matter legible at any distance
            // while open space still falls into darkness.
            if mat.solid() {
                let far = ((1. - (distance_sq / 64000.).min(1.)) * 22.) as usize;
                hero = hero.max(far).max(13);
            }
            let fire = cache.fire[i];
            let cool = lighting.map_or(0, |l| l.cool[i]);
            let level = hero.max(fire.max(cool) as usize * 31 / 255).min(31);
            let mut color =
                cache.shades[((biome_index * 18 + mat as usize) * 5 + index) * 32 + level];
            color = province55::depth_color(wy, mat, index, level, color);
            if wy >= emberfield_sim::cave_world::GRID_TOP as i32
                && matches!(mat, Matter::Rock | Matter::Soil | Matter::Sand)
            {
                let row =
                    province_row.get_or_insert_with(|| cache.province_row(game.world.seed, wy));
                color = row.apply(wx, color);
            }
            if fire > 0 && !matches!(mat, Matter::Fire | Matter::Crystal) {
                color[0] = color[0].saturating_add(fire / 22);
                color[1] = color[1].saturating_add(fire / 60);
            }
            color[1] = color[1].saturating_add(cool / 60);
            color[2] = color[2].saturating_add(cool / 28);
            let deposit = if matches!(mat, Matter::Rock | Matter::Soil) {
                Some(cache.deposit_at(wx, wy))
            } else {
                None
            };
            let color = material_finish_with_deposit(game, wx, wy, mat, color, deposit);
            p.dot(x, y, surface54::skin(game, wx, wy, mat, color));
        }
    }
}

#[cfg(test)]
fn material_finish(game: &Cave, x: i32, y: i32, mat: Matter, color: [u8; 3]) -> [u8; 3] {
    let deposit = if matches!(mat, Matter::Rock | Matter::Soil) {
        Some(cave::habitat::deposit(game.world.seed, x, y))
    } else {
        None
    };
    material_finish_with_deposit(game, x, y, mat, color, deposit)
}
fn material_finish_with_deposit(
    game: &Cave,
    x: i32,
    y: i32,
    mat: Matter,
    mut color: [u8; 3],
    deposit: Option<cave::habitat::Deposit>,
) -> [u8; 3] {
    if let Some(deposit) = deposit {
        color = look57::stone_with_deposit(game, x, y, mat, color, deposit);
    }
    let heat = game.field.heat_at(x, y);
    // Readable thermal warning on surfaces, not a fake Celsius scale.
    if !matches!(
        mat,
        Matter::Air | Matter::Fire | Matter::Steam | Matter::Smoke | Matter::Bedrock
    ) && heat >= 112
    {
        let glow = ((heat - 112) / 6).min(80) as u8;
        color[0] = color[0].saturating_add(glow);
        color[1] = color[1].saturating_add(glow / 4);
        color[2] = color[2].saturating_sub(glow / 5);
    }
    if matches!(mat, Matter::Wood | Matter::Oil | Matter::Sludge) && game.field.hot(x, y) {
        let pulse = if (x + y + game.tick as i32 / 4).rem_euclid(5) < 2 {
            35
        } else {
            18
        };
        color[0] = color[0].saturating_add(pulse);
        color[1] = color[1].saturating_add(pulse / 3);
    }
    if matches!(mat, Matter::Steam | Matter::Smoke) {
        let bg = backdrop(game, x, y);
        let alpha = if mat == Matter::Steam {
            if game.field.scalding(x, y) { 170 } else { 125 }
        } else {
            95
        };
        for k in 0..3 {
            color[k] = ((color[k] as u16 * alpha + bg[k] as u16 * (255 - alpha)) / 255) as u8;
        }
    }
    if mat.liquid() {
        color = look57::translucent_liquid(game, x, y, mat, color);
    }
    color
}

fn draw_blast_wave(
    p: &mut Paint,
    cue: &emberfield_sim::cave_feedback::Cue,
    origin: (i32, i32),
    age: f32,
    color: [u8; 3],
) {
    let (x, y) = origin;
    // Fragments follow the pre-impact exposure envelope, not a circle through walls.
    for (i, &reach) in cue.blast_spokes.iter().enumerate() {
        if reach == 0 {
            continue;
        }
        let (dx, dy) = cave::blast::DIRECTIONS[i];
        let front = (age * 1.4).min(1.) * reach as f32;
        let fx = x + (dx as f32 * front / 1024.).round() as i32;
        let fy = y + (dy as f32 * front / 1024.).round() as i32;
        p.dot(fx, fy, color);
        if cue.blast_radius >= 12 && age < 0.65 {
            p.dot(fx + dy.signum(), fy - dx.signum(), color);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render(
    state: Res<Run>,
    book: Res<expedition73::Book>,
    canvas: Res<Canvas>,
    mut images: ResMut<Assets<Image>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut surface: Single<&mut Sprite, With<ScreenImage>>,
    mut cache: ResMut<DrawCache>,
    mut metrics: ResMut<Metrics>,
    mut gate: Local<work::Gate>,
    mut actor_motion: Local<look57::ActorMotion>,
    mut vision: Local<view67::Vision>,
    mut lighting: Local<lighting67::Lighting>,
    time: Res<Time>,
    mut title_frame: Local<u64>,
) {
    let raster_start = std::time::Instant::now();
    let (scale, _) = fit(window.width(), window.height());
    let size = Some(Vec2::new(WIDTH as f32 * scale, HEIGHT as f32 * scale));
    if surface.custom_size != size {
        surface.custom_size = size;
    }
    let frozen =
        state.menu || state.paused || !state.focused || state.cave.outcome != Outcome::Playing;
    let tf = (time.elapsed_secs_f64() * 10.) as u64;
    let title_changed = state.menu && state.focused && !book.quiet && *title_frame != tf;
    *title_frame = tf;
    if !gate.draw(
        frozen,
        state.dirty || title_changed,
        work::Stamp::of(&state),
    ) {
        #[cfg(all(debug_assertions, not(target_os = "android")))]
        if gate.skips.is_multiple_of(120) {
            eprintln!("RASTER_FROZEN_REUSE skips={}", gate.skips);
        }
        // Do not call Assets::get_mut: even an untouched mutable asset handle
        // would flag the image modified and trigger unnecessary extraction.
        return;
    }
    let Some(im) = images.get_mut(&canvas.0) else {
        gate.invalidate();
        return;
    };
    let Some(bytes) = im.data.as_mut() else {
        gate.invalidate();
        return;
    };
    if state.menu {
        menu79::title(bytes, state.seed, tf, menu79::current());
        return;
    }
    let game = &state.cave;
    let ox = state.cam.x.round() as i32 - WIDTH as i32 / 2;
    let oy = state.cam.y.round() as i32 - HEIGHT as i32 / 2;
    if state.dirty && game.tick == 0 {
        vision.reset();
    }
    vision.update_at(
        game,
        visual_position(&state),
        (ox, oy),
        if frozen { 0. } else { time.delta_secs() },
    );
    lighting.prepare(game, visual_position(&state), (ox, oy), &vision);
    debug_assert!(vision.owned_bytes() + lighting.owned_bytes() < 2 * 1024 * 1024);
    draw_terrain_lit(game, state.cam, bytes, &mut cache, Some(&lighting));
    let mut p = Paint::new(bytes);
    let project = |a: V2| ((a.x.round() as i32 - ox), (a.y.round() as i32 - oy));
    organic53::rear(&mut p, game, ox, oy);
    regions56::rear(&mut p, game, ox, oy);
    biomes::ambience(&mut p, game, ox, oy);
    look57::weather(&mut p, game, ox, oy);
    look57::wet_glints(&mut p, game, ox, oy);
    look57::chemical_glints(&mut p, game, ox, oy);
    // Non-colliding shards/fungi are anchored to surviving real terrain.
    // Wood branches/roots and rubble are physical cells, not these sprites.
    for detail in &game.world.details {
        if detail.kind != 2 || !detail.variant.is_multiple_of(4) {
            continue;
        }
        let at = detail.pos;
        let (x, y) = project(at);
        if x < -10 || y < -12 || x >= WIDTH as i32 + 10 || y >= HEIGHT as i32 + 12 {
            continue;
        }
        if !game.field.get(at.x as i32, at.y as i32).solid()
            || game.field.get(at.x as i32, at.y as i32 - 1).solid()
        {
            continue;
        }
        if detail.kind == 2 {
            let flip = if detail.variant & 1 == 0 { 1 } else { -1 };
            p.line(x - 4, y - 1, x + 3, y - 1, [105, 87, 67]);
            p.line(x - 4, y - 2, x - 5, y - 5, [87, 70, 56]);
            p.line(x + 3, y - 2, x + 4, y - 4, [132, 103, 72]);
            p.dot(x + flip, y - 4, [118, 91, 66]);
            p.dot(x + 6, y - 1, [81, 74, 62]);
        } else {
            for (dx, h) in [(-3, 4), (2, 6), (6, 3)] {
                p.line(x + dx, y - 1, x + dx, y - h, [87, 111, 94]);
                p.line(x + dx - 2, y - h, x + dx + 2, y - h, [105, 147, 134]);
                p.line(
                    x + dx - 1,
                    y - h - 1,
                    x + dx + 1,
                    y - h - 1,
                    [132, 166, 143],
                );
            }
        }
    }
    landscape75::flora(&mut p, game, ox, oy);
    if !book.quiet {
        graphics74::liquids(&mut p, game, ox, oy);
    }
    vision.shade_terrain(p.data);
    p.visibility = Some(&vision.alpha);
    art52::emissives(&mut p, game, ox, oy);
    p.quiet = book.quiet;
    view66::draw_current(&mut p, game, ox, oy);
    graphics74::fixtures(&mut p, game, ox, oy);
    if book.show_trace {
        graphics74::trail(&mut p, game, ox, oy);
    }
    p.visibility = None;
    let hero = visual_position(&state);
    let (hx, hy) = project(hero);
    let f = actor_motion.frame(game);
    style76::hero(&mut p, game, (hx, hy), f);
    graphics74::hero_action(&mut p, game, (hx, hy));
    if state.flask_mode == cave::flask::Action::None {
        let (tipx, tipy) = project(style76::wand_tip(game, hero));
        let (handx, handy) = project(graphics73::hand(game, hero));
        p.line(handx, handy, tipx, tipy, [130, 111, 74]);
        p.dot(
            tipx,
            tipy,
            match state.wand {
                1 => [224, 151, 91],
                2 => [187, 152, 188],
                _ => [163, 204, 175],
            },
        );
    } else {
        style76::flask(&mut p, game, hero, state.flask_mode, (ox, oy));
    }

    if game.burning > 0. {
        p.dot(hx - 4, hy + 3, [232, 154, 74]);
        p.dot(hx + 3, hy - 4, [245, 193, 105]);
    }
    if game.invuln > 0. && game.tick % 4 < 2 {
        p.line(hx - 3, hy - 14, hx + 2, hy - 14, [217, 196, 152]);
    }
    let distance = (1..=27)
        .find(|i| {
            let at = hero + game.aim * (*i as f32);
            game.field.get(at.x as i32, at.y as i32).solid()
        })
        .unwrap_or(27);
    let (cx, cy) = project(hero + game.aim * distance as f32);
    let active = &game.wands[state.wand];
    let color = if distance < 27 {
        [154, 124, 103]
    } else if active.preview_available().count == 0 {
        [184, 118, 103]
    } else if active.wait() > 0. {
        [163, 153, 116]
    } else {
        [158, 190, 172]
    };
    p.dot(cx - 2, cy, color);
    p.dot(cx + 2, cy, color);
    p.dot(cx, cy - 2, color);
    p.dot(cx, cy + 2, color);
    interact::hand_button(&mut p, game, ox, oy);
    interact::gate_shimmer(&mut p, game, ox, oy);
    metrics.raster(raster_start.elapsed().as_secs_f32() * 1000.);
}
fn text(value: &str, font: &Handle<Font>, size: f32) -> (Text, TextFont, TextColor) {
    (
        Text::new(value),
        TextFont {
            font: font.clone(),
            font_size: size,
            ..default()
        },
        TextColor(Color::srgb(0.82, 0.84, 0.74)),
    )
}
fn button(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, label: &str, action: Action) {
    parent
        .spawn((
            Button,
            action,
            Node {
                padding: UiRect::axes(px(12), px(9)),
                min_height: px(44),
                border: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.13, 0.20, 0.23)),
            BorderColor::all(Color::srgb(0.45, 0.55, 0.48)),
        ))
        .with_children(|b| {
            b.spawn(text(label, font, 15.));
        });
}
fn small_button(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    label: &str,
    action: Action,
) {
    parent
        .spawn((
            Button,
            action,
            Node {
                padding: UiRect::axes(px(9), px(7)),
                min_height: px(44),
                min_width: px(44),
                border: UiRect::all(px(1)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.13, 0.20, 0.23)),
            BorderColor::all(Color::srgb(0.45, 0.55, 0.48)),
        ))
        .with_children(|p| {
            p.spawn(text(label, font, 12.));
        });
}
fn workshop_panel72(
    panel: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    state: &Run,
    short: bool,
) {
    let w = &state.cave.wands[state.wand];
    panel.spawn(Node {width:percent(100),column_gap:px(8),..default()}).with_children(|row| {
        row.spawn(Node {width:percent(43),row_gap:px(4),flex_direction:FlexDirection::Column,..default()}).with_children(|left| {
            left.spawn(Node {column_gap:px(4),..default()}).with_children(|r| {
                for i in 0..3 {small_button(r,font,&format!("{}{}",i+1,if i==state.wand {" ·"} else {""}),Action::Wand(i));}
            });
            left.spawn(text(&format!("МАНА {:.0}/{:.0} +{:.0}/с\nКАСТ {:.2} / ЦИКЛ {:.2}с",w.mana,w.maximum,w.regen,w.delay,w.recharge),font,if short {10.} else {12.}));
            for slot in 0..3 {small_button(left,font,&format!("{} · {}",slot+1,w.deck[slot].name()),Action::Edit(slot));}
            if state.cave.can_edit() {
                left.spawn(Node {column_gap:px(4),..default()}).with_children(|r| {
                    for (a,b) in [(0,1),(1,2),(0,2)] {small_button(r,font,&format!("{}<>{}",a+1,b+1),Action::SwapRunes(a,b));}
                });
            }
        });
        row.spawn(Node {width:percent(55),row_gap:px(if short {5.} else {10.}),flex_direction:FlexDirection::Column,..default()}).with_children(|right| {
            right.spawn(text(&wand_ui::preview(w),font,if short {10.} else {12.}));
            right.spawn(text(&forecast73::line(w),font,if short {10.}else{11.}));
            right.spawn(Node{column_gap:px(4),..default()}).with_children(|r|{small_button(r,font,"РИТМ / МАНА",Action::Book(expedition73::Page::Forecast));if state.cave.can_edit()&&!state.cave.engineering.undo.is_empty(){small_button(r,font,"ОТМЕНА",Action::UndoRunes);}});
            if !short {
                for rune in w.deck {right.spawn(text(rune.hint(),font,11.));}
            }
            right.spawn(text(if state.cave.can_edit() {"Слот: выбор карты. Z/X/C — по кругу.\n<> меняет порядок, не пополняет ману.\nПУСТО — пропуск. БУР — мягкая порода.\nПРОБОЙ не проходит сквозь стены."} else {"Вдали от верстака — только осмотр.\nМодификаторы действуют на группу."},font,if short {10.} else {12.}));
            if !w.editable_projectile() {right.spawn(text("НЕТ СНАРЯДА: добавь атакующую карту.",font,11.));}
            if state.cave.exchange_in_reach() || state.cave.offers.iter().enumerate().any(|(i,_)|state.cave.offer_in_reach(i)) {small_button(right,font,"СРАВНИТЬ НАХОДКИ",Action::Trade);}
            small_button(right,font,"ЗАКРЫТЬ / TAB",Action::Resume);
        });
    });
}
fn trade_panel(panel: &mut ChildSpawnerCommands, font: &Handle<Font>, state: &Run, short: bool) {
    panel
        .spawn(Node {
            column_gap: px(5),
            ..default()
        })
        .with_children(|row| {
            for i in 0..3 {
                small_button(
                    row,
                    font,
                    &format!(
                        "ЖЕЗЛ {}{}",
                        i + 1,
                        if state.wand == i {
                            " · ВЫБРАН"
                        } else {
                            ""
                        }
                    ),
                    Action::Wand(i),
                );
            }
        });
    let w = &state.cave.wands[state.wand];
    panel.spawn(text(
        &format!(
            "ТВОЙ: мана {:.0}, +{:.0}/с; каст {:.2}с, перезарядка {:.2}с",
            w.maximum, w.regen, w.delay, w.recharge
        ),
        font,
        if short { 10. } else { 13. },
    ));
    if !(short && state.cave.exchange_in_reach()) {
        panel.spawn(text(if short{"Прежний остаётся здесь. Обмен без золота. Скобки — разница."}else{"Предыдущий жезл остаётся здесь до следующей покупки. Возврат без золота.\nМана/+с: больше лучше; задержки: меньше лучше. Скобки — разница."},font,if short {10.}else{12.}));
    }
    if state.cave.exchange_in_reach() {
        panel
            .spawn(Node {
                column_gap: px(6),
                ..default()
            })
            .with_children(|row| {
                small_button(row, font, "ОБМЕНЯТЬ НА ПРЕЖНИЙ", Action::Reclaim);
                small_button(
                    row,
                    font,
                    "ОСМОТР",
                    Action::Book(expedition73::Page::Exchange),
                );
            });
    }
    let nearby: Vec<_> = state
        .cave
        .offers
        .iter()
        .enumerate()
        .filter(|(i, _)| state.cave.offer_in_reach(*i))
        .collect();
    if nearby.is_empty() {
        panel.spawn(text("Здесь больше нет доступных жезлов.", font, 12.));
    }
    panel.spawn(Node{width:percent(100),column_gap:px(6),..default()}).with_children(|row|{
      for (i,o) in nearby {
        row.spawn((Node{width:percent(49),padding:UiRect::all(px(5)),row_gap:px(4),flex_direction:FlexDirection::Column,..default()},BackgroundColor(Color::srgb(0.045,0.085,0.11)))).with_children(|card|{
            let n=&o.wand;
            let comparison=format!("{} · {}\nМАНА {:.0} ({:+.0}) · +{:.0}/с ({:+.0})\nКАСТ {:.2} ({:+.2})\nПЕРЕЗАРЯДКА {:.2} ({:+.2})\n{} / {} / {}",o.name,if o.price==0 {"НАХОДКА".to_owned()}else{format!("{} ЗОЛОТА",o.price)},n.maximum,n.maximum-w.maximum,n.regen,n.regen-w.regen,n.delay,n.delay-w.delay,n.recharge,n.recharge-w.recharge,n.deck[0].name(),n.deck[1].name(),n.deck[2].name());
            card.spawn(text(&comparison,font,if short {10.}else{13.}));
            card.spawn(text(&forecast73::acquired_line(n),font,if short {9.}else{11.}));
            if state.cave.gold>=o.price {
                small_button(card,font,&format!("{} → ЖЕЗЛ {}",if o.price==0 {"ВЗЯТЬ"}else{"КУПИТЬ"},state.wand+1),Action::Take(i));
            } else {card.spawn(text(&format!("НУЖНО {} · ЕСТЬ {}",o.price,state.cave.gold),font,11.));}
        });
      }
    });
    small_button(panel, font, "НАЗАД К РУНАМ", Action::Workshop);
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn interface(
    book: Res<expedition73::Book>,
    metrics: Res<Metrics>,
    touch_ui: Res<touch_ui::Enabled>,
    mut metric_text: Query<
        (&mut Text, &mut Node),
        (With<MetricText>, Without<Hud>, Without<FlaskHud>),
    >,
    mut last_insets: Local<[f32; 4]>,
    mut commands: Commands,
    mut state: ResMut<Run>,
    font: Res<Typeface>,
    roots: Query<Entity, With<MenuRoot>>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    for (mut text, mut node) in &mut metric_text {
        let [l, t, _, _] = safe_layout(&window);
        let mut next = node.clone();
        next.left = px(l + 14.);
        next.top = px(t + vitals::TOP + 28.);
        node.set_if_neq(next);
        let value = if metrics.enabled
            && !state.menu
            && !state.paused
            && state.focused
            && state.cave.outcome == Outcome::Playing
        {
            metrics.line.clone()
        } else {
            String::new()
        };
        if text.0 != value {
            text.0 = value;
        }
    }
    let now_insets = safe_layout(&window);
    if *last_insets != now_insets {
        *last_insets = now_insets;
        state.dirty = true;
    }
    let compact = window.width() < 1000.;
    let short = window.height() < 520.;
    if !state.dirty {
        return;
    }
    state.dirty = false;
    for e in &roots {
        commands.entity(e).despawn();
    }
    let [l, t, r, b] = safe_layout(&window);
    if expedition73::panel(&mut commands, &font.0, &state, &book, &window, touch_ui.0) {
        return;
    }
    if state.chart {
        chart_panel(&mut commands, &font.0, &state, short, [l, t, r, b]);
        return;
    }
    if state.menu || state.paused || state.cave.outcome != Outcome::Playing {
        commands.spawn((MenuRoot,GlobalZIndex(20),Node{position_type:PositionType::Absolute,width:percent(100),height:percent(100),align_items:AlignItems::Center,justify_content:JustifyContent::FlexEnd,padding:UiRect{left:px(l+12.),right:px(r+12.),top:px(t+10.),bottom:px(b+10.)},..default()},BackgroundColor(Color::srgba(0.018,0.035,0.052,0.55)))).with_children(|root|{
            root.spawn((ModalPanel,Node{width:percent(if state.editor || state.cave.outcome!=Outcome::Playing {if compact {86.}else{66.}}else if compact {48.}else{36.}),max_width:px(if state.editor || state.cave.outcome!=Outcome::Playing {900.}else{480.}),padding:UiRect::all(px(if short {12.} else {22.})),row_gap:px(if short {4.} else {10.}),flex_direction:FlexDirection::Column,border:UiRect::all(px(2)),..default()},BackgroundColor(Color::srgb(0.07,0.12,0.15)),BorderColor::all(Color::srgb(0.45,0.55,0.46)))).with_children(|panel|{
                let title=if state.trading {"ЖЕЗЛЫ · СРАВНЕНИЕ И ЗАМЕНА"} else if state.menu {"ПЕПЕЛЬНАЯ ГЛУБИНА"} else if state.editor {if state.cave.can_edit() {"ВЕРСТАК · ПОСЛЕДОВАТЕЛЬНЫЕ РУНЫ"} else {"ОСМОТР ЖЕЗЛА"}} else if state.paused {"ПАУЗА"} else if state.cave.outcome==Outcome::Escaped {"ВРАТА ОТКРЫТЫ"} else {"ГЛУБИНА ЗАБРАЛА ТЕБЯ"};
                panel.spawn(text(title,&font.0,if short {17.} else {22.}));
                if state.editor && state.trading {
                    trade_panel(panel,&font.0,&state,short);
                } else if state.editor {
                    workshop_panel72(panel,&font.0,&state,short);
                } else if state.menu {
                    panel.spawn(text("0.77 / ПОСЛЕДНЯЯ СМЕНА\n\nПортал вниз стоит на дне карты и открыт сразу.\nСпускайся глубже без сборов.\n\nТайники хранят жезлы и золото.\nУбежища дают передышку и выбор.\n\nРастения растут в почве.\nДеревья можно срубить и поджечь.\n\nЗабег пока не сохраняется.",&font.0,if short {11.}else{14.}));
                    button(panel,&font.0,"СПУСТИТЬСЯ / ENTER",Action::Start);
                } else if state.paused {
                    panel.spawn(text("МИР ОСТАНОВЛЕН · ФИТИЛИ НА ПАУЗЕ",&font.0,if short{10.}else{13.}));
                    panel.spawn(text(expedition73::lesson(&state.cave),&font.0,if short{10.}else{12.}));
                    for pair in [
                        [("ПРОДОЛЖИТЬ",Action::Resume),("ЖЕЗЛЫ / РУНЫ",Action::Workshop)],
                        [("ЛЕТОПИСЬ",Action::Book(expedition73::Page::Journal)),("НОВЫЙ МИР",Action::Book(expedition73::Page::Seeds))],
                        [("ПОВТОР SEED",Action::Book(expedition73::Page::Retry)),("ГЛАВНОЕ МЕНЮ",Action::Home)],
                    ] {panel.spawn(Node{column_gap:px(5),..default()}).with_children(|row|{for (label,action) in pair {small_button(row,&font.0,label,action);}});}
                    small_button(panel,&font.0,if metrics.enabled{"МЕТРИКИ: ВКЛ"}else{"МЕТРИКИ: ВЫКЛ"},Action::Metrics);
                } else {
                    panel.spawn(text(&format!("ПЕЧАТИ {}/3 · ЗОЛОТО {}\n{}\nR — новый мир. Тот же seed — отдельной кнопкой.",state.cave.relics.iter().filter(|v|**v).count(),state.cave.gold,if state.cave.outcome==Outcome::Dead {state.cave.last_damage} else {"Портал на дне ведёт глубже. Снаряжение, золото и здоровье сохранятся."}),&font.0,if short {12.} else {15.}));
                    panel.spawn(text(&state.cave.journey.summary(),&font.0,if short{9.}else{12.}));
                    panel.spawn(text(expedition73::lesson(&state.cave),&font.0,if short{9.}else{12.}));
                    if state.cave.outcome==Outcome::Escaped || state.cave.deep_gate_open() {panel.spawn(Node{column_gap:px(6),..default()}).with_children(|row|{small_button(row,&font.0,"ГЛУБЖЕ / ENTER",Action::Descend);small_button(row,&font.0,"ВЕРНУТЬСЯ С ЖУРНАЛОМ",Action::Home);});}
                    panel.spawn(Node{column_gap:px(6),..default()}).with_children(|row|{small_button(row,&font.0,"ЛЕТОПИСЬ",Action::Book(expedition73::Page::Journal));small_button(row,&font.0,"НОВЫЙ МИР",Action::Restart);small_button(row,&font.0,"ПОВТОР SEED",Action::Retry);});
                }
            });
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restart_clears_pause_editor_and_buffered_jump() {
        let mut r = Run {
            cave: Cave::new(41),
            acc: 0.3,
            cam: V2::new(700., 220.),
            menu: false,
            paused: true,
            dirty: false,
            focused: true,
            wand: 2,
            flask_mode: cave::flask::Action::None,
            seed: 41,
            layout: Vec2::ZERO,
            pending_jump: true,
            block_pointer: false,
            editor: true,
            trading: false,
            chart: true,
            previous_pos: V2::ZERO,
        };
        r.cave.hp = 5.;
        r.restart();
        assert!(!r.paused && !r.editor && !r.pending_jump && !r.chart);
        assert_ne!(r.seed, 41);
        let seed = r.seed;
        let pos = r.cave.world.spawn;
        r.retry();
        assert_eq!(r.seed, seed);
        assert_eq!(r.cave.world.spawn, pos);
        assert!(r.block_pointer && r.dirty);
        assert_eq!(r.wand, 0);
        assert_eq!(r.cave.hp, 100.);
        assert_eq!(r.acc, 0.);
        assert_eq!(r.previous_pos, r.cave.pos);
        r.previous_pos = V2::new(100., 100.);
        r.cave.pos = V2::new(102., 104.);
        r.acc = clock::STEP * 0.5;
        assert_eq!(visual_position(&r), V2::new(101., 102.));
        r.paused = true;
        assert_eq!(visual_position(&r), r.cave.pos);
    }
    #[test]
    fn authored_environment_contracts() {
        let b = include_bytes!("../../../assets/cave/vault33.rgb");
        assert_eq!(b.len(), 896 * 384 * 3);
        assert!(b.iter().all(|v| *v < 100));
        let tiles = include_bytes!("../../../assets/cave/stone36.idx");
        assert_eq!(tiles.len(), 8 * 16 * 16);
        assert!(tiles.iter().all(|v| *v < 5));
        let h = include_bytes!("../../../assets/cave/hero52.rgba");
        assert_ne!(&h[..1536], &h[12 * 1536..13 * 1536]);
        let airborne = h[12 * 1536..]
            .chunks_exact(1536)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(airborne.len(), 6);
    }
    #[test]
    fn integer_cover_fill() {
        let (s, p) = fit(1536., 864.);
        assert_eq!(s, 4.);
        assert_eq!(p, Vec2::ZERO);
    }
    #[test]
    fn wide_aspect_covers_without_bars() {
        let (s, p) = fit(1840., 864.);
        assert_eq!(s, 1840. / 384.);
        assert_eq!(p.x, 0.);
        assert!(p.y < 0.);
        let (_, q) = fit(1080., 2400.);
        assert_eq!(q.y, 0.);
        assert!(q.x < 0.);
        let (s2, p2) = fit(1280., 600.);
        assert_eq!(s2, 1280. / 384.);
        assert_eq!(p2.x, 0.);
        assert!(p2.y < 0.);
    }
    #[test]
    fn embedded_sprite_sizes() {
        assert_eq!(
            include_bytes!("../../../assets/cave/hero52.rgba").len(),
            18 * 16 * 24 * 4
        );
        assert_eq!(
            include_bytes!("../../../assets/cave/foes41.rgba").len(),
            3 * 18 * 16 * 16 * 4
        );
    }
    #[test]
    fn biome_assets_are_distinct_bounded_and_keep_transparent_space() {
        let rock = include_bytes!("../../../assets/cave/stone48.idx");
        let soil = include_bytes!("../../../assets/cave/soil48.idx");
        assert_eq!(rock.len(), 3 * 16 * 1024);
        assert_eq!(soil.len(), rock.len());
        assert!(rock.iter().chain(soil.iter()).all(|i| *i < 5));
        assert_ne!(rock, soil);
        for b in 0..3 {
            for other in b + 1..3 {
                assert_ne!(
                    &rock[b * 16384..(b + 1) * 16384],
                    &rock[other * 16384..(other + 1) * 16384]
                );
            }
        }
        let enemies = include_bytes!("../../../assets/cave/foes41.rgba");
        for b in 0..3 {
            for f in 0..18 {
                let frame = &enemies[(b * 18 + f) * 1024..(b * 18 + f + 1) * 1024];
                let visible = frame.chunks_exact(4).filter(|p| p[3] != 0).count();
                assert!((15..230).contains(&visible));
            }
        }
    }
    #[test]
    fn expanded_view_is_inside_active_material_window_even_near_borders() {
        for x in [6., 55., 192., 448., 704., 850., 890.] {
            for y in [6., 55., 108., 500., 1044., 1146.] {
                for aim in [-1., 0., 1.] {
                    let p = V2::new(x, y);
                    let cam = V2::new(
                        (x + aim * 20.).clamp(HALF_W, cave::W as f32 - HALF_W),
                        (y - 10.).clamp(HALF_H, cave::H as f32 - HALF_H),
                    );
                    let (x0, x1, y0, y1) = cave::Field::active_bounds(p);
                    assert!((cam.x - HALF_W).max(3.) >= x0 as f32);
                    assert!((cam.x + HALF_W).min(cave::W as f32 - 4.) <= x1 as f32);
                    assert!((cam.y - HALF_H).max(3.) >= y0 as f32);
                    assert!((cam.y + HALF_H).min(cave::H as f32 - 4.) <= y1 as f32);
                }
            }
        }
    }
    #[test]
    fn palettes_have_ordered_value_ramps_and_bounded_cached_memory() {
        for m in [
            Matter::Rock,
            Matter::Soil,
            Matter::Water,
            Matter::Oil,
            Matter::Wood,
            Matter::Crystal,
            Matter::Sand,
            Matter::Fire,
            Matter::Steam,
            Matter::Smoke,
            Matter::Bedrock,
        ] {
            let values =
                palette(m).map(|c| c[0] as u32 * 2126 + c[1] as u32 * 7152 + c[2] as u32 * 722);
            assert!(values.windows(2).all(|w| w[1] > w[0]), "{m:?}");
        }
        let cache = DrawCache::default();
        assert_eq!(cache.shades.len(), 3 * 18 * 5 * 32);
        assert!(cache.owned_bytes() < 2_000_000);
    }
    #[test]
    fn palette_entries_are_not_pure_white() {
        for m in [Matter::Rock, Matter::Wood, Matter::Water, Matter::Crystal] {
            for c in palette(m) {
                assert!(c.iter().all(|v| *v < 255));
            }
        }
    }
}

#[cfg(test)]
#[path = "cavern_perf_tests.rs"]
mod perf_tests;

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn ui_audit(
    query: Query<(&Action, &ComputedNode, &UiGlobalTransform)>,
    window: Single<&Window, With<PrimaryWindow>>,
    hud: Query<(&ComputedNode, &UiGlobalTransform), With<Hud>>,
    meters: Query<(&ComputedNode, &UiGlobalTransform), With<vitals::MeterRoot>>,
    mut last: Local<String>,
) {
    if std::env::var_os("EMBERFIELD_UI_AUDIT").is_none() {
        return;
    }
    let mut nodes:Vec<_>=query.iter().map(|(action,node,tr)|{
        let center=tr.translation;let half=node.size()*0.5;
        serde_json::json!({"action":format!("{action:?}"),"x":center.x.round(),"y":center.y.round(),"w":node.size().x.round(),"h":node.size().y.round(),"inside":center.x-half.x>=-1.&&center.y-half.y>=-1.&&center.x+half.x<=window.physical_width() as f32+1.&&center.y+half.y<=window.physical_height() as f32+1.})
    }).collect();
    nodes.sort_by_key(|v| v["action"].as_str().unwrap_or("").to_owned());
    let hud_bottom = hud
        .iter()
        .map(|(n, t)| t.translation.y + n.size().y * 0.5)
        .fold(0., f32::max);
    let meter_top = meters
        .iter()
        .map(|(n, t)| t.translation.y - n.size().y * 0.5)
        .fold(f32::INFINITY, f32::min);
    let data=serde_json::json!({"width":window.physical_width(),"height":window.physical_height(),"nodes":nodes,"hud_bottom":hud_bottom,"meter_top":meter_top}).to_string();
    if *last != data {
        eprintln!("UI_LAYOUT_AUDIT {data}");
        *last = data;
    }
}

#[cfg(all(debug_assertions, not(target_os = "android")))]
#[allow(clippy::too_many_arguments)]
fn touch_replay(
    state: Res<Run>,
    time: Res<Time>,
    window: Single<(Entity, &Window), With<PrimaryWindow>>,
    button_positions: Query<(&Action, &UiGlobalTransform)>,
    sticks: Res<TwinSticks>,
    mut messages: MessageWriter<TouchInput>,
    mut timer: Local<f32>,
    mut stage: Local<usize>,
    mut logged: Local<u32>,
) {
    if std::env::var_os("EMBERFIELD_TOUCH_REPLAY").is_none() || state.menu || state.paused {
        return;
    }
    *timer += time.delta_secs();
    let (window_entity, window_ref) = *window;
    let wand_button = button_positions
        .iter()
        .find_map(|(a, tr)| {
            if matches!(a, Action::Wand(1)) {
                Some(tr.translation / window_ref.scale_factor())
            } else {
                None
            }
        })
        .unwrap_or(Vec2::ZERO);
    let r = sticks.layout.radius;
    let [left, right] = sticks.layout.centers;
    let events = [
        (0.3, 17, bevy::input::touch::TouchPhase::Started, left),
        (0.3, 91, bevy::input::touch::TouchPhase::Started, right),
        (
            0.5,
            17,
            bevy::input::touch::TouchPhase::Moved,
            left + Vec2::new(0.6, -0.8) * r,
        ),
        (
            0.5,
            91,
            bevy::input::touch::TouchPhase::Moved,
            right + Vec2::new(0.9, -0.35) * r,
        ),
        (
            2.0,
            333,
            bevy::input::touch::TouchPhase::Started,
            wand_button,
        ),
        (
            2.25,
            333,
            bevy::input::touch::TouchPhase::Ended,
            wand_button,
        ),
        (
            3.4,
            91,
            bevy::input::touch::TouchPhase::Moved,
            right + Vec2::new(0.8, 0.6) * r,
        ),
        (5.3, 91, bevy::input::touch::TouchPhase::Ended, right),
        (6.0, 17, bevy::input::touch::TouchPhase::Canceled, left),
    ];
    while *stage < events.len() && *timer >= events[*stage].0 {
        let (_, id, phase, position) = events[*stage];
        messages.write(TouchInput {
            window: window_entity,
            force: None,
            id,
            phase,
            position,
        });
        *stage += 1;
    }
    let tenth = (*timer * 5.) as u32;
    if tenth != *logged && *timer < 7.0 {
        *logged = tenth;
        eprintln!(
            "TOUCH_REPLAY_SAMPLE t={:.2} left={} right={} dx={:.2} dy={:.2} ax={:.2} ay={:.2} shots={} fuel={:.1} wand={}",
            *timer,
            sticks.owned(0),
            sticks.owned(1),
            sticks.displacement[0].x,
            sticks.displacement[0].y,
            state.cave.aim.x,
            state.cave.aim.y,
            state.cave.shots.len(),
            state.cave.fuel,
            state.wand
        );
    }
}

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn combat_audit(state: Res<Run>, mut last: Local<u32>) {
    if std::env::var("EMBERFIELD_COMBAT_INSPECT").is_err() || state.cave.tick == *last {
        return;
    }
    let g = &state.cave;
    *last = g.tick;
    eprintln!(
        "COMBAT_AUDIT tick={} hp={:.0} mana={:.1} foes={} foehp={:.0} warning={:.2} cues={:?}",
        g.tick,
        g.hp,
        g.mana,
        g.foes.len(),
        g.foes.first().map_or(0., |f| f.hp),
        g.foes.first().map_or(0., |f| f.warning),
        g.feedback.cues.iter().map(|c| c.kind).collect::<Vec<_>>()
    );
}

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn material_audit(state: Res<Run>, mut last: Local<u32>) {
    if std::env::var("EMBERFIELD_MATERIAL_LAB").is_err() || state.cave.tick == *last {
        return;
    }
    let g = &state.cave;
    *last = g.tick;
    if !g.tick.is_multiple_of(15) && g.tick != 1 {
        return;
    }
    let mut counts = [0usize; 12];
    let mut hot = 0;
    for y in 40..270 {
        for x in 260..650 {
            let m = g.field.get(x, y);
            counts[m as usize] += 1;
            if g.field.hot(x, y) {
                hot += 1;
            }
        }
    }
    eprintln!(
        "MATERIAL_AUDIT tick={} water={} steam={} oil={} sand={} wood={} hot={}",
        g.tick,
        counts[Matter::Water as usize],
        counts[Matter::Steam as usize],
        counts[Matter::Oil as usize],
        counts[Matter::Sand as usize],
        counts[Matter::Wood as usize],
        hot
    );
}

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn blast_audit(state: Res<Run>, mut last: Local<u32>) {
    if std::env::var("EMBERFIELD_BLAST_LAB").is_err() || *last == state.cave.tick {
        return;
    }
    let g = &state.cave;
    *last = g.tick;
    let cues = g
        .feedback
        .cues
        .iter()
        .filter(|c| c.kind == CueKind::Blast)
        .count();
    let left_heat = g.field.heat_at(356, 152);
    let right_heat = g.field.heat_at(504, 152);
    eprintln!(
        "BLAST_AUDIT tick={} shots={} cues={} hp={} shield={:?} rock={:?} leftheat={} rightheat={}",
        g.tick,
        g.shots.len(),
        cues,
        g.hp,
        g.field.get(348, 155),
        g.field.get(496, 155),
        left_heat,
        right_heat
    );
}

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn frame_delay_audit(mut settings: Local<Option<u64>>) {
    let ms = *settings.get_or_insert_with(|| {
        std::env::var("EMBERFIELD_FRAME_DELAY_MS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0)
            .min(250)
    });
    if ms > 0 {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
}

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn wand_audit(state: Res<Run>, mut last: Local<String>) {
    if std::env::var("EMBERFIELD_WAND_LAB").is_err() {
        return;
    }
    let g = &state.cave;
    let w = &g.wands[state.wand];
    let p = w.preview_available();
    let line=serde_json::json!({"wand":state.wand,"cursor":w.cursor,"mana":w.mana,"deck":w.deck.map(|r|r.name()),"cast_wait":w.cast_wait,"recharge_wait":w.recharge_wait,"next_cost":p.cost,"accepted_mask":p.accepted_mask,"skipped":&p.skipped[..p.reads],"plan_count":p.count,"tick":g.tick,"slots":&p.slots[..p.reads],"wrapped":p.wrapped,"kinds":g.shots.iter().map(|s|s.kind).collect::<Vec<_>>(),"damage":g.shots.iter().map(|s|s.damage).collect::<Vec<_>>(),"speeds":g.shots.iter().map(|s|s.vel.length()).collect::<Vec<_>>()}).to_string();
    if *last != line {
        eprintln!("WAND_AUDIT {line}");
        *last = line;
    }
}

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn enemy_audit(state: Res<Run>, mut last: Local<u32>) {
    if std::env::var("EMBERFIELD_ENEMY_LAB").is_err() || state.cave.tick == *last {
        return;
    }
    *last = state.cave.tick;
    let g = &state.cave;
    if let Some(f) = g.foes.first() {
        eprintln!(
            "ENEMY_AUDIT tick={} kind={} x={:.2} y={:.2} warning={:.3} hp={:.0} hostile={} hero_hp={:.0}",
            g.tick,
            f.kind,
            f.pos.x,
            f.pos.y,
            f.warning,
            f.hp,
            g.shots.iter().filter(|s| s.hostile).count(),
            g.hp
        );
    }
}

#[cfg(test)]
#[path = "cavern_depth_tests.rs"]
mod depth_tests;

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn flora_audit(state: Res<Run>, mut last: Local<u32>) {
    if std::env::var("EMBERFIELD_FLORA_LAB").is_err()
        || state.cave.tick == *last
        || !state.cave.tick.is_multiple_of(3)
    {
        return;
    }
    *last = state.cave.tick;
    let g = &state.cave;
    let plants:Vec<_>=g.flora.plants.iter().take(6).map(|p|serde_json::json!({"species":format!("{:?}",p.species),"alive":p.alive,"bend":p.bend,"growth":p.growth,"heat":p.heat,"height":p.height})).collect();
    eprintln!(
        "FLORA_AUDIT {}",
        serde_json::json!({"tick":g.tick,"hero":[g.pos.x,g.pos.y],"plants":plants,"branches":g.flora.branches.len(),"wood":g.field.cells.iter().filter(|c|c.mat==Matter::Wood).count(),"shots":g.shots.len()})
    );
}

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn physics_audit48(state: Res<Run>, mut last: Local<u32>) {
    let walking = std::env::var("EMBERFIELD_WALK_LAB").is_ok();
    let bodies = std::env::var("EMBERFIELD_BODY_LAB").is_ok();
    if (!walking && !bodies) || state.cave.tick == *last || !state.cave.tick.is_multiple_of(3) {
        return;
    }
    *last = state.cave.tick;
    let g = &state.cave;
    let props:Vec<_>=g.flora.branches.iter().map(|b|serde_json::json!({"kind":format!("{:?}",b.kind),"x":b.pos.x,"y":b.pos.y,"angle":b.angle,"speed":b.vel.length(),"rest":b.rest})).collect();
    let intact = g
        .flora
        .remnants
        .iter()
        .flat_map(|r| r.bones.iter())
        .filter(|b| !b.loose)
        .count();
    eprintln!(
        "PHYSICS_AUDIT48 {}",
        serde_json::json!({"tick":g.tick,"hero":[g.pos.x,g.pos.y],"fuel":g.fuel,"blocked":g.blocked(g.pos),"grounded":g.grounded,"bodies":props,"intact_bones":intact,"shots":g.shots.len()})
    );
}

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn sediment_audit50(state: Res<Run>, mut last: Local<u32>) {
    if std::env::var("EMBERFIELD_SEDIMENT_LAB").is_err()
        || state.cave.tick == *last
        || !state.cave.tick.is_multiple_of(3)
    {
        return;
    }
    *last = state.cave.tick;
    let g = &state.cave;
    let region = |x0: i32, x1: i32, y0: i32, y1: i32, m: Matter| -> usize {
        (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .filter(|(x, y)| g.field.get(*x, *y) == m)
            .count()
    };
    eprintln!(
        "SEDIMENT_AUDIT50 {}",
        serde_json::json!({"tick":g.tick,"sand":g.field.cells.iter().filter(|c|c.mat==Matter::Sand).count(),"soil":g.field.cells.iter().filter(|c|c.mat==Matter::Soil).count(),"water":g.field.cells.iter().filter(|c|c.mat==Matter::Water).count(),"left_upper_sand":region(38,114,30,95,Matter::Sand),"membrane_soil":region(140,190,85,87,Matter::Soil),"supported_upper_sand":region(248,315,63,92,Matter::Sand),"left_underwater_sand":region(37,114,135,155,Matter::Sand)})
    );
}

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn surface_audit54(state: Res<Run>, mut last: Local<u32>) {
    let g = &state.cave;
    if std::env::var_os("EMBERFIELD_SURFACE_AUDIT54").is_none()
        || *last == g.tick
        || !g.tick.is_multiple_of(3)
    {
        return;
    }
    *last = g.tick;
    eprintln!(
        "SURFACE_AUDIT54 {}",
        serde_json::json!({"tick":g.tick,"hero":[g.pos.x,g.pos.y],"fuel":g.fuel,"shots":g.shots.len(),"mana":g.mana,"hp":g.hp,"blocked":g.blocked(g.pos),"grounded":g.grounded,"depth":g.depth,"dimensions":[cave::W,cave::H],"rooms":g.world.rooms.len(),"entry":g.world.rooms[g.world.start_room].center.x})
    );
}

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn flask_audit59(state: Res<Run>, mut last: Local<u32>) {
    if std::env::var_os("EMBERFIELD_FLASK_AUDIT59").is_none() || state.cave.tick == *last {
        return;
    }
    *last = state.cave.tick;
    let mut j = flask_lab59::sample(&state.cave);
    j["mode"] = serde_json::json!(format!("{:?}", state.flask_mode));
    eprintln!("FLASK_AUDIT59 {j}");
}

fn flask_hud_text(flask: &cave::flask::Flask, mode: cave::flask::Action) -> String {
    format!(
        "{} · СЛИВ {}\n{}",
        flask.label(),
        flask.outlet.name(),
        match mode {
            cave::flask::Action::None => "G:набор / F:лить / B:сосуд",
            cave::flask::Action::Douse if flask.report == cave::flask::Report::Idle =>
                "Удерживайте действие · вода на себя",
            cave::flask::Action::Fill if flask.report == cave::flask::Report::Idle =>
                "Наведите горлышко в воду / масло",
            cave::flask::Action::Pour if flask.report == cave::flask::Report::Idle =>
                "Наведите в воздух · удерживайте",
            _ => flask.report.name(),
        }
    )
}
#[cfg(all(debug_assertions, not(target_os = "android")))]
#[allow(clippy::too_many_arguments)]
fn flask_touch_replay59(
    state: Res<Run>,
    time: Res<Time>,
    window: Single<(Entity, &Window), With<PrimaryWindow>>,
    positions: Query<(&Action, &UiGlobalTransform)>,
    sticks: Res<TwinSticks>,
    mut messages: MessageWriter<TouchInput>,
    mut timer: Local<f32>,
    mut stage: Local<usize>,
) {
    if std::env::var_os("EMBERFIELD_FLASK_TOUCH59").is_none() || state.menu || state.paused {
        return;
    }
    *timer += time.delta_secs();
    let (we, w) = *window;
    let button = |mode| {
        positions
            .iter()
            .find_map(|(a, tr)| {
                if matches!(a,Action::Flask(m)if *m==mode) {
                    Some(tr.translation / w.scale_factor())
                } else {
                    None
                }
            })
            .unwrap_or(Vec2::ZERO)
    };
    let fill = button(cave::flask::Action::Fill);
    let pour = button(cave::flask::Action::Pour);
    let right = sticks.layout.centers[1];
    let r = sticks.layout.radius;
    use bevy::input::touch::TouchPhase::{Canceled, Ended, Moved, Started};
    let events = [
        (0.2, 333, Started, fill),
        (0.35, 333, Ended, fill),
        (0.7, 91, Started, right),
        (0.9, 91, Moved, right + Vec2::new(1., 0.) * r),
        (2.6, 91, Ended, right),
        (3.4, 333, Started, pour),
        (3.55, 333, Ended, pour),
        (3.9, 97, Started, right),
        (4.1, 97, Moved, right + Vec2::new(0., -1.) * r),
        (6.2, 97, Canceled, right),
    ];
    while *stage < events.len() && *timer >= events[*stage].0 {
        let (_, id, phase, position) = events[*stage];
        messages.write(TouchInput {
            window: we,
            force: None,
            id,
            phase,
            position,
        });
        eprintln!(
            "FLASK_TOUCH59_EVENT t={:.3} stage={} phase={:?}",
            *timer, *stage, phase
        );
        *stage += 1;
    }
}

#[cfg(all(debug_assertions, not(target_os = "android")))]
fn combat_audit60(state: Res<Run>, mut last: Local<u32>) {
    if std::env::var_os("EMBERFIELD_COMBAT_LAB60").is_none() || state.cave.tick == *last {
        return;
    }
    *last = state.cave.tick;
    eprintln!("COMBAT_AUDIT60 {}", combat_lab60::sample(&state.cave));
}

#[cfg(test)]
#[allow(dead_code)]
#[path = "light71_reference70.rs"]
mod light71_reference70;

#[cfg(test)]
#[path = "cavern_style76_tests.rs"]
mod style76_tests;

#[cfg(test)]
#[path = "cavern_contract77_tests.rs"]
mod contract77_tests;

#[path = "cavern_effects77.rs"]
mod effects77;

#[cfg(test)]
#[path = "cavern_object77_bench.rs"]
mod object77_bench;
