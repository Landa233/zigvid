# Zigvid

Zigvid computes zigzag persistence barcodes for binary image sequences. It provides a Rust library for building formigrams and computing H0/H1 barcodes, plus optional Python bindings built with PyO3 and maturin.

The project is useful when a video can be represented as ordered foreground/background frames and you want to track connected components or holes across time.

## Features

- Compute H0 and H1 zigzag persistence barcodes from image frame paths.
- Configure foreground color, 4- or 8-connectivity, and union/intersection frame composition.
- Use the Rust API directly or build a Python extension module with maturin.
- Parallelize frame-level work with a configurable thread count.

## Repository Status

This repository is being prepared for public release. The core Rust tests pass, but clippy is not yet enforced in CI because the current codebase still has ordinary warnings to clean up.

## Rust Usage

Add Zigvid as a path dependency while developing locally:

```toml
[dependencies]
zigvid = { path = "../zigvid" }
```

Compute H0 barcodes from a sequence of binary image frames:

```rust
use zigvid::{
    binary_image::foreground_info::{
        BinaryColor, CompositionType, Connectivity, ForegroundInfo,
    },
    binary_video::compute_barcode::compute_zigzag_barcode_h0,
};

let frames = vec![
    "frames/frame_00000.png",
    "frames/frame_00001.png",
    "frames/frame_00002.png",
];

let foreground = ForegroundInfo {
    color: BinaryColor::White,
    connectivity: Connectivity::Eight,
    composition_type: CompositionType::Union,
    padding: None,
};

let barcode = compute_zigzag_barcode_h0(&frames, foreground, 4);
println!("{barcode:?}");
```

For H1, use `compute_zigzag_barcode_h1` with the same arguments.

## Rust Development

Build the project:

```sh
cargo build
```

Run the test suite:

```sh
cargo test
```

Check formatting:

```sh
cargo fmt --check
```

Run the self-contained example:

```sh
cargo run --example minimal_barcode
```

`minimal_barcode` writes temporary test frames before computing barcodes, so it does not require local generated data or benchmark files.

## Python Usage

The Python package is built from the same Rust crate with maturin. From the repository root, create or activate a virtual environment, then install the extension in editable mode:

```sh
python -m pip install maturin
maturin develop
```

Then import `zigvid` from Python:

```python
import zigvid

barcode = zigvid.compute_barcode_from_paths(
    [
        "frames/frame_00000.png",
        "frames/frame_00001.png",
        "frames/frame_00002.png",
    ],
    foreground_color="white",
    foreground_connectivity="8",
    foreground_composition_type="union",
    padding=None,
    num_threads=-1,
    dim=None,
)

print(barcode)
```

`dim=None` computes both supported dimensions. Use `dim=0` for H0 only or `dim=1` for H1 only.

The return value is a dictionary containing `h0` and/or `h1`. Each dimension contains NumPy arrays grouped by interval endpoint type:

- `oo`: open-open intervals
- `oc`: open-closed intervals
- `co`: closed-open intervals
- `cc`: closed-closed intervals

Each array has shape `(n, 2)` and stores birth/death indices.

## Python Options

`compute_barcode_from_paths` accepts:

- `paths`: ordered image frame paths.
- `foreground_color`: `"white"` or `"black"`.
- `foreground_connectivity`: `"4"` or `"8"`.
- `foreground_composition_type`: `"union"` or `"intersection"`.
- `padding`: `None`, `"none"`, `"white"`, or `"black"`.
- `num_threads`: `-1` to use available parallelism, or a positive integer.
- `dim`: `None`, `0`, or `1`. If `None`, both H0 and H1 are computed.

Build a wheel instead of installing in editable mode:

```sh
maturin build --release
```

## CI

The GitHub Actions workflow runs on push and pull request with Rust stable:

```sh
cargo fmt --check
cargo test
```

## License

Zigvid is licensed under the MIT License. See [LICENSE](LICENSE).
