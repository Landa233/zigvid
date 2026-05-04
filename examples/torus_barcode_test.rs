use zigvid::{
    binary_image::foreground_info::{BinaryColor, CompositionType, Connectivity, ForegroundInfo},
    binary_video::compute_barcode::{compute_zigzag_barcode_h0, compute_zigzag_barcode_h1},
};

fn main() {
    // Print current path
    let path = std::env::current_dir().unwrap();
    println!("Current path: {}", path.display());

    // Run python/data_generation/generate_two_squares.ipynb to generate the data before running this example.

    let mut frames = vec![];
    for i in 0..128 {
        frames.push(format!("./data/two_squares_slices/slice_{:04}.png", i));
    }

    let foreground_info = ForegroundInfo {
        color: BinaryColor::White,
        connectivity: Connectivity::Eight,
        composition_type: CompositionType::Intersection,
        padding: None,
    };

    let h0_barcode = compute_zigzag_barcode_h0(&frames, foreground_info, 4);
    let h1_barcode = compute_zigzag_barcode_h1(&frames, foreground_info, 4);

    println!("H0 barcode:");
    for bar in h0_barcode {
        println!("{:?}", bar);
    }

    println!("H1 barcode:");
    for bar in h1_barcode {
        println!("{:?}", bar);
    }
}
