from pathlib import Path
p=Path('crates/sim/src/cave_flask.rs');s=p.read_text().replace('Finite, single-liquid carry vessel.','Finite mixed-liquid carry vessel.').replace('mixing, thrown bottle','thrown bottle')
s=s.replace('    len: usize,','    len: usize,\n    next_oil: bool,',1).replace('            len: 0,','            len: 0,\n            next_oil: false,',1)
s=s.replace('        (self.len > 0).then(|| self.cells[0].mat)','''        if self.len == 0 { None }
        else if self.count(Matter::Oil) > self.count(Matter::Water) { Some(Matter::Oil) }
        else { Some(Matter::Water) }''',1)
a=s.index('    pub fn label(&self) -> String {');b=s.index('    pub fn nozzle(',a)
s=s[:a]+'''    pub fn count(&self, mat: Matter) -> usize {
        self.contents().iter().filter(|c| c.mat == mat).count()
    }
    pub fn mixed(&self) -> bool { self.count(Matter::Water)>0 && self.count(Matter::Oil)>0 }
    pub fn label(&self) -> String {
        if self.mixed() {
            format!("СОСУД · Вода {} + Масло {} · {}/{}", self.count(Matter::Water),self.count(Matter::Oil),self.len,CAPACITY)
        } else {
            format!("СОСУД · {} · {}/{}",self.material().map_or("Пусто",Matter::name),self.len,CAPACITY)
        }
    }
    fn pour_index(&self) -> usize {
        let want=if self.next_oil {Matter::Oil} else {Matter::Water};
        self.contents().iter().position(|c| c.mat==want).unwrap_or(self.len-1)
    }
'''+s[b:]
s=s.replace('''                if self.material().is_some_and(|m| m != cell.mat) {
                    report = Report::OtherLiquid;
                    continue;
                }
''','',1)
s=s.replace('                let payload = self.cells[self.len - 1];','                let index = self.pour_index();\n                let payload = self.cells[index];',1)
s=s.replace('                self.len -= 1;\n                self.cells[self.len] = Cell::default();','''                self.len -= 1;
                self.cells[index] = self.cells[self.len];
                self.cells[self.len] = Cell::default();
                self.next_oil = payload.mat != Matter::Oil;''',1)
p.write_text(s)
# Genuine rearrangement exposed by buttons, permission checked in sim.
p=Path('crates/game/src/cavern.rs');s=p.read_text();s=s.replace('    Workshop,','    Workshop,\n    SwapRunes(usize,usize),',1)
s=s.replace('            Action::Edit(slot) => {','''            Action::SwapRunes(a,b) => {
                let w=state.wand;
                if state.cave.swap_runes(w,a,b) { state.dirty=true; }
            }
            Action::Edit(slot) => {''',1)
needle='                    panel.spawn(text(&wand_ui::preview(w),'
s=s.replace(needle,'''                    if state.cave.can_edit() {
                        panel.spawn(Node{column_gap:px(6),..default()}).with_children(|row| {
                            for (a,b) in [(0,1),(1,2),(0,2)] {
                                button(row,&font.0,&format!("{} ↔ {}",a+1,b+1),Action::SwapRunes(a,b));
                            }
                        });
                    }
'''+needle,1)
s=s.replace('Нажми слот: Искра / Уголь / Бомба / Залп-2 / Фокус / Натиск / Ритм.','Нажми слот: смена карты; 16 вариантов, включая ПУСТО.').replace('Слот: смена руны; ЗАЛП-2 читает две ветви, не копирует.','Слот: 16 карт; ↔ перестановка. ПУСТО пропускается.').replace('НАТИСК: +6ур/-20%скор,7маны. РИТМ: -0,09/-0,16с,5маны.','БУР копает мягкое; ОТСКОК отражает; ПРИТОК +30маны.').replace('НЕТ СНАРЯДА: добавь искру, уголь или бомбу.','НЕТ СНАРЯДА: добавь искру, уголь, бомбу или бур.')
s=s.replace('if game.wetness > 0.2 {','if game.wetness >= cave::combat_materials::ACTIVE {',1)
# Renderer distinguishes dig, doesn't expose hidden actors. Locate shot color later.
p.write_text(s)
p=Path('crates/game/src/cavern_hud63.rs');s=p.read_text().replace('g.wetness > 0.15','g.wetness >= cave::combat_materials::ACTIVE').replace('g.oil_coat > 0.15','g.oil_coat >= cave::combat_materials::ACTIVE');p.write_text(s)
p=Path('crates/game/src/cavern_wand_ui.rs');s=p.read_text().replace('            2 => "БОМБА",','            2 => "БОМБА",\n            5 => "БУР",',1)
s=s.replace('"{} {:.0} / СКОР {:.0}",','"{} {:.0} / СКОР {:.0} / {:.2}с{}{}{}{}",',1)
s=s.replace('                s.speed\n','''                s.speed, s.life,
                if s.flight.bounces>0 { " ОТСКОК" } else { "" },
                if s.flight.homing { " НАВОД" } else { "" },
                if s.flight.gravity>0. { " ДУГА" } else { "" },
                if s.flight.pierce>0 { " ПРОБОЙ" } else { "" }
''',1)
s=s.replace('Модификаторы сами не стреляют. Добавь снаряд.','Модификаторы сами не стреляют. Добавь снаряд.')
s=s.replace('КАСТ {:.2} / ЦИКЛ {:.2}с (НЕ СУММА)\\n{stats}', 'КАСТ {:.2} / ЦИКЛ {:.2}с (НЕ СУММА)\\nОТДАЧА {:.0} · {stats}',1)
s=s.replace('        w.recharge_wait\n','        w.recharge_wait,\n        p.recoil\n',1)
# expose actual detailed card hints, not a stale text description list
s=s.replace('    let p = w.preview_available();','''    let p = w.preview_available();''',1)
p.write_text(s)
