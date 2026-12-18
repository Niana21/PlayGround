//! Original expedition narrative and simulation-owned animation facts.
//! Research: sprite state/event separation and world flags, not copied Noita content.
//! No coordinates of undiscovered objects, no gameplay RNG, bounded storage.
use super::*;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pose {
    #[default]
    Idle,
    Walk,
    Rise,
    Fall,
    Fly,
    Swim,
    Land,
    Hurt,
    Cast,
    Dead,
}
#[derive(Clone, Debug, Default)]
pub struct Motion {
    pub pose: Pose,
    pub age: f32,
    pub cast: f32,
    pub hurt: f32,
    pub landing: f32,
    pub stride: f32,
    pub step_distance: f32,
    pub submerged: bool,
    pub thrusting: bool,
}
impl Motion {
    pub fn advance(&mut self, pose: Pose) {
        if self.pose == pose {
            self.age += STEP;
        } else {
            self.pose = pose;
            self.age = 0.;
        }
        self.cast = (self.cast - STEP).max(0.);
        self.hurt = (self.hurt - STEP).max(0.);
        self.landing = (self.landing - STEP).max(0.);
    }
}
#[derive(Clone, Debug, Default)]
pub struct Journey {
    pub ticks: u64,
    pub distance: f32,
    pub casts: u32,
    pub kills: u32,
    pub caches: u32,
    pub rests: u32,
    pub seals: u32,
    pub known: u16,
    pub deepest: u32,
}
pub const NOTES: [(&str, &str); 8] = [
    (
        "ВОДА",
        "Вода смывает масло и тушит. Набирай её у горлышка, сохрани часть для себя. Полное погружение лишает воздуха.",
    ),
    (
        "МАСЛО",
        "Масло плавает над водой, скользит и продлевает горение. Отстой смеси можно сливать по отдельности; это не создаёт жидкость.",
    ),
    (
        "ГОРЯЧАЯ СРЕДА",
        "Нагретая порода передаёт тепло. Горячую жидкость сосуд не принимает. Искра тепла не равна мгновенному кипению.",
    ),
    (
        "ПАР И ДЫМ",
        "Пар обжигает лишь нагретым; и пар, и дым вытесняют воздух. На чистом воздухе дыхание восстанавливается.",
    ),
    (
        "ОСЫПЬ",
        "Песок движется после потери опоры и может засыпать проход. Бур берёт мягкую породу, но не коренную стену.",
    ),
    (
        "ЖИВАЯ ДРЕВЕСИНА",
        "Ветви обладают массой, ломаются, горят и плавают. Огонь расходует конечное топливо, а не рисует вечную декорацию.",
    ),
    (
        "ВЕРСТАК",
        "Порядок рун важен. Осмотр безопасен везде; изменять карты можно у верстака. Перестановка не восстанавливает ману.",
    ),
    (
        "ПРОТИВНИК",
        "Предупреждение — подготовка, а не попадание. Уход за укрытие может сорвать подготовку. Реальный снаряд всё ещё опасен.",
    ),
];
pub const CHAPTERS: [(&str, &str); 4] = [
    (
        "I · ПОСЛЕДНЯЯ СМЕНА",
        "После остановки нижнего насоса поселение осталось без воды. Тебя послали найти журнал смены. Три печати — не сокровища: они запирают независимые контуры старого водосбора. Вернуть течение можно, лишь пройдя их по очереди.",
    ),
    (
        "II · ЗАПИСЬ ЛЕСОВОГО МАСТЕРА",
        "«Крепи проходы, пока сухо. Вода не враг, если у неё есть выход». На первой печати вырезаны имена строителей. Они закрыли верхний контур, чтобы осыпь не дошла до домов.",
    ),
    (
        "III · ЗАПИСЬ СМОТРИТЕЛЯ",
        "«Масло держите отдельно. Не отдавайте весь запас огню». Вторая смена отвела разлив в боковые карманы. Насос не сломался сам: люди остановили его, чтобы не разнести пожар по всему водосбору.",
    ),
    (
        "IV · НЕ ВЛАСТЬ, А ВЫХОД",
        "«Открой путь воде, не погребая тех, кто придёт следом». Третья печать отпускает нижние врата. Ты восстановил связь контуров. Теперь можно вернуться с журналом или добровольно продолжить разведку; находки этой экспедиции останутся в её летописи.",
    ),
];
impl Journey {
    pub fn knows(&self, i: usize) -> bool {
        i < NOTES.len() && self.known & (1 << i) != 0
    }
    pub fn observe(&mut self, mat: Matter, hot: bool) {
        let bit = match mat {
            Matter::Water => Some(0),
            Matter::Oil => Some(1),
            Matter::Fire => Some(2),
            Matter::Steam | Matter::Smoke => Some(3),
            Matter::Sand => Some(4),
            Matter::Wood => Some(5),
            _ => None,
        };
        if let Some(i) = bit {
            self.known |= 1 << i;
        }
        if hot {
            self.known |= 1 << 2;
        }
    }
    pub fn chapter(&self) -> usize {
        self.seals.min(3) as usize
    }
    pub fn summary(&self) -> String {
        format!(
            "ВРЕМЯ {}:{:02} · ПУТЬ {:.0}\nКАСТЫ {} · ПОБЕДЫ {} · ТАЙНИКИ {}\nУБЕЖИЩА {} · ПЕЧАТИ {} · ГЛУБИНА {}",
            self.ticks / 1800,
            (self.ticks / 30) % 60,
            self.distance,
            self.casts,
            self.kills,
            self.caches,
            self.rests,
            self.seals,
            self.deepest.max(1)
        )
    }
}
impl Cave {
    /// Called once after the authoritative tick, including a fatal tick.
    pub(super) fn journey_tick(
        &mut self,
        before: V2,
        was_grounded: bool,
        old_medium: Matter,
        thrust: bool,
    ) {
        self.journey.ticks = self.journey.ticks.saturating_add(1);
        self.journey.deepest = self.journey.deepest.max(self.depth);
        let distance = (self.pos - before).length();
        if distance.is_finite() && distance < 32. {
            self.journey.distance += distance;
        }
        let wet = self
            .field
            .get(self.pos.x.floor() as i32, self.pos.y.floor() as i32)
            .liquid();
        self.motion.submerged = wet;
        self.motion.thrusting = thrust && !wet && !self.grounded;
        if wet != old_medium.liquid() {
            let medium = if wet {
                self.field
                    .get(self.pos.x.floor() as i32, self.pos.y.floor() as i32)
            } else {
                old_medium
            };
            self.feedback
                .push_context(self.pos, CueKind::Splash, medium, self.vel);
        }
        if self.grounded && !was_grounded {
            self.motion.landing = 0.14;
        }
        if self.grounded && distance < 8. {
            self.motion.stride += distance / 4.;
            self.motion.step_distance += distance;
            if self.motion.step_distance >= 10. {
                self.motion.step_distance %= 10.;
                let at = self.pos + V2::new(0., 8.);
                self.feedback.push_context(
                    at,
                    if wet { CueKind::Splash } else { CueKind::Step },
                    if wet {
                        self.field
                            .get(self.pos.x.floor() as i32, self.pos.y.floor() as i32)
                    } else {
                        support(&self.field, at)
                    },
                    self.vel,
                );
            }
        } else {
            self.motion.step_distance = 0.;
        }
        if self.breath < 80. && wet && self.tick.is_multiple_of(18) {
            let at = self.pos + V2::new(0., -6.);
            let medium = self.field.get(at.x.floor() as i32, at.y.floor() as i32);
            if medium.liquid() {
                self.feedback
                    .push_context(at, CueKind::Bubble, medium, self.vel);
            }
        }
        let pose = if self.outcome == Outcome::Dead {
            Pose::Dead
        } else if self.motion.hurt > 0. {
            Pose::Hurt
        } else if wet {
            Pose::Swim
        } else if self.motion.thrusting {
            Pose::Fly
        } else if self.motion.cast > 0. {
            Pose::Cast
        } else if self.motion.landing > 0. && self.grounded {
            Pose::Land
        } else if !self.grounded {
            if self.vel.y < -5. {
                Pose::Rise
            } else {
                Pose::Fall
            }
        } else if self.vel.x.abs() > 3. {
            Pose::Walk
        } else {
            Pose::Idle
        };
        self.motion.advance(pose);
        // Only actual body-contact material is recorded. No ray through walls or map scan.
        for (dx, dy) in [(0., 0.), (-2., 5.), (2., 5.), (0., -5.), (0., 9.)] {
            let (x, y) = (
                (self.pos.x + dx).floor() as i32,
                (self.pos.y + dy).floor() as i32,
            );
            self.journey
                .observe(self.field.get(x, y), self.field.hot(x, y));
        }
        if self.can_edit() {
            self.journey.known |= 1 << 6;
        }
    }
    pub fn objective(&self) -> &'static str {
        if self.outcome == Outcome::Dead {
            "Экспедиция окончена. Записи доступны в летописи."
        } else if self.outcome == Outcome::Escaped {
            "Врата открыты. Верни журнал или продолжай экспедицию глубже."
        } else if self.relics.iter().all(|v| *v) {
            "Три контура соединены. Найди нижние врата."
        } else {
            match self.relics.iter().filter(|v| **v).count() {
                0 => "Найди первую печать. Береги воду и путь назад.",
                1 => "Один контур открыт. Продолжай путь к следующему слою.",
                _ => "Остался нижний контур. Подготовь сосуд и жезлы.",
            }
        }
    }
    /// Different atmospheres, one oxygen reservoir; cold steam is not heat damage.
    pub fn breath_drain(head: Matter) -> f32 {
        match head {
            Matter::Water => 14.,
            Matter::Oil => 18.,
            Matter::Smoke => 22.,
            Matter::Steam => 16.,
            _ => 0.,
        }
    }
}
/// Contact-local lookup; stops at the first non-air cell, never sees through a wall.
pub fn support(f: &Field, p: V2) -> Matter {
    for dy in 0..=2 {
        let m = f.get(p.x.floor() as i32, p.y.floor() as i32 + dy);
        if m != Matter::Air {
            return m;
        }
    }
    Matter::Air
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notes_are_bounded_and_contact_specific() {
        let mut j = Journey::default();
        j.observe(Matter::Water, false);
        assert!(j.knows(0));
        assert!(!j.knows(1));
        assert!(!j.knows(99));
    }
    #[test]
    fn chapter_is_monotone_and_capped() {
        let mut j = Journey::default();
        for n in 0..30 {
            j.seals = n;
            assert_eq!(j.chapter(), n.min(3) as usize);
        }
    }
    #[test]
    fn atmosphere_has_distinct_costs() {
        assert!(Cave::breath_drain(Matter::Smoke) > Cave::breath_drain(Matter::Water));
        assert_eq!(Cave::breath_drain(Matter::Air), 0.);
    }
    #[test]
    fn animation_age_is_simulation_owned() {
        let mut m = Motion::default();
        m.advance(Pose::Fly);
        assert_eq!(m.age, 0.);
        m.advance(Pose::Fly);
        assert_eq!(m.age, STEP);
        m.advance(Pose::Swim);
        assert_eq!(m.age, 0.);
    }
}
