from pathlib import Path
# Add flight state to all actual Shot constructors, not frozen baselines.
for root in ['crates/sim','crates/game']:
 for p in Path(root).rglob('*.rs'):
  s=p.read_text()
  if 'bounced: 0,' in s:
   s=s.replace('bounced: 0,','bounced: 0,\n                    flight: Default::default(),\n                    hit_mask: 0,')
   p.write_text(s)
p=Path('crates/sim/src/cave.rs');s=p.read_text()
s=s.replace('#[path = "cave_tempo.rs"]','#[path = "cave_spells72.rs"]\npub mod spells72;\n#[path = "cave_tempo.rs"]',1)
s=s.replace('pub struct Shot {','pub struct Shot {\n    pub flight: crate::cave_wand::Flight,\n    pub hit_mask: u128,',1)
s=s.replace('    pub fn blocked(&self, pos: V2)', '''    pub fn swap_runes(&mut self, wand: usize, a: usize, b: usize) -> bool {
        if !self.can_edit() || wand >= self.wands.len() { return false; }
        self.wands[wand].swap_slots(a,b)
    }
    pub fn blocked(&self, pos: V2)''',1)
s=s.replace('self.vel.x += (axis * tempo::WALK - self.vel.x) * (STEP * tempo::RESPONSE).min(1.);','''let slippery = self.oil_coat >= combat_materials::ACTIVE && self.grounded;
        let response = if slippery { tempo::RESPONSE * 0.25 } else { tempo::RESPONSE };
        let speed = tempo::WALK * if self.burning > 0. { 1.15 } else { 1. };
        self.vel.x += (axis * speed - self.vel.x) * (STEP * response).min(1.);''',1)
start=s.index('        self.wetness = (self.wetness - STEP * 0.16)')
end=s.index('        if self.burning > 0. {',start)
old=s[start:end]
# retain water/oil sample construction only
sample=old[old.index('        let samples ='):old.index('        if water {')]
s=s[:start]+sample+'''        let mut coating = combat_materials::Coating {
            wet: self.wetness, oil: self.oil_coat, burning: self.burning,
        };
        coating.surface_tick(combat_materials::Contact {
            water, oil, ignites: heat,
            submerged: combat_materials::submerged(&self.field, self.pos, 8),
            ..Default::default()
        }, 0);
        self.wetness = coating.wet;
        self.oil_coat = coating.oil;
        self.burning = coating.burning;
'''+s[end:]
s=s.replace('life: if projectile.kind == 2 { 1.45 } else { 1.6 },','life: projectile.life,',1)
s=s.replace('damage: projectile.damage,\n                    bounced: 0,\n                    flight: Default::default(),','damage: projectile.damage,\n                    bounced: 0,\n                    flight: projectile.flight,',1)
# one impulse iff cast commits
s=s.replace('            self.spark(\n                self.pos + target * 8.,','            self.vel = self.vel - target * cast.recoil;\n            self.spark(\n                self.pos + target * 8.,',1)
s=s.replace('            shot.life -= STEP;','            shot.life -= STEP;\n            spells72::accelerate(&self.field, &self.foes, &mut shot);',1)
s=s.replace('                let m = self.field.get(next.x as i32, next.y as i32);','''                if shot.kind == 5 && !shot.hostile {
                    spells72::dig(&mut self.field, next);
                }
                let m = self.field.get(next.x as i32, next.y as i32);
                let obstructed = m.solid() || spells72::obstruction(&self.field, previous, next);
                if obstructed && !shot.hostile && shot.flight.bounces > shot.bounced {
                    spells72::bounce(&self.field, &mut shot, next);
                    break;
                }''',1)
s=s.replace('if m.solid() && shot.kind == 2 && !shot.hostile {','if obstructed && shot.kind == 2 && !shot.hostile {',1)
s=s.replace('                if m.solid() {\n                    hit = true;','                if obstructed {\n                    shot.pos = previous;\n                    hit = true;',1)
s=s.replace('                    for foe in &mut self.foes {','                    for (foe_index, foe) in self.foes.iter_mut().enumerate() {',1)
s=s.replace('                        if foe.hp > 0.\n                            && (foe.pos - shot.pos)', '''                        if foe.hp > 0.
                            && (foe_index >= 128 || shot.hit_mask & (1u128 << foe_index) == 0)
                            && (foe.pos - shot.pos)''',1)
