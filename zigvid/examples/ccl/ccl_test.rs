use rand::Rng;
use std::time::{Duration, Instant};

use zigvid::{binary_image::foreground_info::Connectivity, ccl::CCL};

/// Generate a u32 mask (0/1) of length `len` with `density` foreground.
fn gen_mask_u32(len: usize, density: f64) -> Vec<u32> {
    let mut rng = rand::rng();
    let mut v = Vec::with_capacity(len);
    for _ in 0..len {
        v.push(if rng.random::<f64>() < density { 1 } else { 0 });
    }
    v
}

fn time_once(bitmask: &[u32], dims: [usize; 2], conn: Connectivity) -> Duration {
    let t0 = Instant::now();
    // This calls your *current* implementation (old baseline).
    let _ccl = CCL::new(bitmask, dims, conn);
    t0.elapsed()
}

fn median(mut xs: Vec<Duration>) -> Duration {
    xs.sort();
    xs[xs.len() / 2]
}

fn main() {
    // Tweak these three knobs as you like:
    let (w, h) = (2024usize, 2024usize);
    let density = 0.50;
    let conn = Connectivity::Eight;
    let iters = 20; // do a few runs and take median

    let dims = [w, h];
    let n = w * h;

    // Pre-generate mask so we don't time RNG each run
    let bitmask = gen_mask_u32(n, density);

    // Warmup
    let _ = time_once(&bitmask, dims, conn);

    // Measure
    let mut times = Vec::with_capacity(iters);
    for _ in 0..iters {
        times.push(time_once(&bitmask, dims, conn));
    }

    let med = median(times);
    println!(
        "CCL::new {}x{} density {:.2} {:?} median = {:.3} ms",
        w,
        h,
        density,
        conn,
        med.as_secs_f64() * 1e3
    );

    let ccl = CCL::new(&bitmask, dims, conn);
    ccl.save_as_img("ccl_test_output.png");
}
