from pathlib import Path
p=Path('crates/sim/src/cave_wand.rs');s=p.read_text()
s=s.replace('    Haste,\n','    Haste,\n    Dig,\n    Bounce,\n    Lifetime,\n    Gravity,\n    Homing,\n    Damper,\n    Mana,\n    Pierce,\n    Empty,\n',1)
s=s.replace('ALL: [Self; 7]', 'ALL: [Self; 16]')
s=s.replace('        Self::Haste,\n','        Self::Haste,\n        Self::Dig, Self::Bounce, Self::Lifetime, Self::Gravity, Self::Homing,\n        Self::Damper, Self::Mana, Self::Pierce, Self::Empty,\n',1)
s=s.replace('            Self::Haste => 5.,','            Self::Haste => 5.,\n            Self::Dig => 2.,\n            Self::Bounce => 6.,\n            Self::Lifetime => 16.,\n            Self::Gravity => 3.,\n            Self::Homing => 18.,\n            Self::Damper => 5.,\n            Self::Mana => -30.,\n            Self::Pierce => 14.,\n            Self::Empty => 0.,',1)
s=s.replace('            Self::Haste => "РИТМ",','            Self::Haste => "РИТМ",\n            Self::Dig => "БУР",\n            Self::Bounce => "ОТСКОК",\n            Self::Lifetime => "ДОЛГОЛЕТИЕ",\n            Self::Gravity => "ТЯЖЕСТЬ",\n            Self::Homing => "НАВЕДЕНИЕ",\n            Self::Damper => "ГАСИТЕЛЬ",\n            Self::Mana => "ПРИТОК",\n            Self::Pierce => "ПРОБОЙ РЯДА",\n            Self::Empty => "ПУСТО",',1)
s=s.replace('Self::Spark | Self::Ember | Self::Bomb)', 'Self::Spark | Self::Ember | Self::Bomb | Self::Dig)')
s=s.replace('            Self::Spark => "ИСКРА: 3маны', '''            Self::Dig => "БУР: 2маны, 4урона, короткое копание мягкой породы; без взрыва.",
            Self::Bounce => "ОТСКОК: 6маны, до 3 отражений от стен; не от врагов.",
            Self::Lifetime => "ДОЛГОЛЕТИЕ: 16маны, +1с жизни/фитиля; +0,08с каст.",
            Self::Gravity => "ТЯЖЕСТЬ: 3маны, ускорение вниз +120; дуга без роста урона.",
            Self::Homing => "НАВЕДЕНИЕ: 18маны, сила к видимой снаряду цели в радиусе 56.",
            Self::Damper => "ГАСИТЕЛЬ: 5маны, -24 отдачи группы; не тормозит снаряд.",
            Self::Mana => "ПРИТОК: +30маны при чтении, +0,17с каст; не скидка назад.",
            Self::Pierce => "ПРОБОЙ РЯДА: 14маны, до 3 разных целей, x0,65урона; стены держат.",
            Self::Empty => "ПУСТО: физический пустой слот, не расходует ману/чтение.",
            Self::Spark => "ИСКРА: 3маны''',1)
needle='#[derive(Clone, Copy, Debug, Default, PartialEq)]\npub struct Projectile {'
s=s.replace(needle,'''/// Bounded flight modifiers; no per-projectile allocation or target lists.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flight {
    pub bounces: u8,
    pub gravity: f32,
    pub homing: bool,
    pub pierce: u8,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Projectile {''',1)
s=s.replace('pub struct Projectile {\n','pub struct Projectile {\n    pub life: f32,\n    pub flight: Flight,\n',1)
s=s.replace('pub struct Cast {\n','pub struct Cast {\n    pub recoil: f32,\n',1)
s=s.replace('        let mut deck = all & !((1u8 << start) - 1);','''        let occupied = self.deck.iter().enumerate().fold(0u8, |mask, (i, r)| {
            mask | if *r == Rune::Empty { 0 } else { 1 << i }
        });
        let mut deck = occupied & !((1u8 << start) - 1);''',1)
s=s.replace('let all = (1u8 << SLOTS) - 1;\n','',1)
s=s.replace('let mut discard = all & !deck;','let mut discard = occupied & !deck;',1)
s=s.replace('let mut cast_delta = 0.;','''let mut cast_delta = 0.;
        let mut flight = Flight::default();
        let mut lifetime = 0.;
        let mut damper = 0.;''',1)
s=s.replace('        let mut out = Cast {\n','        let mut out = Cast {\n            recoil: 0.,\n',1)
s=s.replace('            match rune {\n                Rune::Twin', '''            match rune {
                Rune::Bounce => { flight.bounces = (flight.bounces + 3).min(6); }
                Rune::Lifetime => { lifetime += 1.; cast_delta += 0.08; }
                Rune::Gravity => { flight.gravity += 120.; }
                Rune::Homing => { flight.homing = true; cast_delta += 0.04; }
                Rune::Damper => { damper += 24.; }
                Rune::Mana => { cast_delta += 0.17; }
                Rune::Pierce => { flight.pierce = 2; cast_delta += 0.05; }
                Rune::Empty => unreachable!("empty slots never enter Deck"),
                Rune::Twin''',1)
s=s.replace('Rune::Bomb => (2, 70., 32., 0.12, 0.20),','Rune::Bomb => (2, 70., 32., 0.12, 0.20),\n                        Rune::Dig => (5, 65., 4., 0.02, -0.05),',1)
s=s.replace('out.projectiles[out.count] = Projectile {\n','out.projectiles[out.count] = Projectile {\n                        life: match kind { 2 => 1.45, 5 => 0.16, _ => 1.6 },\n                        flight: Flight::default(),\n',1)
s=s.replace('                    out.count += 1;','                    out.count += 1;\n                    out.recoil += match kind { 2 => 16., 1 => 4., 5 => 1., _ => 2. };',1)
s=s.replace('                p.damage += 6. * power as f32;','''                p.damage += 6. * power as f32;
                p.life = (p.life + lifetime).min(4.);
                p.flight = flight;
                if flight.pierce > 0 && p.kind != 2 { p.damage *= 0.65; }''',1)
s=s.replace('            if focus > 0 {','            out.recoil = (out.recoil + 6. * power as f32 - damper).clamp(0., 48.);\n            if focus > 0 {',1)
s=s.replace('self.mana -= plan.cost;', 'self.mana = self.mana.min(self.maximum) - plan.cost;',1)
# Preview must clamp overcap at start just like actual cast.
s=s.replace('            self.mana.max(0.)','            self.mana.max(0.).min(self.maximum)',1)
# Pure ideal compile uses infinity; fine.
needle='    /// Ideal fully funded plan;'
s=s.replace(needle,'''    /// A true permutation, never a free refill or a timer reset exploit.
    pub fn swap_slots(&mut self, a: usize, b: usize) -> bool {
        if a >= SLOTS || b >= SLOTS || a == b { return false; }
        self.deck.swap(a, b);
        self.reset_cycle();
        true
    }
    /// Ideal fully funded plan;''',1)
p.write_text(s)
