//! Side-view vertical slice. One deterministic30Hzcell simulation shared by
//! desktop and Android. No rendering, OS, classic profile IO or hidden fixtures.
#[path = "cave_ancient.rs"]
pub mod ancient;
#[path = "cave_blast.rs"]
pub mod blast;
#[path = "cave_bodies.rs"]
pub mod bodies;
#[path = "cave_combat_materials.rs"]
pub mod combat_materials;
#[path = "cave_creatures.rs"]
pub mod creatures;
#[path = "cave_depth.rs"]
pub mod depth;
#[path = "cave_ecology.rs"]
pub mod ecology;
#[path = "cave_engineering74.rs"]
pub mod engineering74;
#[path = "cave_fieldwork74.rs"]
pub mod fieldwork74;
#[path = "cave_flask.rs"]
pub mod flask;
#[path = "cave_flora.rs"]
pub mod flora;
#[path = "cave_habitat.rs"]
pub mod habitat;
#[path = "cave_journey73.rs"]
pub mod journey73;
#[path = "cave_locomotion.rs"]
pub mod locomotion;
#[path = "cave_materials.rs"]
mod materials;
#[path = "cave_sediment.rs"]
pub mod sediment;
#[path = "cave_sight66.rs"]
pub mod sight;
#[path = "cave_spells72.rs"]
pub mod spells72;
#[path = "cave_surface.rs"]
pub mod surface;
#[path = "cave_tempo.rs"]
pub mod tempo;
#[path = "cave_thermal.rs"]
pub mod thermal;
use crate::{
    V2,
    cave_feedback::{CueKind, Feedback},
    cave_wand::Wand,
};
pub const W: usize = 1184;
pub const H: usize = 1728;
pub const STEP: f32 = 1.0 / 30.0;
pub const SHOT_CAP: usize = 160;
pub const MOTE_CAP: usize = 240;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Matter {
    #[default]
    Air,
    Rock,
    Soil,
    Sand,
    Water,
    Oil,
    Wood,
    Fire,
    Steam,
    Smoke,
    Crystal,
    Bedrock,
    Lava,
    Acid,
    Sludge,
    Blood,
    Alcohol,
    Gunpowder,
}
impl Matter {
    pub fn solid(self) -> bool {
        matches!(
            self,
            Self::Rock
                | Self::Soil
                | Self::Sand
                | Self::Wood
                | Self::Crystal
                | Self::Bedrock
                | Self::Gunpowder
        )
    }
    pub fn liquid(self) -> bool {
        matches!(
            self,
            Self::Water
                | Self::Oil
                | Self::Lava
                | Self::Acid
                | Self::Sludge
                | Self::Blood
                | Self::Alcohol
        )
    }
    /// Powder: a flowing granular cell, solid to movement, open to liquid submersion.
    pub fn powder(self) -> bool {
        matches!(self, Self::Sand | Self::Gunpowder)
    }
    /// Noita-relative liquid density in 0.1 units: oil 10, alcohol 35, acid 29,
    /// water 40, blood 41, sludge 45, lava 60. Heavier liquid sinks through lighter.
    pub fn density(self) -> u16 {
        match self {
            Self::Oil => 10,
            Self::Alcohol => 35,
            Self::Acid => 29,
            Self::Water => 40,
            Self::Blood => 41,
            Self::Sludge => 45,
            Self::Lava => 60,
            Self::Sand | Self::Gunpowder => 70,
            _ => 0,
        }
    }
    /// Original tier thresholds in blast-radius units, not Noita constants.
    pub fn blast_resistance(self) -> i32 {
        match self {
            Self::Bedrock => i32::MAX,
            Self::Rock => 8,
            Self::Crystal => 5,
            Self::Wood => 4,
            Self::Soil => 2,
            Self::Sand | Self::Gunpowder => 1,
            _ => 0,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Air => "Воздух",
            Self::Rock => "Камень",
            Self::Soil => "Грунт",
            Self::Sand => "Песок",
            Self::Water => "Вода",
            Self::Oil => "Масло",
            Self::Wood => "Дерево",
            Self::Fire => "Огонь",
            Self::Steam => "Пар",
            Self::Smoke => "Дым",
            Self::Crystal => "Кристалл",
            Self::Bedrock => "Коренная порода",
            Self::Lava => "Лава",
            Self::Acid => "Кислота",
            Self::Sludge => "Токсичная жижа",
            Self::Blood => "Кровь",
            Self::Alcohol => "Спирт",
            Self::Gunpowder => "Порох",
        }
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Cell {
    pub mat: Matter,
    pub life: u8,
    pub heat: u16,
    pub fuel: u8,
}
#[derive(Clone, Debug)]
pub struct Field {
    pub cells: Vec<Cell>,
    pub turn: u32,
    pub(crate) moved: Vec<u64>,
    pub(crate) reacted: Vec<u64>,
    /// Gunpowder detonation points produced by this tick, consumed by Cave.step.
    pub blasts: Vec<(i32, i32)>,
}
pub fn hash(mut v: u32) -> u32 {
    v ^= v >> 16;
    v = v.wrapping_mul(0x7feb352d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x846ca68b);
    v ^ (v >> 16)
}
impl Field {
    pub fn empty() -> Self {
        Self {
            cells: vec![Cell::default(); W * H],
            turn: 0,
            moved: vec![0; materials::WORDS],
            reacted: vec![0; materials::WORDS],
            blasts: Vec::new(),
        }
    }
    pub fn get(&self, x: i32, y: i32) -> Matter {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            Matter::Bedrock
        } else {
            self.cells[y as usize * W + x as usize].mat
        }
    }
    pub fn line_clear(&self, a: V2, b: V2) -> bool {
        if !a.finite() || !b.finite() {
            return false;
        }
        let delta = b - a;
        let n = delta.length().ceil().max(1.) as usize;
        (1..n).all(|j| {
            let p = a + delta * (j as f32 / n as f32);
            !self.get(p.x as i32, p.y as i32).solid()
        })
    }
    pub fn put(&mut self, x: i32, y: i32, mat: Matter) {
        if x > 2 && y > 2 && x < (W - 3) as i32 && y < (H - 3) as i32 {
            self.cells[y as usize * W + x as usize] = Cell {
                mat,
                fuel: match mat {
                    Matter::Wood => tempo::WOOD_FUEL,
                    Matter::Oil => tempo::OIL_FUEL,
                    _ => 0,
                },
                heat: match mat {
                    Matter::Fire => 640,
                    Matter::Lava => thermal::LAVA_HEAT,
                    Matter::Steam => 200,
                    Matter::Smoke => 64,
                    _ => 0,
                },
                life: if mat == Matter::Fire {
                    tempo::FIRE_LIFE
                } else if mat == Matter::Smoke {
                    tempo::SMOKE_LIFE
                } else if mat == Matter::Steam {
                    150
                } else {
                    0
                },
            };
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, mat: Matter) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.put(xx, yy, mat);
            }
        }
    }
    pub fn disk(&mut self, x: i32, y: i32, r: i32, mat: Matter) {
        for yy in -r..=r {
            for xx in -r..=r {
                if xx * xx + yy * yy <= r * r {
                    self.put(x + xx, y + yy, mat);
                }
            }
        }
    }
    fn swap(&mut self, x: i32, y: i32, xx: i32, yy: i32) -> bool {
        if xx < 3 || yy < 3 || xx >= (W - 3) as i32 || yy >= (H - 3) as i32 {
            return false;
        }
        self.cells
            .swap(y as usize * W + x as usize, yy as usize * W + xx as usize);
        true
    }
    /// Bounded near-player window, intentionally not a whole-world fluid solve.
    /// Bottom-up liquids/solids and top-down gas prevent multi-cell teleports.
    pub fn active_bounds(center: V2) -> (i32, i32, i32, i32) {
        // Shift the whole window near world borders, never truncate a visible side.
        let x0 = (center.x as i32 - 224).clamp(3, W as i32 - 4 - 448);
        let y0 = (center.y as i32 - 128).clamp(3, H as i32 - 4 - 256);
        (x0, x0 + 448, y0, y0 + 256)
    }
    #[cfg(test)]
    fn fixture(seed: u32) -> Self {
        let mut a = Self {
            cells: vec![
                Cell {
                    mat: Matter::Rock,
                    life: 0,
                    heat: 0,
                    fuel: 0
                };
                W * H
            ],
            turn: 0,
            moved: vec![0; materials::WORDS],
            reacted: vec![0; materials::WORDS],
            blasts: Vec::new(),
        };
        for y in 0..H {
            for x in 0..W {
                if x < 4 || y < 4 || x >= W - 4 || y >= H - 4 {
                    a.cells[y * W + x].mat = Matter::Bedrock;
                    continue;
                }
                let ceiling = 35
                    + (x as f32 * 0.033)
                        .sin()
                        .mul_add(8., (x as f32 * 0.081).sin() * 4.) as i32;
                let floor = 145 + (x as f32 * 0.026).sin().mul_add(7., 0.) as i32;
                if (y as i32) > ceiling && (y as i32) < floor {
                    a.cells[y * W + x].mat = Matter::Air;
                } else if y > 40 && hash((x / 6 + y / 4 * 911) as u32 ^ seed) % 19 < 3 {
                    a.cells[y * W + x].mat = Matter::Soil;
                }
            }
        }
        a.rect(174, 110, 208, 146, Matter::Air);
        a.rect(390, 194, 70, 74, Matter::Air);
        a.rect(439, 135, 230, 194, Matter::Air);
        a.rect(658, 230, 213, 105, Matter::Air);
        a.rect(165, 120, 5, 130, Matter::Rock);
        a.rect(164, 145, 35, 4, Matter::Wood);
        for (x, y, w) in [
            (34, 126, 56),
            (118, 109, 29),
            (220, 185, 53),
            (305, 222, 45),
            (409, 230, 32),
            (485, 179, 54),
            (579, 224, 46),
            (709, 282, 45),
            (795, 308, 72),
        ] {
            a.rect(x, y, w, 3, Matter::Wood);
        }
        // Retaining walls are real material cells and can be breached.
        a.rect(196, 127, 4, 42, Matter::Rock);
        a.rect(265, 127, 4, 42, Matter::Rock);
        a.rect(196, 165, 73, 4, Matter::Rock);
        a.rect(200, 131, 65, 34, Matter::Water);
        a.rect(298, 128, 4, 28, Matter::Rock);
        a.rect(351, 128, 4, 28, Matter::Rock);
        a.rect(298, 152, 57, 4, Matter::Rock);
        a.rect(302, 137, 49, 15, Matter::Oil);
        a.rect(300, 125, 54, 2, Matter::Wood);
        a.rect(101, 83, 31, 13, Matter::Sand);
        a.rect(103, 97, 28, 2, Matter::Wood);
        a.rect(526, 294, 65, 30, Matter::Water);
        a.rect(524, 294, 3, 34, Matter::Rock);
        a.rect(590, 294, 3, 34, Matter::Rock);
        for (x, y) in [
            (159, 67),
            (275, 228),
            (480, 262),
            (634, 315),
            (749, 304),
            (832, 85),
        ] {
            // Three explicitly stepped crystal points, not a flat circular blob.
            for (dx, h) in [(-4_i32, 5_i32), (0, 8), (4, 4)] {
                for yy in -h..=h {
                    for xx in -3_i32..=3 {
                        if xx.abs() * h + yy.abs() * 3 <= h * 3 {
                            a.put(x + dx + xx, y + yy, Matter::Crystal);
                        }
                    }
                }
            }
        }
        for (x, y) in [
            (61, 117),
            (161, 130),
            (284, 240),
            (423, 220),
            (548, 160),
            (623, 310),
            (769, 270),
            (842, 294),
        ] {
            a.rect(x, y, 2, 8, Matter::Wood);
            a.put(x, y - 1, Matter::Fire);
        }
        a
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    pub axis: f32,
    pub jump: bool,
    pub thrust: bool,
    pub aim: V2,
    pub fire: bool,
    pub wand: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Playing,
    Dead,
    Escaped,
}
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub flight: crate::cave_wand::Flight,
    pub hit_mask: u128,
    pub pos: V2,
    pub vel: V2,
    pub life: f32,
    pub kind: u8,
    pub hostile: bool,
    pub damage: f32,
    pub bounced: u8,
}
#[derive(Clone, Copy, Debug)]
pub struct Mote {
    pub pos: V2,
    pub vel: V2,
    pub life: f32,
    pub kind: u8,
}
#[derive(Clone, Copy, Debug)]
pub struct Foe {
    /// Visual recovery starts only on a committed simulation attack.
    pub stagger: f32,
    pub poise_wait: f32,
    pub recovery: f32,
    pub coating: combat_materials::Coating,
    pub pos: V2,
    pub origin: V2,
    pub hp: f32,
    pub cooldown: f32,
    pub phase: f32,
    pub kind: u8,
    pub warning: f32,
    pub locked_aim: V2,
    pub flash: f32,
    pub memory: f32,
    pub last_seen: V2,
    pub waypoint: V2,
    pub rethink: f32,
}
pub struct Cave {
    pub fieldwork: fieldwork74::Fieldwork,
    pub engineering: engineering74::Engineering,
    pub journey: journey73::Journey,
    pub motion: journey73::Motion,
    pub depth: u32,
    pub run_seed: u32,
    pub world: crate::cave_world::World,
    pub field: Field,
    pub flora: flora::Flora,
    pub wands: [Wand; 3],
    pub flask: flask::Flask,
    pub offers: Vec<crate::cave_loot::Offer>,
    /// One previous wand, physically left at the last exchange on this floor.
    pub exchange: Option<(V2, Wand)>,
    pub wetness: f32,
    pub oil_coat: f32,
    pub blood_coat: f32,
    pub burning: f32,
    pub burn_tick: f32,
    pub last_damage: &'static str,
    pub shake: f32,
    pub pos: V2,
    pub vel: V2,
    pub aim: V2,
    pub hp: f32,
    pub mana: f32,
    pub fuel: f32,
    pub breath: f32,
    pub grounded: bool,
    pub facing_left: bool,
    pub invuln: f32,
    pub cooldown: f32,
    pub wand: usize,
    pub tick: u32,
    pub shots: Vec<Shot>,
    shot_scratch: Vec<Shot>,
    pub feedback: Feedback,
    pub motes: Vec<Mote>,
    pub foes: Vec<Foe>,
    pub relics: [bool; 3],
    pub gold: u32,
    pub outcome: Outcome,
    pub jump_buffer: f32,
    pub coyote: f32,
}
#[cfg(test)]
const RELICS: [V2; 3] = [
    V2 { x: 247., y: 111. },
    V2 { x: 511., y: 214. },
    V2 { x: 814., y: 291. },
];
#[cfg(test)]
const EXIT: V2 = V2 { x: 851., y: 298. };
impl Cave {
    pub fn new(seed: u32) -> Self {
        Self::new_for(seed, 1)
    }
    /// Deeper floors use the depth-aware planner and arrive in the bottom
    /// layer: the way onward is down, the surface is a full climb away.
    pub fn new_for(seed: u32, depth: u32) -> Self {
        let mut world = crate::cave_world::World::plan_for(seed, depth);
        let field = world.rasterize();
        // Chests are grounded to the actual carved field, not the authored
        // outline: pockets, settles and reserve cuts may lower the real floor
        // below it. Scan down for the first bearing cell, then lift just enough
        // that the full standing footprint around the chest stays clear.
        for c in &mut world.caches {
            let x = c.pos.x.round() as i32;
            let start = c.pos.y.round() as i32;
            let ground = (-6..36).map(|dy| start + dy).find(|&y| {
                field.get(x, y).solid() && field.get(x, y - 1) == crate::cave::Matter::Air
            });
            if let Some(y) = ground {
                let seat = (0..=6).find(|&lift| {
                    let py = y - 9 - lift;
                    (-3..=3).all(|dx| (py - 8..=py + 8).all(|yy| !field.get(x + dx, yy).solid()))
                });
                if let Some(lift) = seat {
                    c.pos.y = (y - 9 - lift) as f32;
                }
            }
        }
        let mut flora = flora::Flora::seed(&field, seed);
        if let Some(ancient) = ancient::seed(&world, &field) {
            flora.plants.push(ancient);
        }
        flora.remnants = crate::cave_world::nature::ruins::remnants(&world, &field);
        let pos = world.spawn;
        let foes = world
            .enemy_spawns
            .clone()
            .into_iter()
            .enumerate()
            .map(|(i, (p, kind))| Foe {
                stagger: 0.,
                poise_wait: 0.,
                recovery: 0.,
                coating: Default::default(),
                pos: p,
                origin: p,
                hp: creatures::health(kind),
                cooldown: tempo::first_shot_delay(i),
                phase: i as f32,
                kind,
                warning: 0.,
                locked_aim: V2::new(-1., 0.),
                flash: 0.,
                memory: 0.,
                last_seen: p,
                waypoint: p,
                rethink: (i % 6) as f32 * STEP,
            })
            .collect();
        let offers = crate::cave_loot::generate(&world);
        Self {
            fieldwork: Default::default(),
            engineering: Default::default(),
            journey: Default::default(),
            motion: Default::default(),
            depth: 1,
            run_seed: seed,
            offers,
            exchange: None,
            flora,
            world,
            field,
            wands: std::array::from_fn(Wand::starter),
            flask: flask::Flask::default(),
            wetness: 0.,
            oil_coat: 0.,
            blood_coat: 0.,
            burning: 0.,
            burn_tick: 0.,
            last_damage: "",
            shake: 0.,
            pos,
            vel: V2::ZERO,
            aim: V2::new(1., 0.),
            hp: 100.,
            mana: 100.,
            fuel: 100.,
            breath: 100.,
            grounded: false,
            facing_left: false,
            invuln: 0.,
            cooldown: 0.,
            wand: 0,
            tick: 0,
            shots: Vec::with_capacity(SHOT_CAP),
            shot_scratch: Vec::with_capacity(SHOT_CAP),
            feedback: Feedback::default(),
            motes: Vec::new(),
            foes,
            relics: [false; 3],
            gold: 0,
            outcome: Outcome::Playing,
            jump_buffer: 0.,
            coyote: 0.,
        }
    }
    #[cfg(test)]
    fn fixture(seed: u32) -> Self {
        let mut c = Self::new(seed);
        c.field = Field::fixture(seed);
        c.flora = flora::Flora::default();
        c.pos = V2::new(55., 115.);
        c.world.spawn = c.pos;
        c.world.benches = vec![c.pos];
        c.world.seals = RELICS;
        c.world.exit = EXIT;
        c.world.caches.clear();
        c.offers.clear();
        c.world.rested = [true; 3];
        c.foes[1].kind = 1;
        c
    }
    pub fn can_edit(&self) -> bool {
        self.world.benches.iter().any(|p| {
            (self.pos - *p).length_sq() < 28_f32.powi(2)
                && flask::visible(&self.field, self.pos, *p)
        }) && self.outcome == Outcome::Playing
    }
    pub fn edit_rune(&mut self, wand: usize, slot: usize) -> bool {
        if !self.can_edit() || wand >= 3 || slot >= 3 {
            return false;
        }
        let r = self.wands[wand].deck[slot].next();
        self.set_rune(wand, slot, r)
    }
    pub fn swap_runes(&mut self, wand: usize, a: usize, b: usize) -> bool {
        if !self.can_edit() || wand >= self.wands.len() {
            return false;
        }
        let old = self.wands[wand].deck;
        if !self.wands[wand].swap_slots(a, b) {
            return false;
        }
        self.engineering.remember(wand, old);
        self.fieldwork.tasks |= 32;
        self.sync_wand();
        true
    }
    pub fn blocked(&self, pos: V2) -> bool {
        for y in (pos.y - 8.).floor() as i32..=(pos.y + 8.).floor() as i32 {
            for x in (pos.x - 3.).floor() as i32..=(pos.x + 3.).floor() as i32 {
                if self.field.get(x, y).solid() {
                    return true;
                }
            }
        }
        false
    }
    fn hurt_as(&mut self, n: f32, cause: &'static str) {
        if !n.is_finite() || n <= 0. {
            return;
        }
        if self.invuln <= 0. && self.outcome == Outcome::Playing {
            self.last_damage = cause;
            self.hurt(n);
        }
    }
    fn hurt(&mut self, n: f32) {
        if !n.is_finite() || n <= 0. {
            return;
        }
        if self.invuln <= 0. && self.outcome == Outcome::Playing {
            self.motion.hurt = 0.24;
            self.feedback.push(self.pos, CueKind::Damage);
            self.fieldwork.log(
                self.depth,
                self.journey.ticks,
                fieldwork74::Event::Damage(self.last_damage),
            );
            self.hp = (self.hp - n).max(0.);
            self.invuln = 0.5;
            self.spawn_blood(self.pos, 2);
            if self.hp <= 0. {
                self.outcome = Outcome::Dead;
            }
        }
    }
    /// Noita-style bleeding: a bounded splash of liquid blood into open air.
    pub fn spawn_blood(&mut self, at: V2, n: usize) {
        if !at.finite() {
            return;
        }
        let (x0, y0) = (at.x.floor() as i32, at.y.floor() as i32);
        for k in 0..n {
            let h = hash(self.tick ^ (k as u32 * 977) ^ x0 as u32);
            let x = x0 + (h % 5) as i32 - 2;
            let y = y0 - ((h >> 6) % 3) as i32;
            if self.field.get(x, y) == Matter::Air {
                self.field.put(x, y, Matter::Blood);
            }
        }
    }
    pub fn spark(&mut self, pos: V2, kind: u8, n: usize) {
        for k in 0..n {
            if self.motes.len() >= MOTE_CAP {
                break;
            }
            let h = hash(self.tick.wrapping_mul(71) ^ (k as u32 * 313));
            self.motes.push(Mote {
                pos,
                vel: if kind == 2 {
                    V2::new((h % 9) as f32 - 4., 14. + ((h >> 8) % 14) as f32)
                } else {
                    V2::new((h % 101) as f32 / 5. - 10., -(((h >> 8) % 70) as f32) / 5.)
                },
                life: 0.3 + ((h >> 16) % 80) as f32 / 100.,
                kind,
            });
        }
    }
    pub fn step(&mut self, c: Controls) {
        self.step_with_flask(c, flask::Action::None);
    }
    pub fn step_with_flask(&mut self, mut c: Controls, action: flask::Action) {
        if action != flask::Action::None {
            c.fire = false;
        }
        if self.outcome != Outcome::Playing {
            return;
        }
        let before_position = self.pos;
        let old_medium = self
            .field
            .get(self.pos.x.floor() as i32, self.pos.y.floor() as i32);
        let old_liquid = old_medium.liquid();
        self.feedback.tick(STEP);
        self.recover_overlap();
        let was_grounded = self.grounded;
        let fall_speed = self.vel.y;
        self.tick = self.tick.wrapping_add(1);
        self.invuln = (self.invuln - STEP).max(0.);
        self.cooldown = (self.cooldown - STEP).max(0.);
        self.wand = c.wand.min(2);
        self.shake = (self.shake - STEP * 4.).max(0.);
        for wand in &mut self.wands {
            wand.tick(STEP);
        }
        self.mana = self.wands[self.wand].mana;
        let target = if c.aim.finite() && c.aim.length_sq() > 0.01 {
            c.aim.normalized()
        } else {
            self.aim
        };
        self.aim = target;
        self.facing_left = target.x < 0.;
        self.fieldwork_actions();
        let axis = if c.axis.is_finite() {
            c.axis.clamp(-1., 1.)
        } else {
            0.
        };
        let slippery = self.oil_coat >= combat_materials::ACTIVE && self.grounded;
        let response = if slippery {
            tempo::RESPONSE * 0.25
        } else {
            tempo::RESPONSE
        };
        let speed = tempo::WALK * if self.burning > 0. { 1.15 } else { 1. };
        self.vel.x += (axis * speed - self.vel.x) * (STEP * response).min(1.);
        self.jump_buffer = (self.jump_buffer - STEP).max(0.);
        if c.jump {
            self.jump_buffer = 0.14;
        }
        self.coyote = (self.coyote - STEP).max(0.);
        if self.grounded {
            self.coyote = 0.12;
            // Keep established support regeneration, including a tank bottom.
            // Removing it strands low-fuel swimmers and regresses existing routes.
            self.fuel = (self.fuel + STEP * 80.).min(100.);
        }
        if self.jump_buffer > 0. && self.coyote > 0. {
            self.vel.y = -tempo::JUMP;
            self.grounded = false;
            self.jump_buffer = 0.;
            self.coyote = 0.;
        }
        self.vel.y = (self.vel.y + STEP * tempo::GRAVITY).min(tempo::FALL);
        let thrust_used = c.thrust && self.fuel > 0. && !old_liquid;
        if thrust_used {
            self.vel.y = (self.vel.y - STEP * tempo::THRUST).max(-tempo::FLIGHT);
            self.fuel = (self.fuel - STEP * 40.).max(0.);
            if self.tick.is_multiple_of(3) {
                self.spark(self.pos + V2::new(0., 6.), 2, 1);
            }
        }
        let wet = self
            .field
            .get(self.pos.x as i32, self.pos.y as i32)
            .liquid();
        if wet {
            self.vel.x *= 0.88;
            self.vel.y = (self.vel.y * 0.88 - 2.).max(-42.);
            if c.thrust {
                self.vel.y = -tempo::SWIM;
            }
        }
        let head = self.field.get(self.pos.x as i32, (self.pos.y - 5.) as i32);
        let drain = Self::breath_drain(head);
        if drain > 0. {
            self.breath = (self.breath - STEP * drain).max(0.);
            if self.breath <= 0. {
                self.hurt_as(5., "НЕХВАТКА ВОЗДУХА");
            }
        } else {
            self.breath = (self.breath + STEP * 65.).min(100.);
        }
        let walk_y = self.pos.y;
        // Substeps shorter than half a cell prevent high-speed wall tunnelling.
        for dim in 0..2 {
            let delta = if dim == 0 {
                self.vel.x * STEP
            } else {
                self.vel.y * STEP
            };
            let steps = (delta.abs() / 0.45).ceil().max(1.) as usize;
            for _ in 0..steps {
                let mut p = self.pos;
                if dim == 0 {
                    p.x += delta / steps as f32;
                } else {
                    p.y += delta / steps as f32;
                }
                if self.blocked(p) {
                    if dim == 0
                        && !c.thrust
                        && !c.jump
                        && let Some(step) = self.walk_curb(p)
                    {
                        self.pos = step;
                        continue;
                    }
                    if dim == 0 {
                        self.vel.x = 0.;
                    } else {
                        if delta > 0. {
                            self.grounded = true;
                        }
                        self.vel.y = 0.;
                    }
                    break;
                } else {
                    self.pos = p;
                    if dim == 1 {
                        self.grounded = false;
                    }
                }
            }
        }
        if was_grounded && !c.thrust && !c.jump {
            self.walk_snap(walk_y);
        }
        if self.grounded && !was_grounded && fall_speed > 35. {
            let at = self.pos + V2::new(0., 8.);
            self.feedback.push_context(
                at,
                CueKind::Land,
                journey73::support(&self.field, at),
                V2::new(self.vel.x, fall_speed),
            );
        }
        if [0., -5.].iter().any(|dy| {
            self.field
                .scalding(self.pos.x as i32, (self.pos.y + dy) as i32)
        }) {
            self.hurt_as(2., "ГОРЯЧИЙ ПАР");
        }
        if [(-3., 8.), (3., 8.), (0., 0.)].iter().any(|&(dx, dy)| {
            let x = (self.pos.x + dx) as i32;
            let y = (self.pos.y + dy) as i32;
            !self.field.hot(x, y) && self.field.heat_at(x, y) >= thermal::CONTACT
        }) {
            self.hurt_as(2., "ГОРЯЧАЯ СРЕДА");
        }
        let heat = [(-3., 5.), (3., 5.), (0., 0.)].iter().any(|&(x, y)| {
            self.field
                .hot((self.pos.x + x) as i32, (self.pos.y + y) as i32)
        });
        let surface_contact = combat_materials::Contact::body(&self.field, self.pos, 8);
        // Observe the same pre-material-tick footprint that actually applied coating.
        if surface_contact.water {
            self.journey.observe(Matter::Water, false);
        }
        if surface_contact.oil {
            self.journey.observe(Matter::Oil, false);
        }
        if surface_contact.lava {
            self.journey.observe(Matter::Lava, false);
        }
        if surface_contact.acid {
            self.journey.observe(Matter::Acid, false);
        }
        if surface_contact.sludge {
            self.journey.observe(Matter::Sludge, false);
        }
        if surface_contact.alcohol {
            self.journey.observe(Matter::Alcohol, false);
        }
        let water = surface_contact.water;
        let oil = surface_contact.oil;
        let mut coating = combat_materials::Coating {
            wet: self.wetness,
            oil: self.oil_coat,
            blood: self.blood_coat,
            burning: self.burning,
        };
        coating.surface_tick(
            combat_materials::Contact {
                water,
                oil,
                ignites: heat,
                submerged: surface_contact.submerged,
                lava: surface_contact.lava,
                acid: surface_contact.acid,
                sludge: surface_contact.sludge,
                alcohol: surface_contact.alcohol,
                blood: surface_contact.blood,
                ..Default::default()
            },
            0,
        );
        if self.burning > 0.
            && coating.burning <= 0.
            && (surface_contact.water || surface_contact.submerged)
        {
            self.fieldwork.tasks |= 8;
        }
        self.wetness = coating.wet;
        self.oil_coat = coating.oil;
        self.blood_coat = coating.blood;
        self.burning = coating.burning;
        // Noita-style chemical contact: lava always ignites and burns hard,
        // acid corrodes, toxic sludge poisons. Water washes all coatings.
        if surface_contact.lava {
            self.hurt_as(6., "ЛАВА");
        } else if surface_contact.acid && self.tick.is_multiple_of(2) {
            self.hurt_as(1.5, "КИСЛОТА");
        } else if surface_contact.sludge && self.tick.is_multiple_of(3) {
            self.hurt_as(0.6, "ЖИЖА");
        }
        if self.burning > 0. {
            self.oil_coat = (self.oil_coat - STEP * 0.15).max(0.);
            self.burning = (self.burning - STEP).max(0.);
            self.burn_tick -= STEP;
            if self.burn_tick <= 0. {
                self.hurt_as(if self.oil_coat > 0.1 { 5. } else { 3. }, "ГОРЕНИЕ");
                self.burn_tick = 0.65;
            }
            if self.tick.is_multiple_of(4) {
                self.spark(self.pos + V2::new(0., 4.), 1, 1);
            }
        } else {
            self.burn_tick = 0.;
        }
        if c.fire
            && self.outcome == Outcome::Playing
            && let Some(cast) =
                self.wands[self.wand].cast_with_capacity(SHOT_CAP.saturating_sub(self.shots.len()))
        {
            self.motion.cast = 0.18;
            self.journey.casts = self.journey.casts.saturating_add(1);
            self.feedback
                .push_context(self.pos + target * 2., CueKind::Cast, Matter::Air, target);
            for (i, projectile) in cast.projectiles().iter().enumerate() {
                let angle = (i as f32 - (cast.count - 1) as f32 * 0.5) * cast.spread;
                let dir = V2::new(
                    target.x * angle.cos() - target.y * angle.sin(),
                    target.x * angle.sin() + target.y * angle.cos(),
                );
                self.shots.push(Shot {
                    pos: self.pos + dir * 2.,
                    vel: dir * projectile.speed,
                    life: projectile.life,
                    kind: projectile.kind,
                    hostile: false,
                    damage: projectile.damage,
                    bounced: 0,
                    flight: projectile.flight,
                    hit_mask: 0,
                });
            }
            self.vel = self.vel - target * cast.recoil;
            self.spark(
                self.pos + target * 8.,
                if cast.projectiles().iter().any(|p| p.kind == 1) {
                    1
                } else {
                    0
                },
                3,
            );
        }
        self.mana = self.wands[self.wand].mana;
        self.cooldown = self.wands[self.wand].wait();
        // Double-buffer capacity survives every simulation step: no per-tick reallocation.
        std::mem::swap(&mut self.shots, &mut self.shot_scratch);
        let mut shots = std::mem::take(&mut self.shot_scratch);
        for mut shot in shots.drain(..) {
            shot.life -= STEP;
            spells72::accelerate(&self.field, &self.foes, &mut shot);
            if shot.kind == 2 {
                shot.vel.y += STEP * 78.;
            }
            if self
                .field
                .get(shot.pos.x as i32, shot.pos.y as i32)
                .liquid()
            {
                shot.vel = shot.vel * 0.94;
            }
            let delta = shot.vel * STEP;
            let n = (delta.length() / 0.4).ceil().max(1.) as usize;
            let mut hit = false;
            let mut blood_at: Option<V2> = None;
            for _ in 0..n {
                let previous = shot.pos;
                let next = previous + delta * (1. / n as f32);
                if shot.kind == 5 && !shot.hostile {
                    spells72::dig(&mut self.field, next);
                }
                let m = self.field.get(next.x as i32, next.y as i32);
                // Legacy plain Spark is a point-cell particle. Preserve its
                // established excavation contact; hostile/physical/flight-modified
                // shots use the conservative entered-cell sweep. ALL actor hits
                // independently retain the strict short contact supercover.
                let swept = shot.hostile || shot.kind != 0 || shot.flight != Default::default();
                let obstructed =
                    m.solid() || swept && spells72::obstruction(&self.field, previous, next);
                if obstructed && !shot.hostile && shot.flight.bounces > shot.bounced {
                    spells72::bounce(&self.field, &mut shot, next);
                    break;
                }
                if obstructed && shot.kind == 2 && !shot.hostile {
                    // Timed charge: material collision bounces, does not explode early.
                    if self.field.get(next.x as i32, previous.y as i32).solid() {
                        shot.vel.x = -shot.vel.x * 0.48;
                    }
                    if self.field.get(previous.x as i32, next.y as i32).solid() {
                        shot.vel.y = -shot.vel.y * 0.42;
                        shot.vel.x *= 0.75;
                    }
                    if self.field.get(next.x as i32, previous.y as i32) == Matter::Air
                        && self.field.get(previous.x as i32, next.y as i32) == Matter::Air
                    {
                        shot.vel = shot.vel * (-0.4);
                    }
                    shot.bounced = shot.bounced.saturating_add(1);
                    break;
                }
                shot.pos = next;
                // Terrain occludes actor hits, even if an actor grazes a wall.
                if obstructed {
                    // Preserve the established surface impact cell for a real
                    // solid endpoint. A corner-only block stays on the near side.
                    shot.pos = if m.solid() {
                        next
                    } else {
                        // A corner-only collision hits its touching solid face,
                        // not the air before it: keep excavation energy on that
                        // surface without admitting any actor hit beyond cover.
                        let side_x = V2::new(next.x, previous.y);
                        let side_y = V2::new(previous.x, next.y);
                        if self
                            .field
                            .get(side_x.x.floor() as i32, side_x.y.floor() as i32)
                            .solid()
                        {
                            side_x
                        } else if self
                            .field
                            .get(side_y.x.floor() as i32, side_y.y.floor() as i32)
                            .solid()
                        {
                            side_y
                        } else {
                            previous
                        }
                    };
                    hit = true;
                    break;
                }
                if shot.kind != 2 && self.flora.hit(next, shot.kind == 1, shot.vel.x * 0.3) {
                    hit = true;
                    break;
                }
                if shot.hostile {
                    if (self.pos - shot.pos).length_sq() < 35.
                        && flask::visible(&self.field, shot.pos, self.pos)
                    {
                        self.hurt_as(shot.damage, "СНАРЯД");
                        hit = true;
                    }
                } else if shot.kind != 2 {
                    for (foe_index, foe) in self.foes.iter_mut().enumerate() {
                        if foe.hp > 0.
                            && (foe_index >= 128 || shot.hit_mask & (1u128 << foe_index) == 0)
                            && (foe.pos - shot.pos).length_sq() < 24.
                            && flask::visible(&self.field, shot.pos, foe.pos)
                        {
                            creatures::impact(foe, shot.damage);
                            foe.hp -= shot.damage;
                            blood_at.get_or_insert(shot.pos);
                            if shot.kind == 1 {
                                foe.coating.heat_hit(foe.kind, 1.);
                            }
                            foe.flash = 0.24;
                            self.feedback.push_context(
                                shot.pos,
                                CueKind::Hit,
                                Matter::Air,
                                shot.vel,
                            );
                            if shot.flight.pierce > 0 && foe_index < 128 {
                                shot.hit_mask |= 1u128 << foe_index;
                                shot.flight.pierce -= 1;
                            } else {
                                hit = true;
                            }
                            break;
                        }
                    }
                    if shot.kind == 1 && m == Matter::Oil {
                        hit = true;
                    }
                    if shot.kind == 1 && m == Matter::Water {
                        // The hot impact below admits heat; no direct phase/energy bypass.
                        hit = true;
                    }
                }
                if hit {
                    break;
                }
            }
            if hit || shot.life <= 0. {
                if !shot.hostile && shot.kind != 5 && (hit || shot.kind == 2) {
                    self.blast_with_damage(
                        shot.pos,
                        match shot.kind {
                            2 => 14,
                            1 => 4,
                            _ => 3,
                        },
                        shot.kind != 0,
                        if shot.kind == 2 {
                            shot.damage / 32.
                        } else {
                            1.
                        },
                    );
                } else {
                    self.spark(shot.pos, if shot.hostile { 3 } else { 0 }, 4);
                }
            } else if self.shots.len() < SHOT_CAP {
                self.shots.push(shot);
            }
            if let Some(at) = blood_at {
                self.spawn_blood(at, 3);
            }
        }
        self.shot_scratch = shots;
        let mut damage = false;
        let mut deaths = Vec::new();
        for (i, foe) in self.foes.iter_mut().enumerate() {
            if foe.hp <= 0. {
                deaths.push(i);
                continue;
            }
            if !ecology::awake(foe.pos, self.pos) {
                continue;
            }
            foe.recovery = (foe.recovery - STEP).max(0.);
            foe.flash = (foe.flash - STEP).max(0.);
            let contact = combat_materials::Contact::sample(&self.field, foe.pos);
            let buried = contact.buried;
            let risk = contact.risk;
            let injury = foe.coating.tick(contact, foe.kind);
            if injury > 0. {
                foe.hp -= injury;
                if contact.buried || contact.risk >= 4 || self.tick.is_multiple_of(8) {
                    foe.flash = 0.12;
                }
            }
            if foe.hp <= 0. {
                deaths.push(i);
                continue;
            }
            if buried {
                // Falling grains can occupy a previously clear body. Do not
                // phase out, clear the terrain or attack from inside it.
                foe.warning = 0.;
                foe.cooldown = 0.65;
                ecology::perceive(foe, self.pos, false);
                continue;
            }
            foe.stagger = (foe.stagger - STEP).max(0.);
            foe.poise_wait = (foe.poise_wait - STEP).max(0.);
            if foe.stagger > 0. {
                foe.warning = 0.;
                foe.cooldown = foe.cooldown.max(0.65);
                continue;
            }
            foe.phase += STEP;
            let visible = (self.pos - foe.pos).length_sq() < 150_f32.powi(2)
                && sight::clear(&self.field, foe.pos, self.pos);
            ecology::perceive(foe, self.pos, visible);
            if foe.coating.on_fire() {
                foe.warning = 0.;
                foe.cooldown = foe.cooldown.max(0.65);
            }
            if risk >= 4 && foe.warning > 0. {
                foe.warning = 0.;
                foe.cooldown = 0.65;
            }
            if foe.kind >= 2 {
                creatures::step(
                    &self.field,
                    foe,
                    self.pos,
                    visible && risk < 4 && !foe.coating.on_fire(),
                    &mut self.shots,
                );
                let to = self.pos - foe.pos;
                if to.length_sq() < 65. && sight::clear(&self.field, foe.pos, self.pos) {
                    damage = true;
                }
                continue;
            }
            let intent = foe_drift(foe, self.pos, visible);
            let goal = if !visible && foe.memory > 0. {
                foe.last_seen
            } else {
                foe.pos + intent.normalized() * 24.
            };
            if !(foe.kind == 1 && foe.warning > 0.) {
                ecology::steer(&self.field, foe, goal);
            }
            // Re-evaluate after movement: no one-frame shot/contact around a corner.
            let to = self.pos - foe.pos;
            let near =
                to.length_sq() < 150_f32.powi(2) && sight::clear(&self.field, foe.pos, self.pos);
            if to.length_sq() < 65. && near {
                damage = true;
            }
            foe.cooldown -= STEP;
            if foe.kind == 1 && !foe.coating.on_fire() {
                if foe.warning > 0. {
                    foe.warning -= STEP;
                    if !near {
                        foe.warning = 0.;
                        foe.cooldown = 0.65;
                    } else if foe.warning <= 0. && self.shots.len() < SHOT_CAP {
                        foe.cooldown = 1.8;
                        foe.recovery = 0.24;
                        self.shots.push(Shot {
                            pos: foe.pos,
                            vel: foe.locked_aim * 55.,
                            kind: 0,
                            hostile: true,
                            life: 2.6,
                            damage: 9.,
                            bounced: 0,
                            flight: Default::default(),
                            hit_mask: 0,
                        });
                    }
                } else if near && foe.cooldown <= 0. {
                    foe.warning = 0.6;
                    foe.locked_aim = to.normalized();
                }
            }
        }
        if damage {
            self.hurt_as(8., "КАСАНИЕ ВРАГА");
        }
        for i in deaths.into_iter().rev() {
            let foe = self.foes.remove(i);
            for shot in &mut self.shots {
                shot.hit_mask = spells72::remove_target(shot.hit_mask, i);
            }
            self.journey.kills = self.journey.kills.saturating_add(1);
            self.journey.known |= 1 << 7;
            self.fieldwork.log(
                self.depth,
                self.journey.ticks,
                fieldwork74::Event::Defeated(foe.kind),
            );
            self.fieldwork.defeated[foe.kind.min(4) as usize] =
                self.fieldwork.defeated[foe.kind.min(4) as usize].saturating_add(1);
            self.gold = self.gold.saturating_add(8);
            self.spark(foe.pos, 4, 10);
            self.spawn_blood(foe.pos, 4);
        }
        let seals = self.world.seals;
        for (i, r) in seals.iter().enumerate() {
            if self.outcome == Outcome::Playing
                && !self.relics[i]
                && (self.pos - *r).length_sq() < 100.
                && self.field.line_clear(self.pos, *r)
            {
                self.fieldwork.log(
                    self.depth,
                    self.journey.ticks,
                    fieldwork74::Event::Seal(i as u8),
                );
                self.relics[i] = true;
                self.journey.seals = self.journey.seals.saturating_add(1);
                self.feedback.push(*r, CueKind::Seal);
                self.hp = (self.hp + 15.).min(100.);
                self.spark(*r, 4, 20);
            }
        }
        if self.outcome == Outcome::Playing
            && self.relics.iter().all(|v| *v)
            && (self.pos - self.world.exit).length_sq() < 144.
            && self.field.line_clear(self.pos, self.world.exit)
        {
            self.outcome = Outcome::Escaped;
        }
        self.world.discover(self.pos);
        if self.outcome == Outcome::Playing {
            for c in &mut self.world.caches {
                if !c.taken
                    && (self.pos - c.pos).length_sq() < 12_f32.powi(2)
                    && self.field.line_clear(self.pos, c.pos)
                {
                    c.taken = true;
                    self.journey.caches = self.journey.caches.saturating_add(1);
                    self.feedback.push(c.pos, CueKind::Cache);
                    self.gold = self.gold.saturating_add(10);
                    self.hp = (self.hp + 12.).min(100.);
                }
            }
            for (i, p) in self.world.seals.iter().enumerate() {
                if !self.world.rested[i]
                    && (self.pos - *p).length_sq() < 18_f32.powi(2)
                    && self.field.line_clear(self.pos, *p)
                {
                    self.fieldwork
                        .log(self.depth, self.journey.ticks, fieldwork74::Event::Refuge);
                    self.world.rested[i] = true;
                    self.journey.rests = self.journey.rests.saturating_add(1);
                    self.feedback.push(*p, CueKind::Rest);
                    self.hp = (self.hp + 25.).min(100.);
                    self.wetness = 0.;
                    self.oil_coat = 0.;
                    self.burning = 0.;
                    for w in &mut self.wands {
                        w.mana = w.maximum;
                    }
                }
            }
        }
        self.fieldwork_refuge();
        for p in &mut self.motes {
            p.life -= STEP;
            let next = p.pos + p.vel * STEP;
            // Cosmetic motion has no mass/heat/gameplay side effects.
            if !flask::visible(&self.field, p.pos, next) {
                p.life = 0.;
            } else {
                p.pos = next;
            }
            p.vel.y += STEP * 18.;
        }
        self.motes.retain(|v| v.life > 0.);
        self.flask_tick(action);
        self.field.tick(self.pos);
        self.detonate_gunpowder();
        self.flora
            .tick(&mut self.field, self.pos, self.vel, self.tick);
        // Moving sand must not permanently pin an actor inside a solid cell.
        // Displace the actor, never delete or conjure material to unstick it.
        if self.blocked(self.pos) {
            let mut free = None;
            'search: for d in 1..=24 {
                for offset in [
                    V2::new(0., -(d as f32)),
                    V2::new(-(d as f32), 0.),
                    V2::new(d as f32, 0.),
                    V2::new(0., d as f32),
                ] {
                    let p = self.pos + offset;
                    if !self.blocked(p) {
                        free = Some(p);
                        break 'search;
                    }
                }
            }
            if let Some(p) = free {
                self.pos = p;
                self.vel = V2::ZERO;
            } else {
                self.hurt_as(3., "ЗАВАЛ");
            }
        }
        self.mana = self.wands[self.wand].mana;
        self.cooldown = self.wands[self.wand].wait();
        self.journey_tick(before_position, was_grounded, old_medium, thrust_used);
        self.fieldwork_tick();
    }
}

