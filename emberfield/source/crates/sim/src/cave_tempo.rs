//! Original0.43 gameplay tuning in cells/second and fixed30Hz fuel units.
//! Not a global timescale: spell fuse, damage cadence, phase/heat rules stay independent.
pub const WALK: f32 = 68.;
pub const RESPONSE: f32 = 20.;
pub const JUMP: f32 = 78.;
pub const GRAVITY: f32 = 145.;
pub const FALL: f32 = 128.;
pub const THRUST: f32 = 285.;
pub const FLIGHT: f32 = 68.;
pub const SWIM: f32 = 46.;
pub const SMOKE_LIFE: u8 = 75;
pub const FIRE_LIFE: u8 = 36;
pub const WOOD_FUEL: u8 = 72;
pub const OIL_FUEL: u8 = 45;
/// Alcohol burns brighter and far shorter than oil.
pub const ALCOHOL_LIFE: u8 = 14;
/// Slime burns long and filthy, close to oil (Noita slime is burnable).
pub const SLUDGE_LIFE: u8 = 34;
pub const DRY_BURN: f32 = 1.25;
pub const OILY_BURN: f32 = 3.5;
pub fn foe_speed(kind: u8) -> f32 {
    match kind {
        0 => 24.,
        2 => 6.,
        3 => 18.,
        4 => 12.,
        _ => 16.,
    }
}
pub fn first_shot_delay(index: usize) -> f32 {
    0.60 + (index % 7) as f32 * 0.09
}