s=s.replace('                            hit = true;\n                            break;\n                        }\n                    }','''                            if shot.flight.pierce > 0 && foe_index < 128 {
                                shot.hit_mask |= 1u128 << foe_index;
                                shot.flight.pierce -= 1;
                            } else {
                                hit = true;
                            }
                            break;
                        }
                    }''',1)
s=s.replace('if !shot.hostile && (hit || shot.kind == 2) {','if !shot.hostile && shot.kind != 5 && (hit || shot.kind == 2) {',1)
s=s.replace('            let foe = self.foes.remove(i);','''            let foe = self.foes.remove(i);
            for shot in &mut self.shots {
                shot.hit_mask = spells72::remove_target(shot.hit_mask, i);
            }''',1)
p.write_text(s)
# Hero and enemy use same wet/immersion rules. Keep damage cadence separate.
p=Path('crates/sim/src/cave_combat_materials.rs');s=p.read_text()
s=s.replace('use super::*;','''use super::*;
pub const ACTIVE: f32 = 0.01;
/// At least 70% of the body AND head must be in liquid. Surface oil is not enough.
pub fn submerged(f: &Field, p: V2, half_height: i32) -> bool {
    if !p.finite() || !f.get(p.x.floor() as i32,(p.y-half_height as f32).floor() as i32).liquid() { return false; }
    let (x,y)=(p.x.floor() as i32,p.y.floor() as i32);
    let mut liquid=0;
    let total=7*(half_height*2+1);
    for yy in y-half_height..=y+half_height {
        for xx in x-3..=x+3 { liquid+=i32::from(f.get(xx,yy).liquid()); }
    }
    liquid*10>=total*7
}''',1)
s=s.replace('pub struct Contact {','pub struct Contact {\n    pub submerged: bool,',1)
s=s.replace('            risk,\n','            risk,\n            submerged: submerged(field,pos,4),\n',1)
s=s.replace('self.wet > 0.2','self.wet >= ACTIVE').replace('self.oil > 0.1','self.oil >= ACTIVE').replace('self.wet <= 0.2','self.wet < ACTIVE')
start=s.index('        let clean = |v: f32, max: f32|')
end=s.index('        let contact: f32 =',start)
surface=s[start:end]
surface=surface.replace('if c.ignites {','if c.ignites {')
surface=surface.replace('            if self.wet >= ACTIVE {','            if self.wet >= ACTIVE {')
# Oil and wet can briefly burn in direct fire, goes out once leaving it.
surface=surface.replace('} else if c.ignites && self.wet < ACTIVE {','} else if c.ignites && (self.wet < ACTIVE || self.oil >= ACTIVE) {')
surface=surface.replace('if self.wet >= ACTIVE {','if self.wet >= ACTIVE && !(c.ignites && self.oil >= ACTIVE) {')
surface+='''        if c.submerged { self.burning = 0.; }
'''
s=s[:start]+'''        let protected = self.wet >= ACTIVE || c.water || c.submerged;
        self.surface_tick(c,kind);
'''+s[end:]
s=s.replace('} else if c.risk >= 6 {','} else if c.risk >= 6 && !(protected && c.ignites && kind != 4) {',1)
# lower scald branch must not still hurt from same fire
s=s.replace('} else if c.risk >= 4 {','} else if c.risk >= 4 && !(protected && c.ignites && kind != 4) {',1)
s=s.replace('    /// One fixed30Hz active tick.', '''    /// Only surface transitions, shared by player and enemies. One active tick.
    pub fn surface_tick(&mut self, c: Contact, kind: u8) {
'''+surface+'''    }
    /// One fixed30Hz active tick.''',1)
p.write_text(s)
p=Path('crates/sim/src/cave_ecology.rs');s=p.read_text().replace('let speed = tempo::foe_speed(foe.kind);','let speed = tempo::foe_speed(foe.kind) * if foe.coating.on_fire() { 1.15 } else { 1. };');p.write_text(s)
p=Path('crates/sim/src/cave_creatures.rs');s=p.read_text().replace('let next = foe.pos + foe.locked_aim * (110. * STEP);','let next = foe.pos + foe.locked_aim * (110. * STEP);');p.write_text(s)
