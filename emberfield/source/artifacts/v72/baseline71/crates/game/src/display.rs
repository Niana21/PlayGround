use std::sync::atomic::{AtomicU32, Ordering};
static SAFE: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
pub(crate) fn safe_insets() -> [f32; 4] {
    #[cfg(all(debug_assertions, not(target_os = "android")))]
    if let Ok(value) = std::env::var("EMBERFIELD_SMOKE_SAFE_INSETS") {
        let values: Vec<f32> = value.split(',').filter_map(|v| v.parse().ok()).collect();
        if values.len() == 4 {
            return [values[0], values[1], values[2], values[3]];
        }
    }
    std::array::from_fn(|i| SAFE[i].load(Ordering::Relaxed) as f32)
}
// Called by the small Android Activity shell on the UI thread. No JNI pointers
// are dereferenced; the renderer reads only these bounded atomic integers.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_emberfield_prototype_remains_GameActivity_nativeSetInsets(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    l: i32,
    t: i32,
    r: i32,
    b: i32,
) {
    for (slot, value) in SAFE.iter().zip([l, t, r, b]) {
        slot.store(value.clamp(0, 4096) as u32, Ordering::Relaxed);
    }
}

static REFRESH: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];
pub(crate) fn refresh_rates() -> (f32, f32) {
    (
        REFRESH[0].load(Ordering::Relaxed) as f32 / 1000.,
        REFRESH[1].load(Ordering::Relaxed) as f32 / 1000.,
    )
}
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_emberfield_prototype_remains_GameActivity_nativeSetRefresh(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    requested: i32,
    actual: i32,
) {
    for (slot, value) in REFRESH.iter().zip([requested, actual]) {
        slot.store(value.clamp(0, 1000000) as u32, Ordering::Relaxed);
    }
}