/// Deterministic intent; material collision and LOS remain authoritative.
fn foe_drift(foe: &Foe, hero: V2, near: bool) -> V2 {
    if foe.kind == 1 && foe.warning > 0. {
        return V2::ZERO;
    }
    let delta = if near {
        let to = hero - foe.pos;
        if foe.kind == 1 {
            if to.length_sq() < 48_f32.powi(2) {
                to * (-1.)
            } else if to.length_sq() > 80_f32.powi(2) {
                to
            } else {
                V2::ZERO
            }
        } else {
            to
        }
    } else {
        foe.origin + V2::new((foe.phase * 1.2).sin() * 17., (foe.phase * 1.7).sin() * 8.) - foe.pos
    };
    delta.normalized() * STEP * tempo::foe_speed(foe.kind)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_spawn_is_stable_and_not_under_attack() {
        for seed in [0, 1, 41, 42, u32::MAX] {
            let mut c = Cave::new(seed);
            let pos = c.pos;
            assert!(!c.blocked(pos));
            for _ in 0..90 {
                c.step(Controls::default());
            }
            assert_eq!(c.hp, 100., "seed{seed}");
            assert!(c.grounded);
            assert!(!c.blocked(c.pos));
            assert!((c.pos - pos).length_sq() < 36.);
        }
    }
    #[test]
    fn generated_refuges_allow_edits_and_refresh_only_once() {
        let mut c = Cave::new(15);
        c.foes.clear();
        c.pos = c.world.seals[0];
        c.hp = 40.;
        c.wands[0].mana = 0.;
        assert!(c.can_edit());
        c.step(Controls::default());
        assert_eq!(c.hp, 80.);
        assert_eq!(c.wands[0].mana, c.wands[0].maximum);
        c.hp = 50.;
        c.wands[0].mana = 0.;
        c.step(Controls::default());
        assert_eq!(c.hp, 50.);
        assert!(c.wands[0].mana < 1.);
    }
    #[test]
    fn generated_cache_is_single_use() {
        let mut c = Cave::new(15);
        c.foes.clear();
        c.pos = c.world.caches[0].pos;
        c.hp = 30.;
        c.step(Controls::default());
        assert_eq!(c.hp, 42.);
        assert_eq!(c.gold, 10);
        c.step(Controls::default());
        assert_eq!(c.hp, 42.);
        assert_eq!(c.gold, 10);
    }
    #[test]
    fn generated_goals_not_legacy_coordinates() {
        let mut c = Cave::new(15);
        c.foes.clear();
        assert_ne!(c.world.exit, EXIT);
        c.pos = c.world.exit;
        c.step(Controls::default());
        assert_eq!(c.outcome, Outcome::Playing);
        c.relics = [true; 3];
        c.step(Controls::default());
        assert_eq!(c.outcome, Outcome::Escaped);
    }
    #[test]
    fn generated_same_seed_same_gameplay_not_only_layout() {
        let mut a = Cave::new(778);
        let mut b = Cave::new(778);
        for _ in 0..90 {
            let v = Controls {
                axis: 1.,
                fire: true,
                aim: V2::new(1., 0.),
                ..Default::default()
            };
            a.step(v);
            b.step(v);
        }
        assert_eq!(a.pos, b.pos);
        assert_eq!(a.hp, b.hp);
        assert_eq!(a.field.cells, b.field.cells);
        assert_eq!(a.world.visited, b.world.visited);
    }

    #[test]
    fn spark_hit_is_not_double_counted_as_blast_damage() {
        let mut c = Cave::fixture(41);
        let mut f = c.foes[0];
        f.hp = 18.; // isolate damage accounting from generated role health
        f.pos = V2::new(80., 110.);
        f.origin = f.pos;
        c.foes = vec![f];
        c.shots.push(Shot {
            pos: f.pos,
            vel: V2::ZERO,
            life: 1.,
            kind: 0,
            hostile: false,
            damage: 9.,
            bounced: 0,
            flight: Default::default(),
            hit_mask: 0,
        });
        c.step(Controls::default());
        assert_eq!(c.foes.len(), 1);
        assert_eq!(c.foes[0].hp, 9.);
        c.blast(c.foes[0].pos, 3, false);
        assert_eq!(c.foes[0].hp, 9.);
    }
    #[test]
    fn bomb_bounces_without_early_explosion() {
        let mut c = Cave::fixture(41);
        c.foes.clear();
        c.field.rect(75, 90, 3, 40, Matter::Bedrock);
        c.shots.push(Shot {
            pos: V2::new(70., 110.),
            vel: V2::new(70., 0.),
            life: 1.45,
            kind: 2,
            hostile: false,
            damage: 32.,
            bounced: 0,
            flight: Default::default(),
            hit_mask: 0,
        });
        for _ in 0..6 {
            c.step(Controls::default());
        }
        assert_eq!(c.shots.len(), 1);
        assert!(c.shots[0].bounced > 0);
        assert_eq!(c.shake, 0.);
        for _ in 0..45 {
            c.step(Controls::default());
        }
        assert!(c.shots.is_empty());
    }
    #[test]
    fn water_extinguishes_and_washes_oil_coat() {
        let mut c = Cave::fixture(41);
        c.foes.clear();
        c.burning = 4.;
        c.oil_coat = 1.;
        c.field.rect(48, 103, 15, 23, Matter::Water);
        c.step(Controls::default());
        assert_eq!(c.burning, 0.);
        assert_eq!(c.wetness, 1.);
        assert!(c.oil_coat < 1.);
        assert_eq!(c.hp, 100.);
    }
    #[test]
    fn wet_coating_prevents_ignition() {
        let mut c = Cave::fixture(41);
        c.foes.clear();
        c.wetness = 1.;
        c.field.put(55, 115, Matter::Fire);
        c.step(Controls::default());
        assert_eq!(c.burning, 0.);
        assert_eq!(c.hp, 100.);
    }
    #[test]
    fn oily_actor_burns_longer() {
        let mut a = Cave::fixture(41);
        a.field.put(55, 115, Matter::Fire);
        a.step(Controls::default());
        let mut b = Cave::fixture(41);
        b.oil_coat = 1.;
        b.field.put(55, 115, Matter::Fire);
        b.step(Controls::default());
        assert!(b.burning > a.burning + 2.);
        assert!(b.hp < a.hp);
    }
    #[test]
    fn steam_condenses_but_smoke_does_not_create_water() {
        let mut f = Field::empty();
        f.put(30, 30, Matter::Steam);
        f.put(40, 30, Matter::Smoke);
        f.cells[30 * W + 30].heat = 0;
        f.cells[30 * W + 40].life = 1;
        f.tick(V2::new(35., 30.));
        assert_eq!(f.get(30, 30), Matter::Water);
        assert_eq!(f.get(40, 30), Matter::Air);
    }
    #[test]
    fn boiling_does_not_duplicate_water_mass() {
        let mut f = Field::empty();
        f.rect(19, 19, 4, 4, Matter::Bedrock);
        f.put(20, 20, Matter::Water);
        f.put(21, 20, Matter::Fire);
        f.tick(V2::new(20., 20.));
        assert_eq!(
            f.cells
                .iter()
                .filter(|c| matches!(c.mat, Matter::Water | Matter::Steam))
                .count(),
            1
        );
    }
    #[test]
    fn fire_cannot_cascade_down_a_row_in_one_tick() {
        let mut f = Field::empty();
        f.rect(21, 80, 100, 1, Matter::Wood);
        f.put(20, 80, Matter::Fire);
        for step in 1..=20 {
            f.tick(V2::new(60., 80.));
            for x in 21..121 {
                if f.get(x, 80) == Matter::Fire {
                    assert!(x <= 20 + step);
                }
            }
        }
    }
    #[test]
    fn wall_occludes_enemy_sight_and_charge() {
        let mut c = Cave::fixture(41);
        let mut f = c.foes[1];
        f.pos = V2::new(85., 113.);
        f.origin = f.pos;
        f.cooldown = 0.;
        c.foes = vec![f];
        c.field.rect(70, 37, 4, 100, Matter::Bedrock);
        for _ in 0..60 {
            c.step(Controls::default());
        }
        assert!(!c.field.line_clear(c.foes[0].pos, c.pos));
        assert_eq!(c.foes[0].warning, 0.);
        assert!(c.shots.iter().all(|s| !s.hostile));
    }
    #[test]
    fn shooter_has_a_dodgeable_committed_windup() {
        let mut c = Cave::fixture(41);
        let mut f = c.foes[1];
        f.pos = V2::new(85., 112.);
        f.origin = f.pos;
        f.cooldown = 0.;
        c.foes = vec![f];
        c.step(Controls::default());
        let aim = c.foes[0].locked_aim;
        assert!(c.foes[0].warning > 0.5);
        assert!(c.shots.is_empty());
        for _ in 0..10 {
            c.step(Controls {
                axis: -1.,
                ..Default::default()
            });
        }
        assert_eq!(c.foes[0].locked_aim, aim);
        assert!(c.shots.is_empty());
    }
    #[test]
    fn rune_edits_are_guarded_in_sim_not_only_ui() {
        let mut c = Cave::fixture(41);
        assert!(c.edit_rune(0, 0));
        c.pos = V2::new(300., 115.);
        assert!(!c.edit_rune(0, 0));
        assert!(!c.edit_rune(9, 0));
    }
    #[test]
    fn inactive_wands_recharge_without_cross_wand_mana_transfer() {
        let mut c = Cave::fixture(41);
        c.foes.clear();
        c.wands[0].mana = 0.;
        c.wands[1].mana = 10.;
        c.step(Controls {
            wand: 1,
            ..Default::default()
        });
        assert!(c.wands[0].mana > 0.);
        assert!(c.wands[0].mana < 1.);
        assert!(c.mana < 11.);
    }
    #[test]
    fn fatal_material_fire_prevents_same_tick_enemy_shot() {
        let mut c = Cave::fixture(41);
        let mut f = c.foes[1];
        f.pos = V2::new(85., 112.);
        f.origin = f.pos;
        f.hp = 0.1;
        f.warning = 0.01;
        f.locked_aim = V2::new(-1., 0.);
        c.foes = vec![f];
        c.field.put(85, 112, Matter::Fire);
        c.step(Controls::default());
        assert!(c.foes.is_empty());
        assert!(c.shots.is_empty());
    }
    #[test]
    fn defeated_foes_splash_blood_into_open_air() {
        let mut c = Cave::fixture(41);
        let mut f = c.foes[1];
        f.pos = V2::new(85., 112.);
        f.origin = f.pos;
        f.hp = 0.1;
        f.warning = 0.01;
        f.locked_aim = V2::new(-1., 0.);
        c.foes = vec![f];
        c.field.put(85, 112, Matter::Fire);
        c.step(Controls::default());
        assert!(c.foes.is_empty());
        assert!(
            (-2..=2)
                .any(|dx| { (-2..=1).any(|dy| c.field.get(85 + dx, 112 + dy) == Matter::Blood) }),
            "a defeated foe must splash liquid blood"
        );
    }
    #[test]
    fn ignored_hits_do_not_overwrite_fatal_damage_cause() {
        let mut c = Cave::fixture(41);
        c.hp = 1.;
        c.hurt_as(3., "ГОРЕНИЕ");
        c.hurt_as(9., "СНАРЯД");
        assert_eq!(c.last_damage, "ГОРЕНИЕ");
    }
    #[test]
    fn map_is_bounded_and_spawn_free() {
        let c = Cave::fixture(41);
        assert!(!c.blocked(c.pos));
        assert_eq!(c.field.get(0, 0), Matter::Bedrock);
        assert_eq!(c.field.get(-1, 4), Matter::Bedrock);
    }
    #[test]
    fn deterministic_material_ticks() {
        let mut a = Cave::fixture(42);
        let mut b = Cave::fixture(42);
        for _ in 0..60 {
            a.step(Controls::default());
            b.step(Controls::default());
        }
        assert_eq!(a.field.cells, b.field.cells);
        assert_eq!(a.pos, b.pos);
    }
    #[test]
    fn falls_onto_platform_and_does_not_sink() {
        let mut c = Cave::fixture(41);
        for _ in 0..90 {
            c.step(Controls::default());
        }
        assert!(c.grounded);
        assert!(!c.blocked(c.pos));
        assert!((c.pos.y - 117.).abs() < 2.);
    }
    #[test]
    fn jump_and_jet_consume_fuel() {
        let mut c = Cave::fixture(41);
        for _ in 0..30 {
            c.step(Controls::default());
        }
        let y = c.pos.y;
        c.step(Controls {
            jump: true,
            ..Default::default()
        });
        assert!(c.vel.y < 0.);
        for _ in 0..15 {
            c.step(Controls {
                thrust: true,
                ..Default::default()
            });
        }
        assert!(c.pos.y < y - 10.);
        assert!(c.fuel < 90.);
    }
    #[test]
    fn fire_boils_water_to_steam() {
        let mut f = Field::empty();
        f.rect(15, 15, 6, 6, Matter::Bedrock);
        f.put(17, 17, Matter::Fire);
        f.put(18, 17, Matter::Water);
        f.tick(V2::new(18., 18.));
        for _ in 0..12 {
            if f.cells.iter().any(|c| c.mat == Matter::Steam) {
                break;
            }
            f.tick(V2::new(18., 18.));
        }
        assert!(f.cells.iter().any(|v| v.mat == Matter::Steam));
    }
    #[test]
    fn water_moves_down_and_is_conserved() {
        let mut f = Field::empty();
        f.put(20, 20, Matter::Water);
        f.tick(V2::new(20., 20.));
        assert_eq!(f.get(20, 21), Matter::Water);
        assert_eq!(f.cells.iter().filter(|v| v.mat == Matter::Water).count(), 1);
    }
    #[test]
    fn sand_sinks_in_water() {
        let mut f = Field::empty();
        f.put(20, 20, Matter::Sand);
        f.put(20, 21, Matter::Water);
        f.rect(18, 22, 6, 1, Matter::Bedrock);
        f.tick(V2::new(20., 20.));
        assert_eq!(f.get(20, 21), Matter::Sand);
        assert_eq!(f.cells.iter().filter(|v| v.mat == Matter::Water).count(), 1);
    }
    #[test]
    fn oil_floats_on_water() {
        let mut f = Field::empty();
        f.rect(18, 22, 6, 1, Matter::Bedrock);
        f.put(20, 20, Matter::Water);
        f.put(20, 21, Matter::Oil);
        f.tick(V2::new(20., 20.));
        assert_eq!(f.get(20, 21), Matter::Water);
    }
    #[test]
    fn gases_rise() {
        let mut f = Field::empty();
        f.put(20, 20, Matter::Steam);
        f.tick(V2::new(20., 20.));
        assert_eq!(f.get(20, 19), Matter::Steam);
    }
    #[test]
    fn bedrock_cannot_be_destroyed() {
        let mut c = Cave::fixture(4);
        c.blast(V2::new(1., 1.), 20, true);
        assert_eq!(c.field.get(1, 1), Matter::Bedrock);
    }
    #[test]
    fn weak_heat_ignites_wood_but_strong_blast_opens_rock() {
        let mut c = Cave::fixture(4);
        c.field.put(59, 110, Matter::Rock);
        c.field.put(60, 110, Matter::Air);
        c.field.put(61, 110, Matter::Wood);
        c.blast(V2::new(60., 110.), 4, true);
        assert_eq!(c.field.get(59, 110), Matter::Rock);
        assert_eq!(c.field.get(61, 110), Matter::Wood);
        assert!(c.field.hot(61, 110));
        c.blast(V2::new(60., 110.), 14, true);
        assert_eq!(c.field.get(59, 110), Matter::Air);
        assert_eq!(c.field.get(61, 110), Matter::Air);
    }
    #[test]
    fn finite_untrusted_input() {
        let mut c = Cave::fixture(4);
        c.step(Controls {
            axis: f32::NAN,
            aim: V2::new(f32::INFINITY, 0.),
            wand: 999,
            ..Default::default()
        });
        assert!(c.pos.finite());
        assert!(c.aim.finite());
        assert_eq!(c.wand, 2);
    }
    #[test]
    fn projectiles_and_motes_bounded() {
        let mut c = Cave::fixture(4);
        for _ in 0..1200 {
            c.spark(c.pos, 1, 500);
            c.step(Controls {
                fire: true,
                aim: V2::new(1., 0.),
                ..Default::default()
            });
        }
        assert!(c.shots.len() <= SHOT_CAP);
        assert!(c.motes.len() <= MOTE_CAP);
    }
    #[test]
    fn dead_state_is_frozen() {
        let mut c = Cave::fixture(4);
        c.hp = 1.;
        c.hurt(10.);
        let pos = c.pos;
        c.step(Controls {
            axis: 1.,
            ..Default::default()
        });
        assert_eq!(c.outcome, Outcome::Dead);
        assert_eq!(c.pos, pos);
    }
    #[test]
    fn win_requires_all_three_relics() {
        let mut c = Cave::fixture(4);
        c.pos = EXIT;
        c.step(Controls::default());
        assert_eq!(c.outcome, Outcome::Playing);
        c.relics = [true; 3];
        c.step(Controls::default());
        assert_eq!(c.outcome, Outcome::Escaped);
    }
    #[test]
    fn fatal_damage_takes_priority_over_exit() {
        let mut c = Cave::fixture(41);
        c.pos = EXIT;
        c.relics = [true; 3];
        c.hp = 1.;
        c.field.put(EXIT.x as i32, EXIT.y as i32, Matter::Fire);
        c.step(Controls::default());
        assert_eq!(c.outcome, Outcome::Dead);
    }
    #[test]
    fn relic_collects_only_once() {
        let mut c = Cave::fixture(4);
        c.pos = RELICS[0];
        c.step(Controls::default());
        assert_eq!(c.relics, [true, false, false]);
        c.hp = 50.;
        c.step(Controls::default());
        assert!(c.hp <= 50.);
    }
    #[test]
    fn far_field_not_stepped() {
        let mut f = Field::empty();
        f.put(800, 300, Matter::Water);
        f.tick(V2::new(50., 50.));
        assert_eq!(f.get(800, 300), Matter::Water);
    }
    #[test]
    fn muzzle_does_not_skip_close_wall() {
        let mut c = Cave::fixture(41);
        c.foes.clear();
        c.field.rect(59, 95, 3, 35, Matter::Rock);
        for _ in 0..20 {
            c.step(Controls {
                fire: true,
                aim: V2::new(1., 0.),
                ..Default::default()
            });
        }
        assert_eq!(c.field.get(59, 115), Matter::Rock);
        assert!(c.shots.iter().all(|s| s.pos.x < 59.));
        assert_eq!(c.hp, 100.); // A spark hits the wall but cannot mine hard rock.
    }
    #[test]
    fn sand_overlap_does_not_permanently_trap_actor() {
        let mut c = Cave::fixture(41);
        c.field.put(55, 115, Matter::Sand);
        let count = c
            .field
            .cells
            .iter()
            .filter(|v| v.mat == Matter::Sand)
            .count();
        c.step(Controls::default());
        assert!(!c.blocked(c.pos));
        assert_eq!(
            count,
            c.field
                .cells
                .iter()
                .filter(|v| v.mat == Matter::Sand)
                .count()
        );
    }
    #[test]
    fn fire_wand_ignites_oil_on_contact() {
        let mut c = Cave::fixture(41);
        c.foes.clear();
        c.field.rect(64, 104, 8, 20, Matter::Oil);
        for _ in 0..4 {
            c.step(Controls {
                fire: true,
                wand: 1,
                aim: V2::new(1., 0.),
                ..Default::default()
            });
        }
        assert!(c.field.cells.iter().any(|v| v.mat == Matter::Fire));
    }
    #[test]
    fn wall_collision_has_no_tunnelling() {
        let mut c = Cave::fixture(4);
        c.field.rect(63, 95, 2, 35, Matter::Bedrock);
        for _ in 0..60 {
            c.step(Controls {
                axis: 1.,
                ..Default::default()
            });
        }
        assert!(c.pos.x < 60.);
    }
}

