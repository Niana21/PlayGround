//! Bounded wall-clock scheduling, no global gameplay speed multiplier.
//! Real-time at ordinary/delayed frames; severe overload is explicit, never
//! unbounded catch-up or hundreds of simulation steps after suspension.
pub(super) const STEP: f64 = 1.0 / 30.0;
pub(super) const MAX_STEPS: u8 = 8;
pub(super) const MAX_FRAME: f64 = 0.5;
pub(super) const MAX_DEBT: f64 = 0.5;
#[derive(Debug)]
pub(super) struct Budget {
    pub steps: u8,
    pub remaining: f64,
    pub dropped: f64,
}
pub(super) fn advance(previous: f64, wall: f64) -> Budget {
    let old = if previous.is_finite() {
        previous.clamp(0., MAX_DEBT)
    } else {
        0.
    };
    let wall = if wall.is_finite() { wall.max(0.) } else { 0. };
    let admitted = wall.min(MAX_FRAME);
    let raw = old + admitted;
    let owed = raw.min(MAX_DEBT);
    let steps = (((owed + 1e-10) / STEP).floor() as u8).min(MAX_STEPS);
    Budget {
        steps,
        remaining: (owed - steps as f64 * STEP).max(0.),
        dropped: wall - admitted + (raw - owed).max(0.),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn run(deltas: impl IntoIterator<Item = f64>) -> (u32, f64, f64) {
        let (mut ticks, mut debt, mut drop) = (0, 0., 0.);
        for d in deltas {
            let b = advance(debt, d);
            ticks += b.steps as u32;
            debt = b.remaining;
            drop += b.dropped;
        }
        (ticks, debt, drop)
    }
    #[test]
    fn normal_refresh_rates_advance_the_same_world_time() {
        for hz in [15, 20, 30, 60, 90, 120, 144, 240] {
            let (t, d, l) = run(std::iter::repeat_n(1. / hz as f64, hz * 10));
            assert_eq!(t, 300, "{hz}");
            assert!(d < 1e-8 && l < 1e-8);
        }
    }
    #[test]
    fn five_fps_no_longer_halves_world_speed() {
        let (t, d, l) = run(std::iter::repeat_n(0.2, 50));
        assert_eq!(t, 300);
        assert!(d < 1e-8 && l < 1e-8);
    }
    #[test]
    fn four_fps_retains_fractional_debt() {
        let (t, d, l) = run(std::iter::repeat_n(0.25, 40));
        assert_eq!(t, 300);
        assert!(d < 1e-8 && l < 1e-8);
    }
    #[test]
    fn mixed_ordinary_frame_times_do_not_lose_seconds() {
        let ds = [0.016, 0.084, 0.2, 0.05, 0.15];
        let (t, d, l) = run(ds.into_iter().cycle().take(100));
        assert!((t as f64 * STEP + d - 10.).abs() < 1e-8);
        assert_eq!(l, 0.);
    }
    #[test]
    fn long_frame_leaves_bounded_debt_instead_of_truncating_to_three_steps() {
        let b = advance(0., 0.4);
        assert_eq!(b.steps, 8);
        assert!(b.remaining > 0.13);
        assert_eq!(b.dropped, 0.);
        let c = advance(b.remaining, 0.016);
        assert_eq!(c.steps, 4);
        assert!(c.remaining < STEP);
        assert_eq!(c.dropped, 0.);
    }
    #[test]
    fn suspension_is_not_a_catchup_spiral() {
        let b = advance(0., 30.);
        assert_eq!(b.steps, 8);
        assert!((b.dropped - 29.5).abs() < 1e-8);
        assert!(b.remaining <= MAX_DEBT);
    }
    #[test]
    fn sustained_overload_is_bounded_and_accounted() {
        let (t, d, l) = run(std::iter::repeat_n(0.5, 20));
        assert_eq!(t, 160);
        assert!((t as f64 * STEP + d + l - 10.).abs() < 1e-8);
        assert!(l > 4.);
        assert!(d <= MAX_DEBT);
    }
    #[test]
    fn invalid_dt_does_not_poison_later_frames() {
        for d in [f64::NAN, f64::INFINITY, -1.] {
            let b = advance(0., d);
            assert_eq!(b.steps, 0);
            assert_eq!(b.remaining, 0.);
            assert_eq!(b.dropped, 0.);
        }
        let b = advance(f64::NAN, STEP);
        assert_eq!(b.steps, 1);
    }
    #[test]
    fn zero_dt_retains_fractional_time() {
        let b = advance(STEP * 0.5, 0.);
        assert_eq!(b.steps, 0);
        assert!((b.remaining - STEP * 0.5).abs() < 1e-10);
    }
    #[test]
    fn every_call_is_capped_even_with_existing_debt() {
        for d in [0., 0.01, 0.2, 1., 100.] {
            let b = advance(MAX_DEBT, d);
            assert!(b.steps <= 8 && b.remaining <= MAX_DEBT && b.dropped >= 0.);
        }
    }
    #[test]
    fn reset_after_pause_does_not_simulate_paused_duration() {
        let before = advance(0., 0.02);
        assert!(before.remaining > 0.);
        let after = advance(0., 0.01);
        assert_eq!(after.steps, 0);
        assert_eq!(after.dropped, 0.);
    }
    #[test]
    fn fractional_refresh_has_no_long_term_drift() {
        let hz = 119.88;
        let count = 12000;
        let (t, d, l) = run(std::iter::repeat_n(1. / hz, count));
        assert!((t as f64 * STEP + d - count as f64 / hz).abs() < 1e-7);
        assert_eq!(l, 0.);
    }
}
