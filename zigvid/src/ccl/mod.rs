use image::{ImageBuffer, Rgb};
use rand::Rng;

use crate::binary_image::{bitmask::Bitmask, foreground_info::Connectivity};

#[derive(Debug, Clone, Default)]
pub struct CCL {
    pub cluster_ids: Vec<u32>,
    pub bitmask: Vec<u32>,
    pub counter: usize,
    pub stack: Vec<usize>,
    pub dimensions: [usize; 2],
    pub number_of_clusters: Option<usize>,
    pub representatives: Vec<usize>,
    pub connectivity: Connectivity,

    neighbor_buf: [usize; 8],
}

impl CCL {
    pub fn new(bitmask: &[u32], dimensions: [usize; 2], connectivity: Connectivity) -> Self {
        let cluster_ids: Vec<u32> = bitmask
            .iter()
            .enumerate()
            .map(|(i, x)| if *x == 0 { 0 } else { i as u32 + 1 })
            .collect();

        let bitmask = cluster_ids.clone();

        let stack = Vec::with_capacity(dimensions[0] * dimensions[1]);

        let mut res = Self {
            cluster_ids,
            bitmask,
            counter: 0,
            stack,
            dimensions,
            number_of_clusters: None,
            representatives: vec![],
            connectivity,
            neighbor_buf: [0; 8],
        };

        res.cluster();
        res
    }

    pub fn from_bitmask(bitmask: &Bitmask, connectivity: Connectivity) -> Self {
        CCL::new(&bitmask.bitmask, bitmask.dimensions, connectivity)
    }

    pub fn cluster(&mut self) {
        let [width, height] = self.dimensions;
        let total = width * height;

        while self.counter < total {
            if self.stack.is_empty() {
                if self.bitmask[self.counter] == 0
                    || self.bitmask[self.counter] != self.counter as u32 + 1
                {
                    self.counter += 1;
                    continue;
                } else {
                    self.stack.push(self.counter);
                    // NEW: mark seed as visited immediately
                    self.bitmask[self.counter] = u32::MAX;
                    continue;
                }
            }

            let id = self.stack.pop().unwrap();
            let x = id % width;
            let y = id / width;

            let mut n = 0;

            // 4-connected neighbors
            if y + 1 < height {
                self.neighbor_buf[n] = id + width;
                n += 1;
            }
            if y > 0 {
                self.neighbor_buf[n] = id - width;
                n += 1;
            }
            if x + 1 < width {
                self.neighbor_buf[n] = id + 1;
                n += 1;
            }
            if x > 0 {
                self.neighbor_buf[n] = id - 1;
                n += 1;
            }

            // Add diagonals if 8-connectivity
            if matches!(self.connectivity, Connectivity::Eight) {
                if x > 0 && y > 0 {
                    self.neighbor_buf[n] = id - width - 1;
                    n += 1;
                }
                if x + 1 < width && y > 0 {
                    self.neighbor_buf[n] = id - width + 1;
                    n += 1;
                }
                if x > 0 && y + 1 < height {
                    self.neighbor_buf[n] = id + width - 1;
                    n += 1;
                }
                if x + 1 < width && y + 1 < height {
                    self.neighbor_buf[n] = id + width + 1;
                    n += 1;
                }
            }

            for i in 0..n {
                let neighbor = self.neighbor_buf[i];
                if self.bitmask[neighbor] != 0 && self.bitmask[neighbor] == neighbor as u32 + 1 {
                    self.stack.push(neighbor);
                    // Mark as visited
                    self.bitmask[neighbor] = u32::MAX;
                    // Propagate label
                    self.cluster_ids[neighbor] = self.cluster_ids[id];
                }
            }
        }

        self.relabel();
    }

    fn relabel(&mut self) {
        let mut next_label = 0u32;
        let mut representatives = Vec::new();

        // max possible label is <= number of pixels, so preallocate mapping
        let mut map = vec![0u32; self.cluster_ids.len() + 1];

        for (index, id) in self.cluster_ids.iter_mut().enumerate() {
            if *id == 0 {
                continue;
            }
            let slot = &mut map[*id as usize];
            if *slot == 0 {
                next_label += 1;
                *slot = next_label;
                representatives.push(index);
            }
            *id = *slot;
        }

        self.number_of_clusters = Some(next_label as usize);
        self.representatives = representatives;
    }

    pub fn save_as_img(&self, path: &str) {
        // Generate n random colors
        let mut rng = rand::rng(); // using rand 0.9+

        let num_clusters = self.number_of_clusters.expect("Clusters not set");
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
