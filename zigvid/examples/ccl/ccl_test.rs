use rand::Rng;
use std::time::{Duration, Instant};

use zigvid::{binary_image::foreground_info::Connectivity, ccl::ccl::CCL};

fn gen_mask_u8(len: usize, density: f64) -> Vec<u8> {
    let mut rng = rand::rng();
    let mut v = Vec::with_capacity(len);
    for _ in 0..len {
        v.push(if rng.random::<f64>() < density { 1 } else { 0 });
    }
    v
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

    let bitmask_u8 = gen_mask_u8(n, density);
    // Warmup
    let _ = CCL::new(&bitmask_u8, dims, conn);

    // Measure
    let mut times = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t0 = Instant::now();
        let _ccl_new = CCL::new(&bitmask_u8, dims, conn);
        times.push(t0.elapsed());
    }

    let med = median(times);
    println!(
        "CCLNEW::new {}x{} density {:.2} {:?} median = {:.3} ms",
        w,
        h,
        density,
        conn,
        med.as_secs_f64() * 1e3
    );
}
