# Zigvid

Zigvid computes zigzag persistence barcodes for binary videos. It provides Rust APIs for the computation of H_0 and H_1, plus optional Python bindings built with PyO3 and maturin.

## Rust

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

Run an example:

```sh
cargo run --example ccl_test
```

## Python

The Python package is built from the same Rust crate with maturin. From the repository root, create or activate a virtual environment, then install maturin and build the package in editable mode:

```sh
python -m pip install maturin
maturin develop
```

The Python module exposes `zigvid.compute_barcode_from_paths`, which accepts image paths and keyword options such as foreground color, connectivity, composition type, padding, number of threads, and dimension.

```python
import zigvid

barcode = zigvid.compute_barcode_from_paths(
    ["frame_00000.png", "frame_00001.png"],
    foreground_color="white",
    foreground_connectivity="8",
    foreground_composition_type="union",
    dim=0,
)
```

To build a wheel instead:

```sh
maturin build --release
```

## Development Checks

Before opening a pull request or publishing changes, run:

```sh
cargo fmt --check
cargo test
```

Clippy is useful during cleanup, but it is not yet required by CI because the current codebase still has ordinary warnings to address.

## License

Zigvid is licensed under the MIT License. See [LICENSE](LICENSE).
