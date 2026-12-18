//! Full-cell and native landing audit; allocation sizes are requested live
//! heap bytes, not RSS/Android PSS/allocator overhead or whole startup.
use emberfield_sim::{
    cave::{Matter, W},
    cave_world::{World, nature, seams},
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
};
struct Measured;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
static ON: AtomicBool = AtomicBool::new(false);
fn add(n: usize) {
    let current = LIVE.fetch_add(n, Relaxed) + n;
    if ON.load(Relaxed) {
        CALLS.fetch_add(1, Relaxed);
        PEAK.fetch_max(current, Relaxed);
    }
}
// SAFETY: all allocations and deallocations delegate to System with exactly
// the original pointer/layout. Atomics only observe sizes, never touch payload.
unsafe impl GlobalAlloc for Measured {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            add(l.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(l) };
        if !p.is_null() {
            add(l.size());
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, l, n) };
        if !q.is_null() {
            LIVE.fetch_sub(l.size(), Relaxed);
            add(n);
        }
        q
    }
}
#[global_allocator]
static ALLOC: Measured = Measured;
fn hash(f: &emberfield_sim::cave::Field) -> String {
    format!(
        "{:016x}",
        f.cells
            .iter()
            .fold(14695981039346656037_u64, |h, c| (h ^ c.mat as u64)
                .wrapping_mul(1099511628211))
    )
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let baseline: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(
            args.get(2)
                .map(String::as_str)
                .unwrap_or("artifacts/v64/seam-audit.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let (mut rows, mut times, mut peaks, mut allocations) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut old_pass, mut old_total, mut total, mut cells) = (0, 0, 0, 0);
    for seed in (0..64).chain([123456, u32::MAX]) {
        let w = World::plan(seed);
        let mut f = nature::rasterize_base(&w);
        let before = f.cells.clone();
        let base_hash = hash(&f);
        let base = LIVE.load(Relaxed);
        PEAK.store(base, Relaxed);
        CALLS.store(0, Relaxed);
        ON.store(true, Relaxed);
        let t = std::time::Instant::now();
        let ss = seams::plan(&w, &f);
        let ms = t.elapsed().as_secs_f64() * 1000.;
        ON.store(false, Relaxed);
        let peak = PEAK.load(Relaxed) - base;
        let calls = CALLS.load(Relaxed);
        times.push(ms);
        peaks.push(peak);
        allocations.push(calls);
        let old = baseline["worlds"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["seed"].as_u64() == Some(seed as u64))
            .unwrap();
        assert_eq!(old["base_material_fnv64"], base_hash);
        for r in old["seams"].as_array().unwrap() {
            old_total += 1;
            let s = seams::Seam {
                x: r["x"].as_i64().unwrap() as i32,
                y: r["y"].as_i64().unwrap() as i32,
                width: r["width"].as_i64().unwrap() as i32,
                province: emberfield_sim::cave_world::Province::Timber,
                detour: 0,
            };
            if seams::access::inspect(&f, &s).is_some() {
                old_pass += 1;
            }
        }
        let certificates:Vec<_>=ss.iter().map(|s|{let a=seams::access::inspect(&f,s).expect("every accepted seam must have both native dry landings");serde_json::json!({"x":s.x,"y":s.y,"width":s.width,"province":format!("{:?}",s.province),"left":[a.left.x,a.left.y],"right":[a.right.x,a.right.y],"left_rise":a.left.y-s.y as f32,"right_rise":a.right.y-s.y as f32,"old_local_body_path":s.detour,"excavated_straight_body_path":s.direct()})}).collect();
        assert!(ss.len() <= 6);
        for (i, s) in ss.iter().enumerate() {
            assert!(s.detour >= s.direct() + 24);
            for q in &ss[..i] {
                assert!((s.center() - q.center()).length() >= 64.);
            }
        }
        let changed = seams::apply(&mut f, &ss);
        let mut actual = 0;
        for (i, (a, b)) in before.iter().zip(&f.cells).enumerate() {
            assert_eq!(a.mat.solid(), b.mat.solid());
            if a != b {
                actual += 1;
                assert_eq!((a.mat, b.mat), (Matter::Rock, Matter::Soil));
                assert_eq!((a.heat, a.life), (b.heat, b.life));
                assert!(
                    ss.iter()
                        .any(|s| s.contains((i % W) as i32, (i / W) as i32))
                );
            }
        }
        assert_eq!(actual, changed);
        for s in &ss {
            let a = seams::access::inspect(&f, s).unwrap();
            for (p, m) in [(a.left, s.left()), (a.right, s.right())] {
                for y in s.y - 8..=p.y as i32 + 8 {
                    for x in (p.x as i32).min(m.x as i32) - 3..=(p.x as i32).max(m.x as i32) + 3 {
                        assert_eq!(f.get(x, y), Matter::Air);
                    }
                }
                assert!(
                    (-2..=1).any(|dx| f.get(p.x as i32 + dx, p.y as i32 + 9) == Matter::Rock
                        && f.get(p.x as i32 + dx + 1, p.y as i32 + 9) == Matter::Rock)
                );
            }
            for x in s.x - 4..=s.x + s.width + 4 {
                for y in s.y - 8..=s.y + 8 {
                    for xx in x - 3..=x + 3 {
                        let m = f.get(xx, y);
                        assert!(!m.solid() || (m == Matter::Soil && s.contains(xx, y)));
                    }
                }
            }
        }
        total += ss.len();
        cells += changed;
        rows.push(serde_json::json!({"seed":seed,"base_material_fnv64":base_hash,"final_material_fnv64":hash(&f),"seams":certificates,"changed_rock_cells":changed,"initial_collision_exact":true,"unmodified_cell_state_exact":true,"both_dry_rock_landings_and_empty_approach_rectangles":true,"supports_survive_generation_and_virtual_seam_excavation":true,"excavated_swept_body_clear":true,"plan_ms":ms,"plan_peak_extra_requested_heap_bytes":peak,"plan_allocation_or_reallocation_calls":calls}));
    }
    times.sort_by(f64::total_cmp);
    let pct = |q: f64| times[((times.len() - 1) as f64 * q).round() as usize];
    let out = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","generator_version":13,"base_generator_version":11,"full_worlds":rows.len(),"total_seams":total,"changed_rock_cells":cells,"baseline64_seams":old_total,"baseline64_meeting_new_landing_contract":old_pass,"all_current_seams_meet_landing_contract":true,"prefix_transient_bytes":seams::PREFIX_SCRATCH_BYTES,"search_scratch_reused_between_trials":true,"no_runtime_staging_or_seam_registry":true,"plan_cpu_ms":{"samples":times.len(),"p50":pct(0.5),"p95":pct(0.95),"p99":pct(0.99)},"maximum_plan_extra_requested_heap_bytes":peaks.iter().max(),"maximum_plan_allocation_or_reallocation_calls":allocations.iter().max(),"worlds":rows,"physical_android_tested":false,"minimum_120fps_verified":false,"limits":"Native stable rock staging and local body rectangle,not all flight/AI/human discoverability/2^32seed proof. Fewer optional seams intentionally. CPU scoped to generatorpass,not FPS/startup/Android. Heaprequestedlivehighwaterexcludesstack,allocatoroverhead,andreallocinternaloverlap;notRSS/PSS."});
    if let Some(p) = args.get(1) {
        std::fs::write(p, serde_json::to_string_pretty(&out).unwrap() + "\n").unwrap();
    }
    println!(
        "PASS65 worlds66 seams{total} changed{cells} baselinequalified{old_pass}/{old_total} CPUms{:.3}/{:.3} heapmax{:?}",
        pct(0.5),
        pct(0.95),
        peaks.iter().max()
    );
}
