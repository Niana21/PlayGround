//! Bounded expedition tools. Original adaptation of event/world-state contracts.
//! No world RNG, no hidden target search, no remote terrain sampling.
use super::*;
use crate::cave_world::Province;
pub const TRACE_CAP: usize = 128;
pub const MARK_CAP: usize = 6;
pub const LOG_CAP: usize = 16;
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub at: V2,
    pub cell: Cell,
    pub floor: u32,
    pub tick: u64,
}
#[derive(Clone, Copy, Debug)]
pub enum Event {
    Damage(&'static str),
    Defeated(u8),
    Seal(u8),
    Refuge,
    Trade(u32),
    Sample(Matter),
    Kick,
    Mark,
    Region(u8),
    Floor,
}
impl Event {
    pub fn label(self) -> String {
        match self {
            Self::Damage(c) => format!("УРОН · {c}"),
            Self::Defeated(k) => format!("ПОБЕДА · {}", FOES[k.min(4) as usize].0),
            Self::Seal(i) => format!("ПЕЧАТЬ {}", i + 1),
            Self::Refuge => "УБЕЖИЩЕ · ЗАПАСЫ СВЕРЕНЫ".into(),
            Self::Trade(g) => format!("ОБМЕН · {g} ЗОЛОТА"),
            Self::Sample(m) => format!("ПРОБА · {}", m.name()),
            Self::Kick => "ТОЛЧОК · ПОДТВЕРЖДЁННЫЙ КОНТАКТ".into(),
            Self::Mark => "СВОЯ МЕТКА ПУТИ".into(),
            Self::Region(i) => format!("ВХОД · {}", Province::ALL[i.min(5) as usize].name()),
            Self::Floor => "СПУСК · ЛОКАЛЬНЫЙ СЛЕД НАЧАТ ЗАНОВО".into(),
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub floor: u32,
    pub tick: u64,
    pub event: Event,
}
#[derive(Clone, Copy, Debug)]
pub struct Refuge {
    pub at: V2,
    pub tick: u64,
    pub hp: f32,
    pub gold: u32,
    pub water: usize,
    pub casts: u32,
}
#[derive(Clone, Debug)]
pub struct Fieldwork {
    pub samples: [Option<Sample>; 12],
    pub last_sample: Option<Sample>,
    pub regions: u8,
    pub seen: u8,
    pub defeated: [u32; 5],
    pub tasks: u8,
    pub spent: u64,
    pub purchases: u32,
    pub trace: Vec<V2>,
    pub marks: Vec<V2>,
    pub log: Vec<Entry>,
    pub refuge: Option<Refuge>,
    pub kick_wait: f32,
    pub kick_age: f32,
    pub request_kick: bool,
    pub request_probe: bool,
    pub request_mark: bool,
    last_rests: u32,
}
impl Default for Fieldwork {
    fn default() -> Self {
        Self {
            samples: [None; 12],
            last_sample: None,
            regions: 0,
            seen: 0,
            defeated: [0; 5],
            tasks: 0,
            spent: 0,
            purchases: 0,
            trace: Vec::with_capacity(TRACE_CAP),
            marks: Vec::with_capacity(MARK_CAP),
            log: Vec::with_capacity(LOG_CAP),
            refuge: None,
            kick_wait: 0.,
            kick_age: 0.,
            request_kick: false,
            request_probe: false,
            request_mark: false,
            last_rests: 0,
        }
    }
}
pub const FOES: [(&str, &str); 5] = [
    (
        "ПЕЩЕРНЫЙ СТРЕЛОК",
        "Готовит прицельный выстрел; укрытие срывает подготовку, но не летящий снаряд.",
    ),
    (
        "МАЛЫЙ СТРЕЛОК",
        "Держит дистанцию. Сблизься под укрытием, не по прямой очереди.",
    ),
    (
        "СПОРОВИК",
        "Медленный веер перекрывает подход; сохраняй боковой путь.",
    ),
    (
        "РЫВОК",
        "Запоминает направление во время предупреждения. Уйди с линии до начала рывка.",
    ),
    (
        "МИНЕРАЛЬНЫЙ СТРАЖ",
        "Устойчив к слабым прерываниям; нельзя удерживать оглушённым без пауз.",
    ),
];
pub const REGIONS: [&str; 6] = [
    "Крепь держала не только потолок. Последняя смена оставляла проход свободным от обломков: возвращаться надо было с водой.",
    "Здесь слышали осыпь раньше, чем видели её. Запись мастера: не стой под снятой опорой; оставь уступ для обратной тяги.",
    "Водосбор ещё помнит течение. Прозрачная вода — запас, а не украшение. Сохрани её до горячего контура.",
    "Корни дошли до старой кладки. Живое гнётся и горит по своим правилам; дым не становится безопасным из-за зелёных сводов.",
    "Жар остался в камне после остановки печей. Запись кочегара: проверяй тепло, не цвет; холодный пар не обжигает.",
    "Отстой собирался над водой. Открыв нижний слив, смена берегла воду отдельно от масла. Сосуд продолжает этот маленький порядок.",
];
pub const TASKS: [&str; 6] = [
    "Исследуй воду локальным щупом",
    "Исследуй масло локальным щупом",
    "Измерь реально нагретую клетку",
    "Потуши собственное горение контактом",
    "Сдвинь обломок или противника толчком",
    "Измени порядок или выбор рун у верстака",
];
impl Fieldwork {
    pub fn log(&mut self, floor: u32, tick: u64, event: Event) {
        if self.log.len() == LOG_CAP {
            self.log.remove(0);
        }
        self.log.push(Entry { floor, tick, event });
    }
    pub fn carried(&self, floor: u32, tick: u64, rests: u32) -> Self {
        let mut log = Vec::with_capacity(LOG_CAP);
        log.extend_from_slice(&self.log);
        let mut f = Self {
            samples: self.samples,
            last_sample: self.last_sample,
            regions: self.regions,
            seen: self.seen,
            defeated: self.defeated,
            tasks: self.tasks,
            spent: self.spent,
            purchases: self.purchases,
            log,
            last_rests: rests,
            ..Default::default()
        };
        f.log(floor, tick, Event::Floor);
        f
    }
    pub fn add_trace(&mut self, p: V2) {
        if !p.finite()
            || self
                .trace
                .last()
                .is_some_and(|q| (*q - p).length_sq() < 16_f32.powi(2))
        {
            return;
        }
        if self.trace.len() == TRACE_CAP {
            self.trace.remove(0);
        }
        self.trace.push(p);
    }
    pub fn add_mark(&mut self, p: V2) -> bool {
        if !p.finite()
            || self
                .marks
                .iter()
                .any(|q| (*q - p).length_sq() < 8_f32.powi(2))
        {
            return false;
        }
        if self.marks.len() == MARK_CAP {
            self.marks.remove(0);
        }
        self.marks.push(p);
        true
    }
}
impl Cave {
    pub fn request_kick(&mut self) {
        if self.outcome == Outcome::Playing {
            self.fieldwork.request_kick = true;
        }
    }
    pub fn request_probe(&mut self) {
        if self.outcome == Outcome::Playing {
            self.fieldwork.request_probe = true;
        }
    }
    pub fn request_mark(&mut self) {
        if self.outcome == Outcome::Playing {
            self.fieldwork.request_mark = true;
        }
    }
    /// First non-Air cell on an exact supercovered exposed ray, <=24 world pixels.
    /// At a diagonal boundary both touched cells must be clear before continuing.
    pub fn probe74(&mut self) -> Option<Sample> {
        if self.outcome != Outcome::Playing
            || !self.pos.finite()
            || self.blocked(self.pos)
            || !self.aim.finite()
        {
            return None;
        }
        let d = self.aim.normalized();
        if d.length_sq() < 0.1 {
            return None;
        }
        let mut prev = self.pos;
        let mut found = None;
        for n in 1..=96 {
            let p = self.pos + d * (n as f32 * 0.25);
            let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
            if x < 3 || y < 3 || x >= W as i32 - 3 || y >= H as i32 - 3 {
                break;
            }
            let cell = self.field.cells[y as usize * W + x as usize];
            if cell.mat.solid() {
                // Only an exposed face: never choose a far-side cell at a diagonal corner.
                if x != prev.x.floor() as i32
                    && y != prev.y.floor() as i32
                    && (self.field.get(x, prev.y.floor() as i32).solid()
                        || self.field.get(prev.x.floor() as i32, y).solid())
                {
                    break;
                }
                found = Some(Sample {
                    at: p,
                    cell,
                    floor: self.depth,
                    tick: self.journey.ticks,
                });
                break;
            }
            if !flask::visible(&self.field, prev, p) {
                break;
            }
            if cell.mat != Matter::Air || cell.heat > 0 {
                found = Some(Sample {
                    at: p,
                    cell,
                    floor: self.depth,
                    tick: self.journey.ticks,
                });
                break;
            }
            prev = p;
        }
        if let Some(s) = found {
            self.fieldwork.samples[s.cell.mat as usize] = Some(s);
            self.fieldwork.last_sample = Some(s);
            self.journey
                .observe(s.cell.mat, s.cell.heat >= thermal::CONTACT);
            self.fieldwork.tasks |= match s.cell.mat {
                Matter::Water => 1,
                Matter::Oil => 2,
                _ => 0,
            };
            if s.cell.heat >= thermal::CONTACT {
                self.fieldwork.tasks |= 4;
            }
            self.fieldwork
                .log(self.depth, self.journey.ticks, Event::Sample(s.cell.mat));
        }
        found
    }
    /// Single nearest contact in a forward cone. No damage/terrain deletion/gold.
    pub fn kick74(&mut self) -> bool {
        if self.outcome != Outcome::Playing
            || self.fieldwork.kick_wait > 0.
            || self.blocked(self.pos)
            || !self.aim.finite()
        {
            return false;
        }
        self.fieldwork.kick_wait = 0.7;
        self.fieldwork.kick_age = 0.2;
        let direction = self.aim.normalized();
        let valid = |p: V2| {
            let d = p - self.pos;
            d.length_sq() <= 18_f32.powi(2)
                && (d.x * direction.x + d.y * direction.y) > 2.
                && flask::visible(&self.field, self.pos, p)
        };
        let foe = self
            .foes
            .iter()
            .enumerate()
            .filter(|(_, f)| f.hp > 0. && valid(f.pos))
            .min_by(|(_, a), (_, b)| {
                (a.pos - self.pos)
                    .length_sq()
                    .total_cmp(&(b.pos - self.pos).length_sq())
            })
            .map(|(i, f)| (i, (f.pos - self.pos).length_sq()));
        let branch = self
            .flora
            .branches
            .iter()
            .enumerate()
            .flat_map(|(i, b)| (0..=8).map(move |k| (i, b.point(k as f32 / 8.))))
            .filter(|(_, p)| valid(*p))
            .min_by(|(_, a), (_, b)| {
                (*a - self.pos)
                    .length_sq()
                    .total_cmp(&(*b - self.pos).length_sq())
            });
        let mut hit = false;
        if let Some((i, p)) =
            branch.filter(|(_, p)| foe.is_none_or(|(_, d)| (*p - self.pos).length_sq() < d))
        {
            self.flora.branches[i].impulse(p, direction * 80. + V2::new(0., -12.));
            hit = true;
        } else if let Some((i, _)) = foe {
            let f = &mut self.foes[i];
            for _ in 0..6 {
                let p = f.pos + direction;
                if ecology::sweep(&self.field, f.pos, p).0 {
                    break;
                }
                f.pos = p;
            }
            creatures::impact(f, if f.kind == 4 { 12. } else { 14. });
            hit = true;
        }
        if hit {
            self.fieldwork.tasks |= 16;
            self.fieldwork
                .log(self.depth, self.journey.ticks, Event::Kick);
            self.feedback.push(self.pos + direction * 8., CueKind::Hit);
        }
        hit
    }
    pub(super) fn fieldwork_actions(&mut self) {
        self.fieldwork.kick_wait = (self.fieldwork.kick_wait - STEP).max(0.);
        self.fieldwork.kick_age = (self.fieldwork.kick_age - STEP).max(0.);
        if std::mem::take(&mut self.fieldwork.request_kick) {
            self.kick74();
        }
        if std::mem::take(&mut self.fieldwork.request_probe) {
            self.probe74();
        }
        if std::mem::take(&mut self.fieldwork.request_mark) && self.fieldwork.add_mark(self.pos) {
            self.fieldwork
                .log(self.depth, self.journey.ticks, Event::Mark);
        }
    }
    pub(super) fn fieldwork_tick(&mut self) {
        self.fieldwork.add_trace(self.pos);
        if self.pos.y >= 240. {
            let region = Province::at(self.world.seed, self.pos.x as i32, self.pos.y as i32) as u8;
            let bit = 1 << region;
            if self.fieldwork.regions & bit == 0 {
                self.fieldwork.regions |= bit;
                self.fieldwork
                    .log(self.depth, self.journey.ticks, Event::Region(region));
            }
        }
        if self.tick.is_multiple_of(15) {
            for f in &self.foes {
                if f.hp > 0.
                    && (f.pos - self.pos).length_sq() < 80_f32.powi(2)
                    && flask::visible(&self.field, self.pos, f.pos)
                {
                    self.fieldwork.seen |= 1 << f.kind.min(4);
                }
            }
        }
    }
    pub(super) fn fieldwork_refuge(&mut self) {
        if self.journey.rests > self.fieldwork.last_rests {
            self.fieldwork.last_rests = self.journey.rests;
            self.fieldwork.refuge = Some(Refuge {
                at: self.pos,
                tick: self.journey.ticks,
                hp: self.hp,
                gold: self.gold,
                water: self.flask.count(Matter::Water),
                casts: self.journey.casts,
            });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn arena() -> Cave {
        let mut g = Cave::new(41);
        g.field = Field::empty();
        g.pos = V2::new(100.5, 100.5);
        g.aim = V2::new(1., 0.);
        g.flora = Default::default();
        g.foes.clear();
        g
    }
    #[test]
    fn trace_and_marks_have_strict_caps() {
        let mut f = Fieldwork::default();
        for i in 0..500 {
            let p = V2::new(i as f32 * 20., 50.);
            f.add_trace(p);
            f.add_mark(p);
        }
        assert_eq!(f.trace.len(), TRACE_CAP);
        assert_eq!(f.marks.len(), MARK_CAP);
        assert!(!f.add_mark(*f.marks.last().unwrap()));
    }
    #[test]
    fn log_never_allocates_beyond_cap() {
        let mut f = Fieldwork::default();
        for i in 0..1000 {
            f.log(1, i, Event::Kick);
        }
        assert_eq!(f.log.len(), 16);
        assert_eq!(f.log.capacity(), 16);
        assert_eq!(f.log[0].tick, 984);
    }
    #[test]
    fn probe_only_near_face_not_behind_wall() {
        let mut g = arena();
        g.field.put(110, 100, Matter::Rock);
        g.field.put(111, 100, Matter::Oil);
        let cells = g.field.cells.clone();
        let s = g.probe74().unwrap();
        assert_eq!(s.cell.mat, Matter::Rock);
        assert!(g.fieldwork.samples[Matter::Oil as usize].is_none());
        assert_eq!(g.field.cells, cells);
    }
    #[test]
    fn probe_does_not_cross_diagonal_touching_cover() {
        let mut g = arena();
        g.aim = V2::new(1., 1.).normalized();
        g.field.put(101, 100, Matter::Bedrock);
        g.field.put(102, 102, Matter::Oil);
        assert!(g.probe74().is_none());
    }
    #[test]
    fn sample_is_historical_not_remote_live_view() {
        let mut g = arena();
        g.field.put(110, 100, Matter::Water);
        let s = g.probe74().unwrap();
        g.field.put(110, 100, Matter::Oil);
        assert_eq!(s.cell.mat, Matter::Water);
        assert_eq!(g.fieldwork.last_sample.unwrap().cell.mat, Matter::Water);
    }
    #[test]
    fn kick_impulse_is_finite_and_no_duplicate() {
        let mut g = arena();
        g.flora.branches.push(bodies::Branch::new(
            V2::new(109., 97.),
            V2::new(109., 105.),
            V2::ZERO,
            0,
            bodies::BodyKind::Bone,
        ));
        let fuel = g.flora.branches[0].fuel;
        assert!(g.kick74());
        let v = g.flora.branches[0].vel;
        assert!(v.x > 0.);
        assert!(!g.kick74());
        assert_eq!(g.flora.branches[0].vel, v);
        assert_eq!(g.flora.branches[0].fuel, fuel);
        assert_eq!(g.gold, 0);
    }
    #[test]
    fn kick_cannot_act_through_cover() {
        let mut g = arena();
        g.flora.branches.push(bodies::Branch::new(
            V2::new(112., 97.),
            V2::new(112., 105.),
            V2::ZERO,
            0,
            bodies::BodyKind::Bone,
        ));
        g.field.rect(107, 90, 1, 25, Matter::Bedrock);
        assert!(!g.kick74());
        assert_eq!(g.flora.branches[0].vel, V2::ZERO);
    }
    #[test]
    fn floor_carries_knowledge_but_not_positions() {
        let mut f = Fieldwork::default();
        f.add_mark(V2::new(30., 30.));
        f.add_trace(V2::new(30., 30.));
        f.tasks = 21;
        f.regions = 3;
        let c = f.carried(2, 900, 3);
        assert!(c.marks.is_empty() && c.trace.is_empty());
        assert_eq!(c.tasks, 21);
        assert_eq!(c.regions, 3);
        assert!(c.refuge.is_none());
    }
    #[test]
    fn corpse_cannot_use_tools() {
        let mut g = arena();
        g.outcome = Outcome::Dead;
        assert!(!g.kick74());
        assert!(g.probe74().is_none());
    }
    #[test]
    fn carried_rest_count_does_not_invent_refuge_on_new_floor() {
        let mut g = arena();
        g.journey.rests = 3;
        g.fieldwork = g.fieldwork.carried(2, 900, 3);
        g.fieldwork_refuge();
        assert!(g.fieldwork.refuge.is_none());
        g.journey.rests = 4;
        g.fieldwork_refuge();
        assert!(g.fieldwork.refuge.is_some());
    }
    #[test]
    fn observation_requires_near_uncovered_foe() {
        let mut g = arena();
        let mut template = Cave::new(41).foes[0];
        template.pos = g.pos + V2::new(40., 0.);
        template.kind = 2;
        g.foes.push(template);
        g.field.rect(120, 80, 1, 40, Matter::Bedrock);
        g.tick = 15;
        g.fieldwork_tick();
        assert_eq!(g.fieldwork.seen, 0);
        g.field.rect(120, 80, 1, 40, Matter::Air);
        g.fieldwork_tick();
        assert_eq!(g.fieldwork.seen, 1 << 2);
    }
    #[test]
    fn kick_foe_moves_no_terrain_or_resource_and_has_poise_grace() {
        let mut g = arena();
        let mut template = Cave::new(41).foes[0];
        template.pos = g.pos + V2::new(12., 0.);
        template.kind = 0;
        g.foes.push(template);
        let before = g.field.cells.clone();
        let hp = g.foes[0].hp;
        assert!(g.kick74());
        assert!(g.foes[0].pos.x > 112.5);
        assert_eq!(g.foes[0].hp, hp);
        assert_eq!(g.field.cells, before);
        assert!(g.foes[0].poise_wait > 0.);
        g.fieldwork.kick_wait = 0.;
        g.foes[0].pos = g.pos + V2::new(12., 0.);
        g.foes[0].stagger = 0.;
        assert!(g.kick74());
        assert_eq!(g.foes[0].stagger, 0.);
    }
}
