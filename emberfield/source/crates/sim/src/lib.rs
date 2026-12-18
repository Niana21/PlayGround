pub mod arsenal;
pub mod builds;
pub mod cartography;
pub mod cave;
pub mod cave_loot;
pub mod cave_wand;
pub mod progression;
pub mod remains;
pub mod stage;
pub mod supplies;
pub mod treasure_cache;
pub mod vows;
pub fn is_boss(kind: usize) -> bool {
    matches!(kind, 3 | 16 | 17 | 34..=38)
}
use arsenal::{ArcFlash, Hero, Loot, LootKind, Zone};
pub mod combat_stats;
pub mod content;
use combat_stats::{CombatStats, DamageSource};
pub mod director;
pub mod i18n;
pub mod intent;
pub mod math;
pub mod navigation;
mod navigation_fallback;
pub mod save;
pub mod spatial;
pub mod weapon_timing;
pub mod world;
pub use content::Balance;
pub use math::V2;
use math::segment_distance_sq;
use spatial::Grid;
use world::Biome;

pub const DT: f32 = 1.0 / 30.0;
pub const MAX_GEMS: usize = 600;
pub const MAX_BOLTS: usize = 256;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Running,
    Choosing,
    Lost,
    Won,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Upgrade {
    Damage,
    Haste,
    Vitality,
    Speed,
    Magnet,
    Orbit,
    Nova,
    Multishot,
    Lightning,
    Flame,
    Armor,
    Regen,
    Frost,
    Critical,
    Mend,
    Salvage,
}
impl Upgrade {
    pub const ALL: [Self; 14] = [
        Self::Damage,
        Self::Haste,
        Self::Vitality,
        Self::Speed,
        Self::Magnet,
        Self::Orbit,
        Self::Nova,
        Self::Multishot,
        Self::Lightning,
        Self::Flame,
        Self::Armor,
        Self::Regen,
        Self::Frost,
        Self::Critical,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Damage => "SERRATED EMBER",
            Self::Haste => "QUICKENING",
            Self::Vitality => "SECOND HEART",
            Self::Speed => "GHOST STEP",
            Self::Magnet => "SOUL MAGNET",
            Self::Orbit => "ORBITAL BLADES",
            Self::Nova => "CINDER NOVA",
            Self::Multishot => "SPLIT SHOT",
            Self::Lightning => "CHAIN LIGHTNING",
            Self::Flame => "WITCHFIRE",
            Self::Armor => "OBSIDIAN SKIN",
            Self::Regen => "LIVING BLOOD",
            Self::Frost => "GLACIAL HALO",
            Self::Critical => "FATE NEEDLE",
            Self::Mend => "MEND",
            Self::Salvage => "EMBER CACHE",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Damage => "+20% damage to all weapons",
            Self::Haste => "Fire bolts 15% faster",
            Self::Vitality => "+25 max health, restore 40",
            Self::Speed => "+12% movement speed",
            Self::Magnet => "+35 pickup radius",
            Self::Orbit => "Unlock / strengthen orbiting blades",
            Self::Nova => "Unlock / strengthen a periodic blast",
            Self::Multishot => "+1 bolt per volley (max 5)",
            Self::Lightning => "Unlock / strengthen chaining lightning",
            Self::Flame => "Unlock / strengthen lingering witchfire",
            Self::Armor => "+2 armor (max 12)",
            Self::Regen => "+0.5 health per second (max 2.5)",
            Self::Frost => "Unlock / strengthen a slowing ice halo",
            Self::Critical => "+5% critical chance (max 30%)",
            Self::Mend => "Restore 30 health",
            Self::Salvage => "+3 embers on finishing this run",
        }
    }
}
#[derive(Clone, Debug)]
pub struct Player {
    pub pos: V2,
    pub prev: V2,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub damage: f32,
    pub haste: f32,
    pub magnet: f32,
    pub orbit: u32,
    pub nova: u32,
    pub shots: u32,
    pub invuln: f32,
    /// Run-only presentation clock: only actual HP loss starts this, never dash/forge immunity.
    pub hurt_left: f32,
    pub lightning: u32,
    pub flame: u32,
    pub armor: f32,
    pub regen: f32,
    pub attack_flash: f32,
    pub frost: u32,
    pub critical: f32,
    pub dash_cd: f32,
    pub dash_left: f32,
    pub heading: V2,
}
impl Player {
    /// Presentation-only clip: later projectiles do not restart an unfinished strike.
    pub(crate) fn trigger_attack_pose(&mut self) {
        if self.attack_flash <= 0.0 {
            self.attack_flash = 0.22;
        }
    }
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub id: u64,
    pub kind: usize,
    pub pos: V2,
    pub prev: V2,
    pub hp: f32,
    pub radius: f32,
    pub speed: f32,
    pub damage: f32,
    pub xp: u32,
    pub ring_cd: f32,
    pub flash: f32,
    pub max_hp: f32,
    pub attack_clock: f32,
    pub windup: f32,
    /// Fixed-step release pose, set only when an ability actually resolves.
    pub action_left: f32,
    pub dash_dir: V2,
    pub dash_left: f32,
    pub elite: bool,
    pub chill: f32,
    pub target: V2,
}
#[derive(Clone, Debug)]
pub struct Bolt {
    pub id: u64,
    pub pos: V2,
    pub prev: V2,
    pub velocity: V2,
    pub damage: f32,
    pub ttl: f32,
}
#[derive(Clone, Debug)]
pub struct Hazard {
    pub id: u64,
    pub pos: V2,
    pub prev: V2,
    pub velocity: V2,
    pub damage: f32,
    pub ttl: f32,
}
#[derive(Clone, Debug)]
pub struct DamageNumber {
    pub id: u64,
    pub pos: V2,
    pub amount: f32,
    pub player: bool,
    pub critical: bool,
    pub age: f32,
}
#[derive(Clone, Debug)]
pub struct Gem {
    pub id: u64,
    pub pos: V2,
    pub value: u32,
    /// Interpolated rendering history; simulation remains fixed at30Hz.
    pub prev: V2,
    /// Once acquired by magnet or vacuum, pursuit persists if the hero moves.
    pub attracted: bool,
    pub attraction_time: f32,
}
#[derive(Clone, Debug)]
pub struct Flash {
    pub pos: V2,
    pub age: f32,
    pub radius: f32,
    pub nova: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Metrics {
    pub collision_checks: u64,
    pub spawned: u64,
    pub event_spawns: u64,
    pub distant_culls: u64,
    pub priority_returns: u64,
    pub damage_dealt: f32,
    pub critical_hits: u32,
    pub vow_healing: f32,
    pub vow_bursts: u32,
}
#[derive(Clone)]
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1_u32 << 24) as f32
    }
}

