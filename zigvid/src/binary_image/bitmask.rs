use std::path::Path;

use crate::binary_image::foreground_info::{BinaryColor, ForegroundInfo};

pub struct Bitmask {
    pub bitmask: Vec<u32>,
    pub dimensions: [usize; 2],
}

impl Bitmask {
    pub fn union(bitmask_a: &Bitmask, bitmask_b: &Bitmask) -> Bitmask {
        assert_eq!(bitmask_a.dimensions, bitmask_b.dimensions);
        let mut union_bitmask = vec![0; bitmask_a.bitmask.len()];

        for i in 0..bitmask_a.bitmask.len() {
            union_bitmask[i] = bitmask_a.bitmask[i] | bitmask_b.bitmask[i];
        }

        Bitmask {
            bitmask: union_bitmask,
            dimensions: bitmask_a.dimensions,
        }
    }

    pub fn intersection(bitmask_a: &Bitmask, bitmask_b: &Bitmask) -> Bitmask {
        assert_eq!(bitmask_a.dimensions, bitmask_b.dimensions);
        let mut intersection_bitmask = vec![0; bitmask_a.bitmask.len()];

        for i in 0..bitmask_a.bitmask.len() {
            intersection_bitmask[i] = bitmask_a.bitmask[i] & bitmask_b.bitmask[i];
        }

        Bitmask {
            bitmask: intersection_bitmask,
            dimensions: bitmask_a.dimensions,
        }
    }
}

impl Bitmask {
    // We pad with foreground pixels, i.e. 1s
    pub fn from_path<P: AsRef<Path>>(path: P, foreground_info: ForegroundInfo) -> Bitmask {
        let image = image::open(path).unwrap().to_luma8();

        let ForegroundInfo { color, padding, .. } = foreground_info;

        let (width, height, shift) = match padding {
            Some(_) => (image.width() as usize + 2, image.height() as usize + 2, 1),
            None => (image.width() as usize, image.height() as usize, 0),
        };

        let mut bitmask = match padding {
            Some(BinaryColor::Black) => vec![0; width * height],
            Some(BinaryColor::White) => vec![1; width * height],
            None => vec![0; width * height],
        };

        // Fill inner region from image
        for (x, y, pixel) in image.enumerate_pixels() {
            let mut value = if pixel[0] > 0 { 1 } else { 0 };
            let new_x = x as usize + shift; // shift by padding if necessary
            let new_y = y as usize + shift;

            match color {
                BinaryColor::Black => value = 1 - value,
                BinaryColor::White => (),
            }

            bitmask[new_y * width + new_x] = value;
        }

        Bitmask {
            bitmask,
            dimensions: [width, height],
        }
    }

    pub fn save_as_png<P: AsRef<Path>>(&self, path: P) {
        let (width, height) = (self.dimensions[0] as u32, self.dimensions[1] as u32);
        let mut imgbuf = image::GrayImage::new(width, height);

        for y in 0..height {
            for x in 0..width {
                let pixel_value = if self.bitmask[y as usize * width as usize + x as usize] == 1 {
                    255u8
                } else {
                    0u8
                };
                imgbuf.put_pixel(x, y, image::Luma([pixel_value]));
            }
        }

        imgbuf.save(path).unwrap();
    }
}
