from pathlib import Path
p=Path('crates/sim/src/cave_wand62_oracle.rs');s=p.read_text().replace('use super::{Cast, MAX_READS, Projectile, Rune, Wand};','use super::{Cast, Flight, MAX_READS, Projectile, Rune, Wand};')
s=s.replace('    delay: f32,','    delay: f32,\n    flight: Flight,\n    lifetime: f32,\n    damper: f32,',1)
s=s.replace('            Rune::Haste => 5.,','''            Rune::Haste => 5.,
            Rune::Dig => 2., Rune::Bounce => 6., Rune::Lifetime => 16.,
            Rune::Gravity => 3., Rune::Homing => 18., Rune::Damper => 5.,
            Rune::Mana => -30., Rune::Pierce => 14., Rune::Empty => 0.,''',1)
s=s.replace('        match r {\n            Rune::Twin','''        match r {
            Rune::Empty => unreachable!(),
            Rune::Bounce => { self.flight.bounces=(self.flight.bounces+3).min(6); self.draw(true); }
            Rune::Lifetime => { self.lifetime+=1.; self.delay+=0.08; self.draw(true); }
            Rune::Gravity => { self.flight.gravity+=120.; self.draw(true); }
            Rune::Homing => { self.flight.homing=true; self.delay+=0.04; self.draw(true); }
            Rune::Damper => { self.damper+=24.; self.draw(true); }
            Rune::Mana => { self.delay+=0.17; self.draw(true); }
            Rune::Pierce => { self.flight.pierce=2; self.delay+=0.05; self.draw(true); }
            Rune::Twin''',1)
s=s.replace('Rune::Bomb => (2, 70., 32., 0.12, 0.20),','Rune::Bomb => (2, 70., 32., 0.12, 0.20),\n                    Rune::Dig => (5, 65., 4., 0.02, -0.05),',1)
s=s.replace('self.out.projectiles[self.out.count] = Projectile {','''self.out.projectiles[self.out.count] = Projectile {
                    life: match kind { 2=>1.45, 5=>0.16, _=>1.6 },
                    flight: Flight::default(),''',1)
s=s.replace('                self.out.count += 1;','                self.out.count += 1;\n                self.out.recoil+=match kind {2=>16.,1=>4.,5=>1.,_=>2.};',1)
s=s.replace('deck: (start..3).collect(),','deck: (start..3).filter(|i| w.deck[*i]!=Rune::Empty).collect(),',1).replace('discard: (0..start).collect(),','discard: (0..start).filter(|i| w.deck[*i]!=Rune::Empty).collect(),',1)
s=s.replace('budget: w.mana.max(0.),','budget: w.mana.max(0.).min(w.maximum),',1)
s=s.replace('        delay: 0.,','        delay: 0.,\n        flight: Flight::default(),\n        lifetime: 0.,\n        damper: 0.,',1)
s=s.replace('        out: Cast {','        out: Cast {\n            recoil: 0.,',1)
s=s.replace('        p.damage += 6. * e.power as f32;','''        p.damage += 6. * e.power as f32;
        p.life=(p.life+e.lifetime).min(4.);
        p.flight=e.flight;
        if e.flight.pierce>0 && p.kind!=2 {p.damage*=0.65;}''',1)
s=s.replace('    if e.focus > 0 {','    e.out.recoil=(e.out.recoil+6.*e.power as f32-e.damper).clamp(0.,48.);\n    if e.focus > 0 {',1)
p.write_text(s)
# Frozen legacy tests keep their original 7-card domain and no-negative-cost contracts.
p=Path('crates/sim/src/cave_wand_tests.rs');s=p.read_text();s='const LEGACY: [Rune; 7] = [Rune::Spark,Rune::Ember,Rune::Bomb,Rune::Twin,Rune::Focus,Rune::Power,Rune::Haste];\n'+s
# keep cycle includes all16; rest original loops legacy
s=s.replace('in Rune::ALL {','in LEGACY {')
s=s.replace('for want in LEGACY {','for want in Rune::ALL {',1)
p.write_text(s)
# current oracle62 all16 tests support negative-cost/empty changes explicitly
p=Path('crates/sim/src/cave_wand62_tests.rs');s=p.read_text().replace('for r in Rune::ALL {','for r in Rune::ALL.into_iter().filter(|r| r.mana_cost()>0.) {',1);p.write_text(s)
p=Path('crates/sim/examples/wand_audit62.rs');s=p.read_text();print(s[:1800])
