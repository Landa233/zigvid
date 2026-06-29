use rayon::ThreadPoolBuilder;
use serde::Serialize;
use std::error::Error;
use std::time::Instant;

use zigvid::{
    binary_image::foreground_info::{self, BinaryColor, CompositionType, ForegroundInfo},
    binary_video::compute_barcode::generate_formigram_from_video,
};

#[derive(Debug, Serialize)]
struct BenchmarkRow {
    num_discs: usize,
    run: usize,
    threads: usize,
    formigram_time: f64,
    barcode_time: f64,
    total_time: f64,
    mean_formigram_time: f64,
    std_formigram_time: f64,
    mean_barcode_time: f64,
    std_barcode_time: f64,
    mean_total_time: f64,
    std_total_time: f64,
}

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

fn std(xs: &[f64]) -> f64 {
    if xs.len() <= 1 {
        return 0.0;
    }

    let m = mean(xs);
    let var = xs.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (xs.len() as f64 - 1.0);
    var.sqrt()
}

fn main() -> Result<(), Box<dyn Error>> {
    // let threads = ;
    let repeats = 3;

    let pool = ThreadPoolBuilder::new().num_threads(6).build()?;

    let num_discs = vec![
        14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30,
    ];

    let mut rows = Vec::new();

    pool.install(|| {
        for discs in num_discs {
            println!("Benchmarking number of discs: {discs}");

            let mut formigram_times = Vec::new();
            let mut barcode_times = Vec::new();
            let mut total_times = Vec::new();

            for run in 1..=repeats {
                println!("  Run {run}/{repeats}");

                //    benches/python/benchmark_videos/top_complexity_scaling/discs_100/256x256_300frames/frames/frame_00000.png

                let paths: Vec<String> = (0..300)
                    .map(|i| {
                        format!(
                            "./benches/python/benchmark_videos/top_complexity_scaling/discs_{}/256x256_300frames/frames/frame_{:05}.png",
                            discs, i
                        )
                    })
                    .collect();

                let foreground_info = ForegroundInfo {
                    color: BinaryColor::White,
                    connectivity: foreground_info::Connectivity::Eight,
                    composition_type: CompositionType::Union,
                    padding: None,
                };

                // let inverted_foreground_info = ForegroundInfo::invert(&foreground_info);

                let total_start = Instant::now();

                let formigram_start = Instant::now();

                let mut h0_formigram = generate_formigram_from_video(&paths, foreground_info, 1);
                // let mut h1_formigram =
                //     generate_formigram_from_video(&paths, inverted_foreground_info, 1);

                let formigram_time = formigram_start.elapsed().as_secs_f64();

                let barcode_start = Instant::now();

                let _h0_barcode = h0_formigram.to_barcodes();
                // let _h1_barcode = h1_formigram.to_barcodes();

                let barcode_time = barcode_start.elapsed().as_secs_f64();
                let total_time = total_start.elapsed().as_secs_f64();

                formigram_times.push(formigram_time);
                barcode_times.push(barcode_time);
                total_times.push(total_time);

                println!("Formigram time: {:.6}s", formigram_time);
                println!(
                    "Formigram multiplicities: {:?}",
                    h0_formigram.calculate_total_merge_split_mult()
                );
            }

            let mean_formigram_time = mean(&formigram_times);
            let std_formigram_time = std(&formigram_times);

            let mean_barcode_time = mean(&barcode_times);
            let std_barcode_time = std(&barcode_times);

            let mean_total_time = mean(&total_times);
            let std_total_time = std(&total_times);

            for run_idx in 0..repeats {
                rows.push(BenchmarkRow {
                    num_discs: discs,
                    run: run_idx + 1,
                    threads: 1,
                    formigram_time: formigram_times[run_idx],
                    barcode_time: barcode_times[run_idx],
                    total_time: total_times[run_idx],
                    mean_formigram_time,
                    std_formigram_time,
                    mean_barcode_time,
                    std_barcode_time,
                    mean_total_time,
                    std_total_time,
                });
            }

            println!(
                "  mean total = {:.6}s ± {:.6}s",
                mean_total_time, std_total_time
            );
        }
        ()

        // Ok::<(), Box<dyn Error>>(())
    });

    let mut writer =
        csv::Writer::from_path("./benches/bench_results/top_complexity_scaling_zigvid.csv")?;

    for row in rows {
        writer.serialize(row)?;
    }

    writer.flush()?;

    Ok(())
}
