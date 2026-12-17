//! CPU/application-loop diagnostics, deliberately not a SurfaceFlinger FPS claim.
use super::{Outcome, Run};
use bevy::prelude::*;
use std::{collections::VecDeque, time::Instant};
const CAP: usize = 1200;
#[derive(Resource)]
pub(super) struct Metrics {
    last: Instant,
    started: Instant,
    published: Instant,
    active: bool,
    seed: Option<u32>,
    loop_ms: VecDeque<f32>,
    raster_ms: VecDeque<f32>,
    sim_ms: VecDeque<f32>,
    sim_ticks: u64,
    debt: f64,
    dropped: f64,
    pub enabled: bool,
    pub line: String,
}
impl Default for Metrics {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            last: now,
            started: now,
            published: now,
            active: false,
            seed: None,
            loop_ms: VecDeque::with_capacity(CAP),
            raster_ms: VecDeque::with_capacity(CAP),
            sim_ms: VecDeque::with_capacity(CAP),
            sim_ticks: 0,
            debt: 0.,
            dropped: 0.,
            enabled: false,
            line: String::from("МЕТРИКИ · ожидание активной игры"),
        }
    }
}
fn push(q: &mut VecDeque<f32>, value: f32) {
    if q.len() == CAP {
        q.pop_front();
    }
    q.push_back(value);
}
fn percentiles(q: &VecDeque<f32>) -> [f32; 3] {
    if q.is_empty() {
        return [0.; 3];
    }
    let mut v: Vec<f32> = q.iter().copied().collect();
    v.sort_by(f32::total_cmp);
    [50, 95, 99].map(|p| {
        v[(v.len() * p)
            .div_ceil(100)
            .saturating_sub(1)
            .min(v.len() - 1)]
    })
}
impl Metrics {
    pub fn clock(&mut self, ticks: u8, debt: f64, dropped: f64) {
        if self.active && self.started.elapsed().as_secs_f64() >= 2. {
            self.sim_ticks += ticks as u64;
            self.debt = debt;
            self.dropped += dropped;
        }
    }
    pub fn raster(&mut self, ms: f32) {
        if self.active && self.started.elapsed().as_secs_f32() >= 2. {
            push(&mut self.raster_ms, ms);
        }
    }
    pub fn sim(&mut self, ms: f32) {
        if self.active && self.started.elapsed().as_secs_f32() >= 2. {
            push(&mut self.sim_ms, ms);
        }
    }
}
pub(super) fn begin(mut m: ResMut<Metrics>, state: Res<Run>) {
    let now = Instant::now();
    let active =
        state.focused && !state.menu && !state.paused && state.cave.outcome == Outcome::Playing;
    let dt = now.duration_since(m.last).as_secs_f32() * 1000.;
    m.last = now;
    if !active || !m.active || m.seed != Some(state.seed) {
        m.active = active;
        m.seed = Some(state.seed);
        m.started = now;
        m.sim_ticks = 0;
        m.debt = 0.;
        m.dropped = 0.;
        m.loop_ms.clear();
        m.raster_ms.clear();
        m.sim_ms.clear();
        m.line = String::from(if active {
            "МЕТРИКИ · прогрев 2 с"
        } else {
            "МЕТРИКИ · пауза / меню исключены"
        });
        return;
    }
    // Two seconds after resume/new world are explicitly excluded from the window.
    if now.duration_since(m.started).as_secs_f32() < 2. {
        return;
    }
    push(&mut m.loop_ms, dt);
    if now.duration_since(m.published).as_secs_f32() < 1. {
        return;
    }
    m.published = now;
    let [p50, p95, p99] = percentiles(&m.loop_ms);
    let raster = percentiles(&m.raster_ms)[1];
    let sim = percentiles(&m.sim_ms)[1];
    let mean = m.loop_ms.iter().sum::<f32>() / m.loop_ms.len().max(1) as f32;
    let over =
        m.loop_ms.iter().filter(|v| **v > 1000. / 120.).count() * 100 / m.loop_ms.len().max(1);
    let (request, hz) = crate::display::refresh_rates();
    m.line = format!(
        "LOOP {:.0}/с · мс p50 {:.2} / p95 {:.2} / p99 {:.2}\nCPU p95: растр {:.2} · шаги {:.2} · >8,33 мс {}% · n={}\nЭкран {:.1} Гц · запрос {:.1} · НЕ замер показа GPU",
        1000. / mean.max(0.001),
        p50,
        p95,
        p99,
        raster,
        sim,
        over,
        m.loop_ms.len(),
        hz,
        request
    );
    let seconds = now.duration_since(m.started).as_secs_f64() - 2.;
    let simulation_hz = m.sim_ticks as f64 / seconds.max(0.001);
    let line = format!(
        "\nSIM {:.1}Гц · долг {:.1}мс · срез {:.1}мс",
        simulation_hz,
        m.debt * 1000.,
        m.dropped * 1000.
    );
    m.line += &line;
    info!("FRAME_METRICS {}", m.line.replace('\n', " | "));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn percentiles_and_bounded_window() {
        let mut q = VecDeque::new();
        assert_eq!(percentiles(&q), [0.; 3]);
        for i in 1..=100 {
            push(&mut q, i as f32);
        }
        assert_eq!(percentiles(&q), [50., 95., 99.]);
        for i in 0..CAP * 2 {
            push(&mut q, i as f32);
        }
        assert_eq!(q.len(), CAP);
        assert_eq!(q[0], CAP as f32);
    }
}
