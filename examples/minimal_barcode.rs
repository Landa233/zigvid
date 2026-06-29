use image::{GrayImage, Luma};
use tempfile::tempdir;
use zigvid::{
    binary_image::foreground_info::{BinaryColor, CompositionType, Connectivity, ForegroundInfo},
    binary_video::compute_barcode::{compute_zigzag_barcode_h0, compute_zigzag_barcode_h1},
};

fn write_frame(path: impl AsRef<std::path::Path>, pixels: &[(u32, u32)]) -> image::ImageResult<()> {
    let mut image = GrayImage::new(5, 5);

    for &(x, y) in pixels {
        image.put_pixel(x, y, Luma([255]));
    }

    image.save(path)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = tempdir()?;

    let frames = [
        ("frame_00000.png", vec![(2, 2)]),
        ("frame_00001.png", vec![(1, 2), (2, 2), (3, 2)]),
        (
            "frame_00002.png",
            vec![(1, 1), (1, 2), (2, 2), (3, 2), (3, 3)],
        ),
    ];

    let frame_paths = frames
        .iter()
        .map(|(name, pixels)| {
            let path = temp_dir.path().join(name);
            write_frame(&path, pixels)?;
            Ok(path)
        })
        .collect::<image::ImageResult<Vec<_>>>()?;

    let foreground = ForegroundInfo {
        color: BinaryColor::White,
        connectivity: Connectivity::Eight,
        composition_type: CompositionType::Union,
        padding: None,
    };

    let number_of_cores = 1;

    let h0_barcode = compute_zigzag_barcode_h0(&frame_paths, foreground, number_of_cores);
    let h1_barcode = compute_zigzag_barcode_h1(&frame_paths, foreground, number_of_cores);

    println!("H0 barcode: {h0_barcode:?}");
    println!("H1 barcode: {h1_barcode:?}");

    Ok(())
}
