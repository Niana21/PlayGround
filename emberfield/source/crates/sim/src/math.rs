use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}
impl V2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn length_sq(self) -> f32 {
        self.x * self.x + self.y * self.y
    }
    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }
    pub fn normalized(self) -> Self {
        let n = self.length();
        if n > 0.0001 {
            self * (1.0 / n)
        } else {
            Self::ZERO
        }
    }
    pub fn finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}
impl Add for V2 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.y + b.y)
    }
}
impl AddAssign for V2 {
    fn add_assign(&mut self, b: Self) {
        *self = *self + b;
    }
}
impl Sub for V2 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.y - b.y)
    }
}
impl Mul<f32> for V2 {
    type Output = Self;
    fn mul(self, n: f32) -> Self {
        Self::new(self.x * n, self.y * n)
    }
}

/// Squared distance from point p to the finite segment a..b.
pub fn segment_distance_sq(p: V2, a: V2, b: V2) -> f32 {
    let ab = b - a;
    let ap = p - a;
    let t = if ab.length_sq() < 1e-8 {
        0.0
    } else {
        ((ap.x * ab.x + ap.y * ab.y) / ab.length_sq()).clamp(0.0, 1.0)
    };
    (p - (a + ab * t)).length_sq()
}

/// First normalized time at which a relative segment touches the closed circle.
/// Stable smaller quadratic root avoids cancellation for near-start contacts.
pub(crate) fn first_circle_intersection(from: V2, to: V2, radius: f32) -> Option<f32> {
    let delta = to - from;
    let c = from.length_sq() - radius * radius;
    if c <= 0.0 {
        return Some(0.0);
    }
    let a = delta.length_sq();
    let b = from.x * delta.x + from.y * delta.y;
    if a == 0.0 || b >= 0.0 {
        return None;
    }
    let discriminant = b * b - a * c;
    if discriminant < 0.0 {
        return None;
    }
    let t = c / (-b + discriminant.sqrt());
    (0.0..=1.0).contains(&t).then_some(t)
}
