//! Bounded simulation-authored visual facts. Rendering never infers a hit from overlap.
use crate::V2;
pub const CUE_CAP: usize = 32;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CueKind {
    Cast,
    Hit,
    Blast,
    Damage,
    Cache,
    Seal,
    Land,
}
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub pos: V2,
    pub kind: CueKind,
    pub remaining: f32,
    pub duration: f32,
    pub blast_radius: u8,
    pub blast_spokes: [u8; 16],
}
#[derive(Debug)]
pub struct Feedback {
    pub cues: Vec<Cue>,
}
impl Default for Feedback {
    fn default() -> Self {
        Self {
            cues: Vec::with_capacity(CUE_CAP),
        }
    }
}
impl Feedback {
    pub fn push(&mut self, pos: V2, kind: CueKind) {
        if !pos.finite() {
            return;
        }
        let duration = match kind {
            CueKind::Cast => 0.10,
            CueKind::Hit => 0.20,
            CueKind::Blast => 0.34,
            CueKind::Damage => 0.38,
            CueKind::Cache => 0.70,
            CueKind::Seal => 0.85,
            CueKind::Land => 0.24,
        };
        if self.cues.len() == CUE_CAP {
            self.cues.remove(0);
        }
        self.cues.push(Cue {
            pos,
            kind,
            remaining: duration,
            duration,
            blast_radius: 14,
            blast_spokes: [19; 16],
        });
    }
    pub fn push_blast(&mut self, pos: V2, radius: u8, spokes: [u8; 16]) {
        if !pos.finite() {
            return;
        }
        self.push(pos, CueKind::Blast);
        if let Some(cue) = self.cues.last_mut() {
            cue.blast_radius = radius;
            cue.blast_spokes = spokes;
        }
    }
    pub fn tick(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        for cue in &mut self.cues {
            cue.remaining = (cue.remaining - dt).max(0.);
        }
        self.cues.retain(|c| c.remaining > 0.);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queue_is_bounded_and_keeps_latest() {
        let mut q = Feedback::default();
        for i in 0..200 {
            q.push(V2::new(i as f32, 0.), CueKind::Hit);
        }
        assert_eq!(q.cues.len(), CUE_CAP);
        assert_eq!(q.cues.last().unwrap().pos.x, 199.);
        assert_eq!(q.cues.capacity(), CUE_CAP);
    }
    #[test]
    fn expires_and_reuses_allocation() {
        let mut q = Feedback::default();
        let p = q.cues.as_ptr();
        q.push(V2::ZERO, CueKind::Cast);
        q.tick(0.11);
        assert!(q.cues.is_empty());
        assert_eq!(p, q.cues.as_ptr());
    }
    #[test]
    fn rejects_invalid_inputs() {
        let mut q = Feedback::default();
        q.push(V2::new(f32::NAN, 0.), CueKind::Damage);
        assert!(q.cues.is_empty());
        q.push(V2::ZERO, CueKind::Seal);
        q.tick(f32::NAN);
        q.tick(-1.);
        assert_eq!(q.cues[0].remaining, q.cues[0].duration);
    }
}
