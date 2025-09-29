use criterion::{BenchmarkId, Criterion, Throughput, black_box, criterion_group, criterion_main};
use rand::Rng;

use zigvid::{binary_image::foreground_info::Connectivity, ccl::CCL};

/// Create a u32 mask: 0 = background, 1 = foreground, at given density in [0.0, 1.0].
fn gen_mask_u32(len: usize, density: f64) -> Vec<u32> {
    let mut rng = rand::rng();
    let mut v = Vec::with_capacity(len);
    for _ in 0..len {
        // Use a branchless threshold randomization
        let is_fg: bool = rng.random::<f64>() < density;
        v.push(if is_fg { 1 } else { 0 });
    }
    v
}

fn bench_ccl_new(c: &mut Criterion) {
    // Image sizes and densities to test
    let sizes: &[(usize, usize)] = &[(256, 256), (512, 512), (1024, 1024)];
    let densities: &[f64] = &[0.05, 0.20, 0.50];
    let conns = [Connectivity::Four, Connectivity::Eight];

    let mut group = c.benchmark_group("ccl_new_old_impl");
    // Longer samples help stabilize timings for big images
    group.sample_size(20);

    for &(w, h) in sizes {
        let dims = [w, h];
        let n = w * h;

        for &density in densities {
            // Pre-generate masks so benchmark doesn't measure RNG cost
            let mask = gen_mask_u32(n, density);

            for &conn in &conns {
                let label = format!("{w}x{h}-dens{:.2}-{:?}", density, conn);
                group.throughput(Throughput::Elements(n as u64));
                group.bench_with_input(
                    BenchmarkId::from_parameter(&label),
                    &(mask.as_slice(), dims, conn),
                    |b, &(bitmask, dims, conn)| {
                        b.iter(|| {
                            // black_box to avoid compiler being too clever
                            let ccl =
                                CCL::new(black_box(bitmask), black_box(dims), black_box(conn));
                            black_box(ccl);
                        });
                    },
                );
            }
        }
    }

    group.finish();
}

criterion_group!(benches, bench_ccl_new);
criterion_main!(benches);