pub struct Game {
    pub balance: Balance,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub bolts: Vec<Bolt>,
    pub gems: Vec<Gem>,
    pub remains: Vec<remains::Remain>,
    pub flashes: Vec<Flash>,
    pub phase: Phase,
    pub ticks: u64,
    pub elapsed: f32,
    pub kills: u32,
    pub level: u32,
    pub xp: u32,
    pub choices: Vec<Upgrade>,
    pub metrics: Metrics,
    pub combat_stats: CombatStats,
    pub biome: Biome,
    pub view_half: V2,
    pub supplies: Vec<(i32, i32)>,
    pub supply_pulse: f32,
    pub seed: u64,
    pub hazards: Vec<Hazard>,
    pub numbers: Vec<DamageNumber>,
    pub hero: Hero,
    pub zones: Vec<Zone>,
    pub arcs: Vec<ArcFlash>,
    pub loot: Vec<Loot>,
    // Fixed32slots: run-only surplus, keyed by live physical chest IDs.
    chest_surplus: treasure_cache::Surplus,
    pub rerolls: u32,
    pub banishes: u32,
    pub banned: Vec<Upgrade>,
    pub treasures: u32,
    pub passive_ranks: [u8; 14],
    pub evolutions: [bool; 6],
    /// Run-only planning preference; never serialized into the profile.
    pub planned_evolution: Option<builds::Evolution>,
    vows: [Option<vows::Vow>; 2],
    vows_locked: bool,
    still_charge: f32,
    travel_charge: f32,
    pending_vanguard: bool,
    pub run_embers: u64,
    pub skips: u32,
    pub treasure_pulse: f32,
    /// All rewards from the most recent pickup batch (at most32chests x5rewards).
    pub last_treasure: Vec<builds::ChestReward>,
    pub last_treasure_chests: u32,
    pub shrines: Vec<(i32, i32)>,
    hero_selected: bool,
    meta_applied: bool,
    result_claimed: bool,
    pub frost_pulse: f32,
    pub time_stop: f32,
    pub bomb_pulse: f32,
    frost_clock: f32,
    lightning_clock: f32,
    flame_clock: f32,
    elite_clock: f32,
    summons: Vec<V2>,
    geometry: world::Geometry,
    navigation: navigation::Field,
    death_buffer: Vec<(V2, u32, f32, usize, bool)>,
    split_buffer: Vec<V2>,
    rng: Rng,
    grid: Grid,
    scratch: Vec<usize>,
    next_id: u64,
    director: director::State,
    shot_clock: f32,
    nova_clock: f32,
    boss_spawned: bool,
}
impl Game {
    pub fn new(seed: u64, balance: Balance) -> Self {
        let p = Player {
            pos: V2::ZERO,
            prev: V2::ZERO,
            hp: balance.player_hp,
            max_hp: balance.player_hp,
            speed: balance.player_speed,
            damage: 1.0,
            haste: 1.0,
            magnet: 48.0,
            orbit: 0,
            nova: 0,
            shots: 1,
            invuln: 0.0,
            hurt_left: 0.0,
            lightning: 0,
            flame: 0,
            armor: 0.0,
            regen: 0.0,
            attack_flash: 0.0,
            frost: 0,
            critical: 0.0,
            dash_cd: 0.0,
            dash_left: 0.0,
            heading: V2::new(1.0, 0.0),
        };
        Self {
            balance,
            player: p,
            enemies: Vec::with_capacity(1024),
            bolts: Vec::with_capacity(MAX_BOLTS),
            gems: Vec::with_capacity(MAX_GEMS),
            remains: Vec::with_capacity(remains::MAX_REMAINS),
            flashes: Vec::with_capacity(96),
            phase: Phase::Running,
            ticks: 0,
            elapsed: 0.0,
            kills: 0,
            level: 1,
            xp: 0,
            choices: Vec::new(),
            metrics: Metrics::default(),
            combat_stats: CombatStats::default(),
            biome: Biome::Forest,
            view_half: V2::new(640.0, 360.0),
            supplies: Vec::with_capacity(supplies::MAX_SUPPLIES),
            supply_pulse: 0.0,
            seed,
            hazards: Vec::with_capacity(128),
            numbers: Vec::with_capacity(96),
            hero: Hero::default(),
            hero_selected: false,
            meta_applied: false,
            result_claimed: false,
            frost_pulse: 0.0,
            time_stop: 0.0,
            bomb_pulse: 0.0,
            frost_clock: 1.0,
            zones: Vec::with_capacity(12),
            arcs: Vec::with_capacity(32),
            loot: Vec::with_capacity(32),
            chest_surplus: [(0, 0); treasure_cache::MAX_GROUND_LOOT],
            rerolls: 3,
            banishes: 2,
            banned: Vec::with_capacity(2),
            treasures: 0,
            passive_ranks: [0; 14],
            evolutions: [false; 6],
            planned_evolution: None,
            vows: [None; 2],
            vows_locked: false,
            still_charge: 0.0,
            travel_charge: 0.0,
            pending_vanguard: false,
            run_embers: 0,
            skips: 2,
            treasure_pulse: 0.0,
            last_treasure: Vec::with_capacity(5),
            last_treasure_chests: 0,
            shrines: Vec::with_capacity(16),
            lightning_clock: 0.5,
            flame_clock: 1.0,
            elite_clock: 60.0,
            summons: Vec::with_capacity(32),
            geometry: world::Geometry::default(),
            navigation: navigation::Field::default(),
            death_buffer: Vec::with_capacity(64),
            split_buffer: Vec::with_capacity(32),
            rng: Rng(seed.max(1)),
            grid: Grid::default(),
            scratch: Vec::with_capacity(512),
            next_id: 1,
            director: director::State::default(),
            shot_clock: 0.0,
            nova_clock: 3.0,
            boss_spawned: false,
        }
    }
    pub fn in_biome(seed: u64, balance: Balance, biome: Biome) -> Self {
        let mut g = Self::new(seed, balance);
        g.biome = biome;
        g
    }
    fn id(&mut self) -> u64 {
        let n = self.next_id;
        self.next_id += 1;
        n
    }
    pub fn navigation_stats(&self) -> navigation::Stats {
        self.navigation.stats()
    }
    pub fn xp_needed(&self) -> u32 {
        6 + self.level * 5
    }
    pub fn spawn_enemy(&mut self, kind: usize, pos: V2) {
        self.spawn_enemy_scaled(kind, pos, 1.0);
    }
    fn spawn_enemy_scaled(&mut self, kind: usize, pos: V2, radius_scale: f32) {
        if kind >= self.balance.enemies.len()
            || !pos.finite()
            || self.enemies.len() >= self.balance.max_enemies
            || (!is_boss(kind)
                && !self.boss_spawned
                && self.enemies.len() >= self.balance.max_enemies.saturating_sub(1))
        {
            return;
        }
        let id = self.id();
        let d = &self.balance.enemies[kind];
        let radius = d.radius * radius_scale;
        let pos = world::resolve(self.seed, self.biome, pos, radius);
        let scale = 1.0 + self.elapsed / 180.0;
        self.enemies.push(Enemy {
            id,
            kind,
            pos,
            prev: pos,
            hp: d.hp * scale,
            radius,
            speed: d.speed,
            damage: d.damage,
            xp: d.xp,
            ring_cd: 0.0,
            flash: 0.0,
            max_hp: d.hp * scale,
            attack_clock: 1.2 + (id % 17) as f32 * 0.09,
            windup: 0.0,
            action_left: 0.0,
            dash_dir: V2::ZERO,
            dash_left: 0.0,
            elite: false,
            chill: 0.0,
            target: pos,
        });
        self.metrics.spawned += 1;
    }
    pub fn set_view_half(&mut self, half: V2) {
        if half.finite() {
            self.view_half = V2::new(half.x.clamp(320.0, 2048.0), half.y.clamp(180.0, 1440.0));
        }
    }
    fn spawn_edge(&mut self, kind: usize) {
        self.spawn_edge_scaled(kind, 1.0);
    }
    fn spawn_edge_scaled(&mut self, kind: usize, radius_scale: f32) {
        // Adapt spawns to the real visible rectangle; wide phones are not letterboxed.
        let side = (self.rng.next() % 4) as u32;
        let n = self.rng.unit() * 2.0 - 1.0;
        if let Some(radius) = self
            .balance
            .enemies
            .get(kind)
            .map(|e| e.radius * radius_scale)
            && let Some(pos) = self.edge_position_radius(radius, side, n)
        {
            self.spawn_enemy_scaled(kind, pos, radius_scale);
        }
    }
    fn spawn_from_edge(&mut self, kind: usize, side: u32, n: f32) {
        if let Some(candidate) = self.edge_position(kind, side, n) {
            self.spawn_enemy(kind, candidate);
        }
    }
    fn edge_position(&self, kind: usize, side: u32, n: f32) -> Option<V2> {
        let radius = self.balance.enemies.get(kind)?.radius;
        self.edge_position_radius(radius, side, n)
    }
    fn edge_position_radius(&self, radius: f32, side: u32, n: f32) -> Option<V2> {
        let offset = stage::offset_for_view(self.biome, side, n.clamp(-1.0, 1.0), self.view_half);
        for attempt in 0..8 {
            let candidate = world::resolve(
                self.seed,
                self.biome,
                self.player.pos + offset * (1.0 + attempt as f32 * 0.3),
                radius,
            );
            let delta = candidate - self.player.pos;
            if candidate.finite()
                && (delta.x.abs() > self.view_half.x + radius + 8.0
                    || delta.y.abs() > self.view_half.y + radius + 8.0)
            {
                return Some(candidate);
            }
        }
        None // Never materialise an enemy inside the visible rectangle after wall resolution.
    }
    fn rebuild_grid(&mut self) {
        self.grid.clear();
        for (i, e) in self.enemies.iter().enumerate() {
            if e.hp > 0.0 {
                self.grid.insert(e.pos, i);
            }
        }
    }
    pub fn tick(&mut self, input: V2) {
        if self.phase != Phase::Running {
            return;
        }
        // Enemies may append shots below. Only shots already alive at the start
        // share the player's whole movement interval; new shots must not hit it retroactively.
        let existing_hazards = self.hazards.len();
        let existing_bolts = self.bolts.len();
        self.combat_stats.advance_equipment([
            self.volley_size() > 0,
            self.player.orbit > 0,
            self.player.nova > 0,
            self.player.lightning > 0,
            self.player.flame > 0,
            self.player.frost > 0,
            self.has_vow(vows::Vow::Vanguard),
            false, // Bombs are pickups, not equipped weapons.
        ]);
        self.time_stop = (self.time_stop - DT).max(0.0);
        self.bomb_pulse = (self.bomb_pulse - DT).max(0.0);
        self.ticks += 1;
        self.elapsed = self.ticks as f32 * DT;
        self.metrics.collision_checks = 0;
        let input = if input.finite() {
            input.normalized()
        } else {
            V2::ZERO
        };
        if input.length_sq() > 0.001 && self.player.dash_left <= 0.0 {
            self.player.heading = input;
        }
        self.player.dash_cd = (self.player.dash_cd - DT).max(0.0);
        let velocity = if self.player.dash_left > 0.0 {
            self.player.heading * 650.0
        } else {
            input * self.player.speed * stage::travel(self.seed, self.biome, self.player.pos)
        };
        let dashing = self.player.dash_left > 0.0;
        self.player.dash_left = (self.player.dash_left - DT).max(0.0);
        self.player.prev = self.player.pos;
        self.player.pos = self.geometry.move_actor(
            self.seed,
            self.biome,
            self.player.pos,
            velocity,
            V2::ZERO,
            10.0,
            false,
        );
        self.vow_movement();
        for n in &mut self.numbers {
            n.age += DT;
        }
        self.numbers.retain(|n| n.age < 0.65);
        self.player.invuln = (self.player.invuln - DT).max(0.0);
        self.player.hurt_left = (self.player.hurt_left - DT).max(0.0);
        self.director_tick();
        self.summons.clear();
        self.navigation
            .prepare(self.seed, self.biome, self.player.pos);
        // Movement is independent of rendering. Local avoidance deliberately bounded to 8 neighbours.
        self.rebuild_grid();
        let mut push = V2::ZERO;
        for i in 0..self.enemies.len() {
            if self.time_stop > 0.0 {
                let e = &mut self.enemies[i];
                e.prev = e.pos;
                e.flash = (e.flash - DT).max(0.0);
                e.ring_cd = (e.ring_cd - DT).max(0.0);
                continue;
            }
            let pos = self.enemies[i].pos;
            self.grid.query(
                pos - V2::new(32.0, 32.0),
                pos + V2::new(32.0, 32.0),
                &mut self.scratch,
            );
            push.x = 0.0;
            push.y = 0.0;
            let mut considered = 0;
            for &j in &self.scratch {
                if i == j {
                    continue;
                }
                let delta = pos - self.enemies[j].pos;
                let d = delta.length_sq();
                if d > 0.01 && d < (self.enemies[i].radius + self.enemies[j].radius).powi(2) {
                    push += delta.normalized() * 18.0;
                    considered += 1;
                    if considered >= 8 {
                        break;
                    }
                }
            }
            let e = &mut self.enemies[i];
            if e.hp <= 0.0 {
                continue;
            }
            e.chill = (e.chill - DT).max(0.0);
            e.prev = e.pos;
            let delta = self.player.pos - e.pos;
            let distance = delta.length();
            let dir = delta.normalized();
            let tangent = V2::new(-dir.y, dir.x);
            e.attack_clock -= DT;
            e.action_left = (e.action_left - DT).max(0.0);
            let mut velocity = dir * e.speed;
            match stage::behavior(e.kind) {
                4 => {
                    velocity += tangent * ((self.elapsed * 6.0 + e.id as f32).sin() * 46.0);
                }
                5 => {
                    velocity = if distance < 190.0 {
                        dir * (-e.speed)
                    } else if distance > 280.0 {
                        dir * e.speed
                    } else {
                        tangent * 16.0
                    };
                    if intent::ranged(e, dir, distance < 650.0, self.hazards.len() < 128, 2.7) {
                        let id = self.next_id;
                        self.next_id += 1;
                        self.hazards.push(Hazard {
                            id,
                            pos: e.pos,
                            prev: e.pos,
                            velocity: e.dash_dir * 170.0,
                            damage: e.damage,
                            ttl: 5.0,
                        });
                    }
                }
                6 | 11 => {
                    if e.dash_left > 0.0 {
                        e.dash_left -= DT;
                        velocity = e.dash_dir * 320.0;
                    } else if e.windup > 0.0 {
                        e.windup = (e.windup - DT).max(0.0);
                        velocity = V2::ZERO;
                        if e.windup <= 0.0 {
                            e.dash_left = 0.48;
                            e.attack_clock = 3.2;
                        }
                    } else if e.attack_clock <= 0.0 && distance < 550.0 {
                        e.windup = 0.75;
                        e.dash_dir = dir;
                        velocity = V2::ZERO;
                    }
                }
                7 => {
                    velocity =
                        dir * e.speed * if distance < 160.0 { 0.3 } else { 1.0 } + tangent * 42.0;
                }
                9 => {
                    velocity = if distance < 240.0 {
                        dir * (-e.speed)
                    } else {
                        dir * e.speed
                    };
                    if intent::ranged(e, dir, distance < 700.0, self.summons.len() < 30, 6.0) {
                        self.summons.push(e.pos);
                    }
                }
                10 => {
                    velocity = dir * e.speed;
                }
                12 => {
                    velocity = dir * e.speed + tangent * 25.0;
                    if distance < 160.0 {
                        e.hp = (e.hp + e.max_hp * 0.025 * DT).min(e.max_hp);
                    }
                }
                13 => {
                    velocity = if distance > 590.0 {
                        dir * e.speed
                    } else {
                        V2::ZERO
                    };
                    if intent::ranged(e, dir, distance < 700.0, self.hazards.len() <= 125, 3.6) {
                        for n in -1..=1 {
                            let a = e.dash_dir.y.atan2(e.dash_dir.x) + n as f32 * 0.22;
                            let id = self.next_id;
                            self.next_id += 1;
                            self.hazards.push(Hazard {
                                id,
                                pos: e.pos,
                                prev: e.pos,
                                velocity: V2::new(a.cos(), a.sin()) * 165.0,
                                damage: e.damage,
                                ttl: 5.0,
                            });
                        }
                    }
                }
                14 => {
                    velocity = dir * e.speed + tangent * 25.0;
                    if e.windup > 0.0 {
                        e.windup = (e.windup - DT).max(0.0);
                        velocity = V2::ZERO;
                        if e.windup <= 0.0 {
                            e.pos = e.target;
                            e.prev = e.pos;
                            e.attack_clock = 5.0;
                            e.action_left = 0.18;
                        }
                    } else if e.attack_clock <= 0.0 && distance < 850.0 {
                        e.windup = 1.0;
                        let a = self.elapsed + e.id as f32;
                        e.target = world::resolve(
                            self.seed,
                            self.biome,
                            self.player.pos + V2::new(a.cos(), a.sin()) * 320.0,
                            e.radius,
                        );
                    }
                }
                15 | 16 => {
                    if e.kind == 16 {
                        velocity = if distance < 220.0 {
                            dir * (-e.speed)
                        } else {
                            dir * e.speed
                        };
                    }
                    if e.windup > 0.0 {
                        e.windup = (e.windup - DT).max(0.0);
                        velocity = V2::ZERO;
                        let count = if e.kind == 16 { 12 } else { 8 };
                        if e.windup <= 0.0 && self.hazards.len() <= 128 - count {
                            for n in 0..count {
                                let a = n as f32 * std::f32::consts::TAU / count as f32
                                    + self.elapsed * 0.35;
                                let id = self.next_id;
                                self.next_id += 1;
                                self.hazards.push(Hazard {
                                    id,
                                    pos: e.pos,
                                    prev: e.pos,
                                    velocity: V2::new(a.cos(), a.sin()) * 150.0,
                                    damage: e.damage,
                                    ttl: 4.5,
                                });
                            }
                            e.attack_clock = 4.5;
                            e.action_left = 0.18;
                        }
                    } else if e.attack_clock <= 0.0 && distance < 750.0 {
                        e.windup = 1.0;
                    }
                }
                17 => {
                    if e.dash_left > 0.0 {
                        e.dash_left -= DT;
                        velocity = e.dash_dir * 245.0;
                    } else if e.windup > 0.0 {
                        e.windup = (e.windup - DT).max(0.0);
                        velocity = V2::ZERO;
                        if e.windup <= 0.0 {
                            e.dash_left = 0.5;
                            e.attack_clock = 3.8;
                            e.action_left = 0.18;
                            if self.hazards.len() <= 123 {
                                for n in -2..=2 {
                                    let a = e.dash_dir.y.atan2(e.dash_dir.x) + n as f32 * 0.23;
                                    let id = self.next_id;
                                    self.next_id += 1;
                                    self.hazards.push(Hazard {
                                        id,
                                        pos: e.pos,
                                        prev: e.pos,
                                        velocity: V2::new(a.cos(), a.sin()) * 230.0,
                                        damage: 14.0,
                                        ttl: 4.0,
                                    });
                                }
                            }
                        }
                    } else if e.attack_clock <= 0.0 && distance < 750.0 {
                        e.windup = 0.9;
                        e.dash_dir = dir;
                    }
                }
                34..=38 => {
                    let mode = e.kind - 34;
                    velocity = match mode {
                        0 => dir * e.speed + tangent * 35.0,
                        1 => dir * e.speed * 0.35,
                        2 => {
                            if distance < 200.0 {
                                dir * (-e.speed)
                            } else {
                                dir * e.speed
                            }
                        }
                        3 => tangent * e.speed + dir * e.speed * 0.35,
                        _ => dir * e.speed + tangent * 50.0,
                    };
                    if e.windup > 0.0 {
                        e.windup = (e.windup - DT).max(0.0);
                        velocity = V2::ZERO;
                        if e.windup <= 0.0 {
                            let count = [7, 16, 8, 10, 13][mode];
                            if self.hazards.len() <= 128 - count {
                                e.action_left = 0.18;
                                for n in 0..count {
                                    let a = match mode {
                                        0 => {
                                            e.dash_dir.y.atan2(e.dash_dir.x)
                                                + (n as f32 - 3.0) * 0.18
                                        }
                                        2 => n as f32 * std::f32::consts::TAU / 8.0,
                                        4 => {
                                            e.dash_dir.y.atan2(e.dash_dir.x)
                                                + (n as f32 - 6.0) * 0.12
                                        }
                                        _ => {
                                            n as f32 * std::f32::consts::TAU / count as f32
                                                + self.elapsed * 0.7
                                        }
                                    };
                                    let id = self.next_id;
                                    self.next_id += 1;
                                    self.hazards.push(Hazard {
                                        id,
                                        pos: e.pos,
                                        prev: e.pos,
                                        velocity: V2::new(a.cos(), a.sin())
                                            * [225.0, 100.0, 165.0, 145.0, 240.0][mode],
                                        damage: e.damage,
                                        ttl: 4.5,
                                    });
                                }
                            }
                            e.attack_clock = [2.8, 4.8, 3.6, 3.0, 3.5][mode];
                        }
                    } else if e.attack_clock <= 0.0 && distance < 850.0 {
                        e.windup = 1.2;
                        e.dash_dir = dir;
                    }
                }
                3 => {
                    if e.windup > 0.0 {
                        e.windup = (e.windup - DT).max(0.0);
                        velocity = V2::ZERO;
                        if e.windup <= 0.0 {
                            if self.hazards.len() <= 120 {
                                for n in 0..8 {
                                    let a =
                                        n as f32 * std::f32::consts::TAU / 8.0 + self.elapsed * 0.2;
                                    let id = self.next_id;
                                    self.next_id += 1;
                                    self.hazards.push(Hazard {
                                        id,
                                        pos: e.pos,
                                        prev: e.pos,
                                        velocity: V2::new(a.cos(), a.sin()) * 135.0,
                                        damage: 12.0,
                                        ttl: 5.0,
                                    });
                                }
                                e.action_left = 0.18;
                                e.attack_clock = 2.3; // .7 warning +2.3 cooldown: original3s cadence.
                            } else {
                                e.attack_clock = 0.3; // Bounded retry with a fresh real warning.
                            }
                        }
                    } else if e.attack_clock <= 0.0 && distance < 750.0 && self.hazards.len() <= 120
                    {
                        e.windup = 0.7;
                        velocity = V2::ZERO;
                    }
                }
                _ => {}
            }
            if e.chill > 0.0 {
                velocity = velocity * 0.55;
            }
            if [4, 7].contains(&stage::behavior(e.kind)) {
                e.pos += (velocity + push) * DT;
            } else {
                let routed = if e.dash_left <= 0.0 {
                    self.navigation.steer(e.pos, velocity, e.radius)
                } else {
                    None
                };
                e.pos = if let Some(v) = routed {
                    if self.navigation.used_fallback() {
                        self.geometry.move_legacy_routed_actor(
                            self.seed, self.biome, e.pos, v, push, e.radius,
                        )
                    } else {
                        self.geometry
                            .move_routed_actor(self.seed, self.biome, e.pos, v, push, e.radius)
                    }
                } else {
                    self.geometry.move_actor(
                        self.seed,
                        self.biome,
                        e.pos,
                        velocity,
                        push,
                        e.radius,
                        e.dash_left <= 0.0,
                    )
                };
            }
            e.ring_cd = (e.ring_cd - DT).max(0.0);
            e.flash = (e.flash - DT).max(0.0);
        }
        let summon_cap = self.pressure().ceiling;
        for i in 0..self.summons.len() {
            let p = self.summons[i];
            let k = stage::species(self.biome)[0];
            for offset in [28.0, -28.0] {
                if self.enemies.len() >= summon_cap {
                    break;
                }
                self.spawn_enemy(k, p + V2::new(offset, 0.0));
            }
        }
        self.rebuild_grid();
        self.remains_tick();
        self.vow_pulse();
        self.fire();
        self.arsenal_tick();
        self.frost_tick();
        self.projectiles(existing_bolts);
        self.area_weapons();
        self.contact_damage();
        self.enemy_projectiles(existing_hazards);
        self.collect_deaths();
        self.stage_tick();
        self.supplies_tick(dashing);
        self.collect_loot();
        self.collect_xp();
        for f in &mut self.flashes {
            f.age += DT;
        }
        self.flashes.retain(|f| f.age < 0.35);
        if self.ticks.is_multiple_of(300) {
            self.grid.prune();
        }
        if self.player.hp <= 0.0 {
            self.phase = Phase::Lost;
        } else if self.elapsed >= self.balance.run_seconds {
            self.phase = Phase::Won;
        } else {
            self.check_level();
        }
    }
    fn fire(&mut self) {
        self.shot_clock -= DT;
        if self.shot_clock > 0.0 || self.bolts.len() >= MAX_BOLTS {
            return;
        }
        let p = self.player.pos;
        let mut nearest = None;
        let mut best = 850.0_f32.powi(2);
        self.grid.query(
            p - V2::new(850.0, 850.0),
            p + V2::new(850.0, 850.0),
            &mut self.scratch,
        );
        for &i in &self.scratch {
            let d = (self.enemies[i].pos - p).length_sq();
            if self.enemies[i].hp > 0.0 && d < best {
                best = d;
                nearest = Some(self.enemies[i].pos);
            }
        }
        if let Some(target) = nearest {
            self.shot_clock = weapon_timing::rearm(
                self.shot_clock,
                self.weapon_period(Upgrade::Multishot).unwrap(),
            );
            self.player.trigger_attack_pose();
            let dir = (target - p).normalized();
            let base = dir.y.atan2(dir.x);
            let count = self.volley_size();
            for n in 0..count * if self.shots_evolved() { 2 } else { 1 } {
                if self.bolts.len() >= MAX_BOLTS {
                    break;
                }
                let a = base
                    + ((n % count) as f32 - (count - 1) as f32 * 0.5) * 0.16
                    + if n >= count {
                        std::f32::consts::PI
                    } else {
                        0.0
                    };
                let id = self.id();
                self.bolts.push(Bolt {
                    id,
                    pos: p,
                    prev: p,
                    velocity: V2::new(a.cos(), a.sin()) * 510.0,
                    damage: 23.0 * self.player.damage * self.bolt_factor(),
                    ttl: 1.8,
                });
            }
        }
    }
    fn hit(&mut self, index: usize, damage: f32, source: DamageSource) {
        if self.enemies[index].hp <= 0.0 {
            return;
        }
        let damage = damage
            * self.vow_damage_factor()
            * if self.has_vow(vows::Vow::Rime) && self.enemies[index].chill > 0.0 {
                1.2
            } else {
                1.0
            };
        let critical = self.player.critical > 0.0 && self.rng.unit() < self.player.critical;
        let damage = if critical {
            self.metrics.critical_hits += 1;
            damage * 1.7
        } else {
            damage
        };
        let damage = if stage::behavior(self.enemies[index].kind) == 10 {
            damage * 0.55
        } else {
            damage
        };
        let effective = damage.min(self.enemies[index].hp);
        self.metrics.damage_dealt += effective;
        self.combat_stats.record(
            source,
            effective,
            critical,
            damage >= self.enemies[index].hp,
        );
        if self.numbers.len() < 96 {
            let id = self.id();
            self.numbers.push(DamageNumber {
                id,
                pos: self.enemies[index].pos,
                amount: damage,
                player: false,
                critical,
                age: 0.0,
            });
        }
        self.enemies[index].hp -= damage;
        self.enemies[index].flash = 0.1;
    }
    fn projectiles(&mut self, existing_bolts: usize) {
        // Grid stores end positions. Once per tick include the entire actual enemy
        // motion in its broad-phase reach, rather than trusting a fixed radius68.
        let margin = self
            .enemies
            .iter()
            .filter(|e| e.hp > 0.0)
            .fold(V2::new(4.0, 4.0), |m, e| {
                let delta = e.pos - e.prev;
                V2::new(
                    m.x.max(e.radius + 4.0 + delta.x.abs()),
                    m.y.max(e.radius + 4.0 + delta.y.abs()),
                )
            });
        for b in 0..self.bolts.len() {
            if self.bolts[b].ttl <= 0.0 {
                continue;
            }
            let from = self.bolts[b].pos;
            let live_dt = DT.min(self.bolts[b].ttl);
            let to = from + self.bolts[b].velocity * live_dt;
            self.bolts[b].prev = from;
            self.bolts[b].pos = to;
            self.bolts[b].ttl -= DT;
            self.grid.query(
                V2::new(from.x.min(to.x), from.y.min(to.y)) - margin,
                V2::new(from.x.max(to.x), from.y.max(to.y)) + margin,
                &mut self.scratch,
            );
            // Old bolts and enemy movement share the same live interval. New
            // bolts are fired after enemy movement and may only use current positions.
            let mut victim: Option<usize> = None;
            let mut earliest = f32::INFINITY;
            for &i in &self.scratch {
                let e = &self.enemies[i];
                if e.hp <= 0.0 {
                    continue;
                }
                self.metrics.collision_checks += 1;
                let enemy_from = if b < existing_bolts { e.prev } else { e.pos };
                let enemy_to = enemy_from + (e.pos - enemy_from) * (live_dt / DT);
                if let Some(t) = math::first_circle_intersection(
                    from - enemy_from,
                    to - enemy_to,
                    e.radius + 4.0,
                ) && (t < earliest
                    || (t == earliest && victim.is_some_and(|j| e.id < self.enemies[j].id)))
                {
                    earliest = t;
                    victim = Some(i);
                }
            }
            if let Some(i) = victim {
                self.hit(i, self.bolts[b].damage, DamageSource::Shots);
                self.bolts[b].ttl = 0.0;
            }
        }
        self.bolts.retain(|b| b.ttl > 0.0);
    }
    /// Allocation-free positions in stable blade order, shared with rendering.
    pub fn orbit_positions_iter(&self) -> impl ExactSizeIterator<Item = V2> + use<> {
        let count: usize = if self.player.orbit == 0 {
            0
        } else if self.orbit_evolved() {
            7
        } else {
            (self.player.orbit + 1).min(5) as usize
        };
        let elapsed = self.elapsed;
        let origin = self.player.pos;
        let radius = if self.orbit_evolved() { 95.0 } else { 70.0 };
        (0..count).map(move |i| {
            let a = elapsed * 2.8 + i as f32 * std::f32::consts::TAU / count as f32;
            origin + V2::new(a.cos(), a.sin()) * radius
        })
    }
    /// Compatibility helper for callers that explicitly need an owned vector.
    pub fn orbit_positions(&self) -> Vec<V2> {
        self.orbit_positions_iter().collect()
    }
    fn area_weapons(&mut self) {
        if self.player.orbit > 0 {
            for pos in self.orbit_positions_iter() {
                self.grid.query(
                    pos - V2::new(80.0, 80.0),
                    pos + V2::new(80.0, 80.0),
                    &mut self.scratch,
                );
                for n in 0..self.scratch.len() {
                    let i = self.scratch[n];
                    let e = &self.enemies[i];
                    self.metrics.collision_checks += 1;
                    if e.hp > 0.0
                        && e.ring_cd <= 0.0
                        && (e.pos - pos).length_sq() < (e.radius + 12.0).powi(2)
                    {
                        self.enemies[i].ring_cd = 0.4;
                        self.hit(
                            i,
                            (10.0 + self.player.orbit as f32 * 5.0) * self.player.damage,
                            DamageSource::Orbit,
                        );
                    }
                }
            }
        }
        self.nova_clock -= DT;
        if self.player.nova > 0 && self.nova_clock <= 0.0 {
            self.player.trigger_attack_pose();
            self.nova_clock =
                weapon_timing::rearm(self.nova_clock, self.weapon_period(Upgrade::Nova).unwrap());
            let p = self.player.pos;
            let profile = self.pulse_profile(Upgrade::Nova, self.player.nova).unwrap();
            let radius = profile.radius;
            self.grid.query(
                p - V2::new(radius + 64.0, radius + 64.0),
                p + V2::new(radius + 64.0, radius + 64.0),
                &mut self.scratch,
            );
            for n in 0..self.scratch.len() {
                let i = self.scratch[n];
                if (self.enemies[i].pos - p).length_sq() < (radius + self.enemies[i].radius).powi(2)
                {
                    self.hit(i, profile.damage, DamageSource::Nova);
                }
            }
            if self.flashes.len() < 96 {
                self.flashes.push(Flash {
                    pos: p,
                    age: 0.0,
                    radius,
                    nova: true,
                });
            }
        }
    }
    fn contact_damage(&mut self) {
        if self.time_stop > 0.0 || self.player.invuln > 0.0 {
            return;
        }
        let p = self.player.pos;
        let mut damage = 0.0_f32;
        self.grid.query(
            p - V2::new(80.0, 80.0),
            p + V2::new(80.0, 80.0),
            &mut self.scratch,
        );
        for &i in &self.scratch {
            let e = &self.enemies[i];
            if e.hp > 0.0 && (e.pos - p).length_sq() < (e.radius + 10.0).powi(2) {
                damage = damage.max(e.damage);
            }
        }
        if damage > 0.0 {
            self.hurt_player(damage);
        }
    }
    fn hurt_player(&mut self, damage: f32) {
        if self.player.hp <= 0.0 || self.player.invuln > 0.0 || damage <= 0.0 {
            return;
        }
        let damage = (damage * self.incoming_factor() - self.player.armor).max(1.0);
        self.player.hp = (self.player.hp - damage).max(0.0);
        self.player.invuln = 0.65;
        self.player.hurt_left = 0.24;
        // The renderer prioritizes player hits, but cannot show an event that was
        // dropped here. Keep the same96event cap, evicting the oldest ordinary
        // enemy number first, then a critical, then a player number as fallback.
        // Preserve survivor order; the renderer selects newest events in reverse.
        if self.numbers.len() >= 96 {
            let victim = self
                .numbers
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    (a.player, a.critical)
                        .cmp(&(b.player, b.critical))
                        .then(b.age.total_cmp(&a.age))
                        .then(a.id.cmp(&b.id))
                })
                .map(|(i, _)| i)
                .expect("full feedback buffer is nonempty");
            self.numbers.remove(victim);
        }
        let id = self.id();
        self.numbers.push(DamageNumber {
            id,
            pos: self.player.pos,
            amount: damage,
            player: true,
            critical: false,
            age: 0.0,
        });
    }
    fn enemy_projectiles(&mut self, existing_hazards: usize) {
        if self.time_stop > 0.0 {
            self.hazards.retain(|h| h.ttl > 0.0);
            for h in &mut self.hazards {
                h.prev = h.pos;
            }
            return;
        }
        let mut damage = 0.0_f32;
        // Keep original indices until the final retain: expired prefixes must not
        // shift a newly appended shot into the pre-existing group. No temporary Vec.
        for (index, h) in self.hazards.iter_mut().enumerate() {
            if h.ttl <= 0.0 {
                continue;
            }
            h.prev = h.pos;
            let live_dt = DT.min(h.ttl);
            h.pos += h.velocity * live_dt;
            h.ttl -= DT;
            let player_from = if index < existing_hazards {
                self.player.prev
            } else {
                self.player.pos
            };
            let player_to = player_from + (self.player.pos - player_from) * (live_dt / DT);
            // Both segments cover the same live time, not two independent sweeps.
            if segment_distance_sq(V2::ZERO, h.prev - player_from, h.pos - player_to)
                < 15.0_f32.powi(2)
            {
                damage = damage.max(h.damage);
                h.ttl = 0.0;
            }
            if (h.pos - self.player.pos).length_sq() > 1200.0_f32.powi(2) {
                h.ttl = 0.0;
            }
        }
        self.hazards.retain(|h| h.ttl > 0.0);
        self.hurt_player(damage);
    }
    fn collect_deaths(&mut self) {
        // Reuse a local death buffer only on frames containing deaths.
        let mut deaths = std::mem::take(&mut self.death_buffer);
        deaths.clear();
        deaths.extend(
            self.enemies
                .iter()
                .filter(|e| e.hp <= 0.0)
                .map(|e| (e.pos, e.xp, e.radius, e.kind, e.elite)),
        );
        let mut splits = std::mem::take(&mut self.split_buffer);
        splits.clear();
        for (pos, value, radius, kind, elite) in deaths.drain(..) {
            self.scatter_remains(pos, kind);
            if elite || is_boss(kind) {
                self.drop_loot(pos, LootKind::Chest);
            } else if (self.kills + 1).is_multiple_of(113) {
                self.drop_loot(pos, LootKind::Hourglass);
            } else if (self.kills + 1).is_multiple_of(157) {
                self.drop_loot(pos, LootKind::Bomb);
            } else if self.kills.saturating_add(1).is_multiple_of(37) {
                self.drop_loot(pos, LootKind::Heal);
            } else if self.kills.saturating_add(1).is_multiple_of(79) {
                self.drop_loot(pos, LootKind::Magnet);
            }
            if stage::behavior(kind) == 8 {
                splits.push(pos);
            }
            self.kills += 1;
            self.vow_kill();
            let id = self.id();
            if self.gems.len() < MAX_GEMS {
                self.gems.push(Gem {
                    id,
                    pos,
                    value,
                    attracted: false,
                    prev: pos,
                    attraction_time: 0.0,
                });
            } else if let Some(g) = self.gems.iter_mut().min_by(|a, b| {
                (a.pos - pos)
                    .length_sq()
                    .total_cmp(&(b.pos - pos).length_sq())
            }) {
                g.value = g.value.saturating_add(value);
            }
            if self.flashes.len() < 96 {
                self.flashes.push(Flash {
                    pos,
                    age: 0.0,
                    radius,
                    nova: false,
                });
            }
        }
        self.enemies.retain(|e| e.hp > 0.0);
        for p in splits.drain(..) {
            let k = if self.biome == Biome::Mire { 25 } else { 4 };
            self.spawn_enemy(k, p + V2::new(16.0, 0.0));
            self.spawn_enemy(k, p - V2::new(16.0, 0.0));
        }
        self.death_buffer = deaths;
        self.split_buffer = splits;
    }
    fn collect_xp(&mut self) {
        let p = self.player.pos;
        let mut gained = 0_u32;
        self.gems.retain_mut(|g| {
            g.prev = g.pos;
            let delta = p - g.pos;
            let d = delta.length_sq();
            if d < 18.0_f32.powi(2) {
                gained = gained.saturating_add(g.value);
                false
            } else {
                g.attracted |= d < self.player.magnet.powi(2);
                if g.attracted {
                    g.attraction_time = (g.attraction_time + DT).min(2.0);
                    let step = (320.0 + 440.0 * g.attraction_time) * DT;
                    g.pos += delta.normalized() * step.min(delta.length());
                }
                true
            }
        });
        self.xp = self.xp.saturating_add(gained);
    }
    fn check_level(&mut self) {
        if self.xp < self.xp_needed() {
            return;
        }
        self.xp -= self.xp_needed();
        self.level += 1;
        self.phase = Phase::Choosing;
        self.roll_choices();
    }
    pub fn choose(&mut self, index: usize) -> bool {
        if self.phase != Phase::Choosing || index >= self.choices.len() {
            return false;
        }
        if !self.grant_upgrade(self.choices[index]) {
            return false;
        }
        self.finish_choice();
        true
    }
    pub fn allocated_grid_cells(&self) -> usize {
        self.grid.allocated_cells()
    }
}

#[cfg(test)]
mod hostile_motion_tests;

#[cfg(test)]
mod friendly_motion_tests;

#[cfg(test)]
mod intent_cadence_tests;

pub mod cave_world;

pub mod cave_feedback;