#[cfg(test)]
#[path = "cave_material_reference.rs"]
mod material_reference;

#[cfg(test)]
mod polish37_tests {
    use super::*;
    fn shooter() -> Foe {
        Foe {
            stagger: 0.,
            poise_wait: 0.,
            recovery: 0.,
            coating: Default::default(),
            pos: V2::new(100., 100.),
            origin: V2::new(100., 100.),
            hp: 18.,
            cooldown: 1.,
            phase: 0.,
            kind: 1,
            warning: 0.,
            locked_aim: V2::new(1., 0.),
            flash: 0.,
            memory: 0.,
            last_seen: V2::new(100., 100.),
            waypoint: V2::new(100., 100.),
            rethink: 0.,
        }
    }
    #[test]
    fn ranged_retreats_when_close() {
        let f = shooter();
        assert!(foe_drift(&f, V2::new(125., 100.), true).x < 0.);
    }
    #[test]
    fn ranged_holds_firing_band() {
        let f = shooter();
        assert_eq!(foe_drift(&f, V2::new(164., 100.), true), V2::ZERO);
    }
    #[test]
    fn ranged_closes_far_gap() {
        let f = shooter();
        assert!(foe_drift(&f, V2::new(210., 100.), true).x > 0.);
    }
    #[test]
    fn warning_muzzle_stays_still() {
        let mut f = shooter();
        f.warning = 0.5;
        assert_eq!(foe_drift(&f, V2::new(120., 120.), true), V2::ZERO);
        assert_eq!(foe_drift(&f, V2::new(120., 120.), false), V2::ZERO);
    }
    #[test]
    fn chaser_still_pursues_in_band() {
        let mut f = shooter();
        f.kind = 0;
        assert!(foe_drift(&f, V2::new(164., 100.), true).x > 0.);
    }
    #[test]
    fn no_feedback_for_rejected_damage() {
        let mut c = Cave::fixture(1);
        c.hurt_as(8., "TEST");
        assert_eq!(c.feedback.cues.len(), 1);
        c.hurt_as(8., "TEST");
        assert_eq!(c.feedback.cues.len(), 1);
        assert_eq!(c.hp, 92.);
    }
    #[test]
    fn paused_outcome_does_not_age_feedback() {
        let mut c = Cave::fixture(1);
        c.feedback.push(c.pos, CueKind::Seal);
        let before = c.feedback.cues[0].remaining;
        c.outcome = Outcome::Dead;
        c.step(Controls::default());
        assert_eq!(c.feedback.cues[0].remaining, before);
    }
    #[test]
    fn shot_buffers_retain_capacity_without_growth() {
        let mut c = Cave::fixture(1);
        c.foes.clear();
        let capacity = c.shots.capacity();
        let scratch = c.shot_scratch.capacity();
        for _ in 0..24 {
            c.step(Controls {
                fire: true,
                aim: V2::new(1., 0.),
                ..Controls::default()
            });
            assert_eq!(c.shots.capacity(), capacity);
            assert_eq!(c.shot_scratch.capacity(), scratch);
            assert!(c.shot_scratch.is_empty());
        }
    }
    #[test]
    fn wall_blocks_bench_edit() {
        let mut c = Cave::fixture(1);
        c.world.benches = vec![c.pos + V2::new(14., 0.)];
        assert!(c.can_edit());
        c.field.rect(c.pos.x as i32 + 7, 90, 1, 45, Matter::Bedrock);
        assert!(!c.can_edit());
    }
    #[test]
    fn wall_blocks_cache_pickup() {
        let mut c = Cave::fixture(1);
        c.foes.clear();
        let p = c.pos + V2::new(10., 0.);
        c.world.caches.push(crate::cave_world::Cache {
            room: 0,
            pos: p,
            taken: false,
        });
        c.field.rect(c.pos.x as i32 + 6, 90, 1, 45, Matter::Bedrock);
        let gold = c.gold;
        c.step(Controls::default());
        assert_eq!(c.gold, gold);
        assert!(!c.world.caches[0].taken);
    }
}

#[cfg(test)]
#[path = "cave_material_tests.rs"]
mod material_tests;

#[cfg(test)]
#[path = "cave_chemistry_tests.rs"]
mod chemistry_tests;

#[cfg(test)]
#[path = "cave_thermal_tests.rs"]
mod thermal_tests;

#[cfg(test)]
#[path = "cave_blast_tests.rs"]
mod blast_tests;

#[cfg(test)]
#[path = "cave_ecology_tests.rs"]
mod ecology_tests;

#[cfg(test)]
#[path = "cave_flow_tests.rs"]
mod flow_tests;

#[cfg(test)]
#[path = "cave_tempo_tests.rs"]
mod tempo_tests;

#[cfg(test)]
#[path = "cave_projectile71_tests.rs"]
mod projectile71_tests;

#[cfg(test)]
#[path = "cave_regression73_tests.rs"]
mod regression73_tests;

#[cfg(test)]
#[path = "cave_regression74_tests.rs"]
mod regression74_tests;

#[cfg(test)]
#[path = "cave_landscape75_tests.rs"]
mod landscape75_tests;
