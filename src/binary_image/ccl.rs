use image::{ImageBuffer, Rgb};
use rand::Rng;
use std::u8;

use crate::binary_image::{bitmask::Bitmask, foreground_info::Connectivity};

#[derive(Debug, Clone, Default)]
pub struct CCL {
    pub cluster_ids: Vec<u32>,
    pub dimensions: [usize; 2],
    pub representatives: Vec<usize>,
    pub connectivity: Connectivity,
}

impl CCL {
    pub fn new(input_mask: &[u8], dimensions: [usize; 2], connectivity: Connectivity) -> Self {
        let [width, height] = dimensions;
        let total = width * height;

        let mut counter = 0;
        let mut stack: Vec<usize> = Vec::with_capacity(total / 16);
        let mut cluster_label: u32 = 1;
        let mut representatives = vec![];
        let mut cluster_ids = vec![0; total];

        let mut bitmask = input_mask.to_vec();
        let mut neighbor_buf: [usize; 8] = [0; 8];

        while counter < total {
            // If stack is empty, check if current pixel is 1 and then start a new cluster,
            // else if 0 move along.
            if stack.is_empty() {
                if bitmask[counter] != 1 {
                    counter += 1;
                    continue;
                } else {
                    // Create a new component
                    representatives.push(counter);
                    cluster_ids[counter] = cluster_label;
                    cluster_label += 1;
                    // Mark the pixel as visited
                    bitmask[counter] = u8::MAX;
                    stack.push(counter);
                }
            }

            // For each pixel on the stack, check if neighbors are already visited, if not
            // propagate label to neighbors and add them to the stack
            let id = stack.pop().unwrap();

            // fill the neighbor buffer and return the number of neighbors
            let n = Self::generate_neighbors(id, (width, height), &mut neighbor_buf, connectivity);

            // propagate to neighbors
            for i in 0..n {
                let nb = neighbor_buf[i];
                if bitmask[nb] == 1 {
                    cluster_ids[nb] = cluster_label - 1;
                    bitmask[nb] = u8::MAX; // mark visited
                    stack.push(nb);
                }
            }
        }

        Self {
            cluster_ids,
            dimensions,
            representatives,
            connectivity,
        }
    }

    #[inline]
    fn generate_neighbors(
        id: usize,
        (width, height): (usize, usize),
        neighbor_buf: &mut [usize],
        connectivity: Connectivity,
    ) -> usize {
        let mut n = 0;
        let x = id % width;
        let y = id / width;
        if y + 1 < height {
            neighbor_buf[n] = id + width;
            n += 1;
        }
        if y > 0 {
            neighbor_buf[n] = id - width;
            n += 1;
        }
        if x + 1 < width {
            neighbor_buf[n] = id + 1;
            n += 1;
        }
        if x > 0 {
            neighbor_buf[n] = id - 1;
            n += 1;
        }

        if matches!(connectivity, Connectivity::Eight) {
            if x > 0 && y > 0 {
                neighbor_buf[n] = id - width - 1;
                n += 1;
            }
            if x + 1 < width && y > 0 {
                neighbor_buf[n] = id - width + 1;
                n += 1;
            }
            if x > 0 && y + 1 < height {
                neighbor_buf[n] = id + width - 1;
                n += 1;
            }
            if x + 1 < width && y + 1 < height {
                neighbor_buf[n] = id + width + 1;
                n += 1;
            }
        }

        return n;
    }

    pub fn from_bitmask(bitmask: &Bitmask, connectivity: Connectivity) -> Self {
        CCL::new(&bitmask.bitmask, bitmask.dimensions, connectivity)
    }

    pub fn number_of_clusters(&self) -> Option<usize> {
        // return None if len is 0
        if self.representatives.is_empty() {
            None
        } else {
            Some(self.representatives.len())
        }
    }

    pub fn save_as_img(&self, path: &str) {
        // Generate n random colors
        let mut rng = rand::rng(); // using rand 0.9+

        let num_clusters = self.number_of_clusters().expect("Clusters not set");
        let mut colors = vec![];
        for _ in 0..num_clusters {
            colors.push([rng.random(), rng.random(), rng.random()]);
        }

        let (width, height) = (self.dimensions[0], self.dimensions[1]);

        // Flattened RGB buffer
        let mut output_pixels = Vec::with_capacity(height * width * 3);

        for &id in &self.cluster_ids {
            let rgb = if id == 0 {
                [0, 0, 0] // background
            } else {
                colors[(id - 1) as usize]
            };
            output_pixels.extend_from_slice(&rgb);
        }

        let image_buffer: ImageBuffer<Rgb<u8>, _> =
            ImageBuffer::from_vec(width as u32, height as u32, output_pixels)
                .expect("Failed to create image buffer");

        image_buffer.save(path).expect("Failed to save image");
        println!("Image saved to {}", path);
    }
}
