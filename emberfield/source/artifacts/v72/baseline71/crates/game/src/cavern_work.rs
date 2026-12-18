//! Suppress CPU raster/image mutation for an unchanged frozen world only.
//! UI still renders; no active-frame rate cap or skipped simulation is introduced.
use super::*;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Stamp {
    seed: u32,
    tick: u32,
    cam: (i32, i32),
    hero: [u32; 2],
    aim: [u32; 2],
    wand: usize,
}
impl Stamp {
    pub(super) fn of(r: &Run) -> Self {
        let hero = visual_position(r);
        Self {
            seed: r.cave.world.seed,
            tick: r.cave.tick,
            cam: (r.cam.x.round() as i32, r.cam.y.round() as i32),
            hero: [hero.x.to_bits(), hero.y.to_bits()],
            aim: [r.cave.aim.x.to_bits(), r.cave.aim.y.to_bits()],
            wand: r.wand,
        }
    }
}
#[derive(Default)]
pub(super) struct Gate {
    last: Option<Stamp>,
    pub(super) skips: u64,
}
impl Gate {
    pub(super) fn invalidate(&mut self) {
        self.last = None;
    }
    pub(super) fn draw(&mut self, frozen: bool, dirty: bool, stamp: Stamp) -> bool {
        if frozen && !dirty && self.last == Some(stamp) {
            self.skips = self.skips.wrapping_add(1);
            return false;
        }
        self.last = if frozen { Some(stamp) } else { None };
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn stamp() -> Stamp {
        Stamp {
            seed: 41,
            tick: 10,
            cam: (448, 300),
            hero: [100f32.to_bits(), 100f32.to_bits()],
            aim: [1f32.to_bits(), 0],
            wand: 0,
        }
    }
    #[test]
    fn active_frame_is_never_suppressed() {
        let mut g = Gate::default();
        for _ in 0..120 {
            assert!(g.draw(false, false, stamp()));
        }
        assert_eq!(g.skips, 0);
    }
    #[test]
    fn frozen_frame_paints_once_then_reuses() {
        let mut g = Gate::default();
        assert!(g.draw(true, false, stamp()));
        for _ in 0..120 {
            assert!(!g.draw(true, false, stamp()));
        }
        assert_eq!(g.skips, 120);
    }
    #[test]
    fn first_pause_snaps_to_current_simulation() {
        let mut g = Gate::default();
        g.draw(false, false, stamp());
        assert!(g.draw(true, false, stamp()));
        assert!(!g.draw(true, false, stamp()));
    }
    #[test]
    fn dirty_rune_or_trade_edit_invalidates_frozen_image() {
        let mut g = Gate::default();
        g.draw(true, false, stamp());
        assert!(g.draw(true, true, stamp()));
        assert!(!g.draw(true, false, stamp()));
    }
    #[test]
    fn resize_changes_sprite_size_but_needs_no_new_world_pixels() {
        let mut g = Gate::default();
        g.draw(true, false, stamp());
        assert!(!g.draw(true, false, stamp()));
        assert!(g.draw(true, true, stamp()));
    }
    #[test]
    fn resume_is_not_stale_or_frame_limited() {
        let mut g = Gate::default();
        g.draw(true, false, stamp());
        assert!(!g.draw(true, false, stamp()));
        for _ in 0..20 {
            assert!(g.draw(false, false, stamp()));
        }
    }
    #[test]
    fn every_visual_stamp_change_invalidates() {
        let mut variants = vec![];
        let s = stamp();
        let mut v = s;
        v.tick += 1;
        variants.push(v);
        v = s;
        v.seed += 1;
        variants.push(v);
        v = s;
        v.cam.0 += 1;
        variants.push(v);
        v = s;
        v.hero[0] = 101f32.to_bits();
        variants.push(v);
        v = s;
        v.aim[1] = 1f32.to_bits();
        variants.push(v);
        v = s;
        v.wand = 1;
        variants.push(v);
        for v in variants {
            let mut g = Gate::default();
            g.draw(true, false, s);
            assert!(g.draw(true, false, v));
            assert!(!g.draw(true, false, v));
        }
    }
    #[test]
    fn tick_wrap_and_retry_dirty_cannot_keep_old_pixels() {
        let mut g = Gate::default();
        let mut s = stamp();
        s.tick = u32::MAX;
        g.draw(true, false, s);
        s.tick = 0;
        assert!(g.draw(true, false, s));
        assert!(g.draw(true, true, s));
    }
    #[test]
    fn unavailable_image_retries_instead_of_caching_a_blank() {
        let mut g = Gate::default();
        assert!(g.draw(true, false, stamp()));
        g.invalidate();
        assert!(g.draw(true, false, stamp()));
    }
}
