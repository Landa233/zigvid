use std::fmt::Debug;

use std::path::Path;

use crate::{
    barcodes::bar::Bar,
    binary_image::{
        bitmask::Bitmask,
        ccl::CCL,
        foreground_info::{CompositionType, ForegroundInfo},
    },
    formigram::formigram::Formigram,
};

pub fn compute_zigzag_barcode_h0<P>(
    frames: &[P],
    foreground_info: ForegroundInfo,
    num_threads: usize,
) -> Vec<Bar>
where
    P: 'static + Send + Debug + Clone + AsRef<Path>,
{
    let mut formigram = generate_formigram_from_video(frames, foreground_info, num_threads);

    let barcodes = formigram.to_barcodes();

    return barcodes;
}

pub fn compute_zigzag_barcode_h1<P>(
    frames: &[P],

    foreground_info: ForegroundInfo,
    num_threads: usize,
) -> Vec<Bar>
where
    P: 'static + Send + Debug + Clone + AsRef<Path>,
{
    let inverted_foreground_info = ForegroundInfo::invert(&foreground_info);

    let mut formigram =
        generate_formigram_from_video(frames, inverted_foreground_info, num_threads);

    let barcodes = formigram.to_barcodes();

    return barcodes;
}

#[derive(Debug, Clone)]
pub struct Seed<P: AsRef<Path>> {
    pub leveltype: LevelInfo<P>,
    pub id: u16,
    // pub direction: Direction,
}

#[derive(Debug, Clone)]
pub enum LevelInfo<P: AsRef<Path>> {
    Simple(P),
    Composition {
        left: P,
        right: P,
        composition_type: CompositionType,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum Direction {
    Forward,
    Backward,
}

impl Direction {
    pub fn reverse(&mut self) {
        *self = match self {
            Direction::Forward => Direction::Backward,
            Direction::Backward => Direction::Forward,
        };
    }
}

pub fn generate_formigram_from_video<P>(
    frames: &[P],
    foreground_info: ForegroundInfo,
    num_threads: usize,
) -> Formigram
where
    P: 'static + Send + Debug + Clone + AsRef<Path>,
{
    let n_frames = frames.len();

    let ForegroundInfo {
        connectivity,
        composition_type,
        ..
    } = foreground_info;

    // Prepare the seeds
    let mut seeds = vec![];
    for i in 0..n_frames - 1 {
        seeds.push(Seed {
            leveltype: LevelInfo::Simple(frames[i].clone()),
            id: 2 * i as u16,
        });
        seeds.push(Seed {
            leveltype: LevelInfo::Composition {
                left: frames[i].clone(),
                right: frames[i + 1].clone(),
                composition_type,
            },
            id: 2 * i as u16 + 1,
        });
    }

    seeds.push(Seed {
        leveltype: LevelInfo::Simple(frames[n_frames - 1].clone()),
        id: 2 * (n_frames - 1) as u16,
    });

    let formigram_len = 2 * n_frames - 1;

    let mut chunks = vec![Vec::new(); num_threads];
    for (i, seed) in seeds.into_iter().enumerate() {
        let chunk_index = i % num_threads;
        chunks[chunk_index].push(seed);
    }

    let mut senders = vec![];
    let mut receivers = vec![];

    for _ in 0..num_threads {
        let (sender, receiver) = std::sync::mpsc::channel();
        senders.push(sender);
        receivers.push(receiver);
    }

    // spawn threads
    for (i, chunk) in chunks.into_iter().enumerate() {
        let sender = senders[i].clone();
        std::thread::spawn(move || {
            for seed in chunk {
                let seed_id = seed.id;
                let bitmask = match seed.leveltype {
                    LevelInfo::Simple(path) => Bitmask::from_path(path, foreground_info),
                    LevelInfo::Composition {
                        left,
                        right,
                        composition_type,
                    } => {
                        let left_bitmask = Bitmask::from_path(left, foreground_info);
                        let right_bitmask = Bitmask::from_path(right, foreground_info);
                        match composition_type {
                            CompositionType::Union => Bitmask::union(&left_bitmask, &right_bitmask),
                            CompositionType::Intersection => {
                                Bitmask::intersection(&left_bitmask, &right_bitmask)
                            }
                        }
                    }
                };

                let ccl = CCL::from_bitmask(&bitmask, connectivity);
                sender.send((seed_id, ccl)).expect("Failed to send seed");
            }
        });
    }

    // These need to be dropped to close the channels when the threads finish
    drop(senders);

    let mut direction = match composition_type {
        CompositionType::Union => Direction::Forward,
        CompositionType::Intersection => Direction::Backward,
    };

    let mut formigram = Formigram::new(formigram_len);

    let mut previous_ccl = CCL::default();

    for receiver in receivers.iter().cycle().take(formigram_len) {
        match receiver.recv() {
            Ok(value) => {
                let (seed_id, ccl) = value;

                for j in 0..ccl.representatives.len() {
                    formigram.add_node((seed_id as usize, j), vec![]);
                }

                if seed_id == 0 {
                    previous_ccl = ccl;
                    continue;
                }

                let iterator = match direction {
                    Direction::Forward => previous_ccl.representatives.iter(),
                    Direction::Backward => ccl.representatives.iter(),
                };

                for rep in iterator.into_iter() {
                    formigram.add_edge(
                        (
                            seed_id as usize - 1,
                            previous_ccl.cluster_ids[*rep] as usize - 1,
                        ),
                        (seed_id as usize, ccl.cluster_ids[*rep] as usize - 1),
                    );
                }

                previous_ccl = ccl;
                direction.reverse();
            }
            Err(_) => println!("{:?}", "Warning: Sender disconnected"),
        }
    }
    formigram
}
