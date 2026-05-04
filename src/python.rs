use ndarray::Array2;
use pyo3::prelude::*;
use pyo3::{exceptions::PyValueError, types::PyDict};

use numpy::PyArray2;

use pyo3::types::PyModule;

use crate::barcodes::bar::Bar;
use crate::binary_video::compute_barcode::compute_zigzag_barcode_h0;
use crate::{
    binary_image::foreground_info::{BinaryColor, CompositionType, Connectivity, ForegroundInfo},
    binary_video::compute_barcode::compute_zigzag_barcode_h1,
};

#[pyfunction(
    name = "compute_barcode_from_paths",
    signature = (
        paths,
        foreground_color = "white",
        foreground_connectivity = "8",
        foreground_composition_type = "union",
        padding = None,
        num_threads = -1,
        dim = None
    ),
    text_signature = "(paths, *, foreground_color='white', foreground_connectivity='8', foreground_composition_type='union', padding=None, num_threads=-1, dim=None)"
)]
fn compute_barcode_from_paths(
    py: Python<'_>,
    paths: Vec<String>,
    foreground_color: &str,
    foreground_connectivity: &str,
    foreground_composition_type: &str,
    padding: Option<&str>,
    num_threads: i32,
    dim: Option<usize>,
) -> PyResult<Py<PyDict>> {
    let foreground_color: BinaryColor = parse_enum("foreground_color", foreground_color)?;
    let foreground_connectivity: Connectivity =
        parse_enum("foreground_connectivity", foreground_connectivity)?;
    let composition_type: CompositionType =
        parse_enum("foreground_composition_type", foreground_composition_type)?;
    let padding: Option<BinaryColor> = match padding {
        None => None,
        Some(p) if p.eq_ignore_ascii_case("none") => None,
        Some(p) => Some(parse_enum("padding", p)?),
    };

    let foreground_info = ForegroundInfo {
        color: foreground_color,
        connectivity: foreground_connectivity,
        composition_type,
        padding,
    };

    if num_threads < -1 {
        panic!("num_threads must be -1 or a positive integer");
    }

    let num_threads = if num_threads == -1 {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    } else {
        num_threads as usize
    };

    if let Some(d) = dim {
        if d > 1 {
            panic!("dim must be 0 or 1 if specified");
        }
    }

    let h0_barcode = matches!(dim, None | Some(0))
        .then(|| py.detach(|| compute_zigzag_barcode_h0(&paths, foreground_info, num_threads)));

    let h1_barcode = matches!(dim, None | Some(1))
        .then(|| py.detach(|| compute_zigzag_barcode_h1(&paths, foreground_info, num_threads)));

    let dict = make_barcode_dict(py, &h0_barcode, &h1_barcode)?;

    Ok(dict)
}

fn parse_enum<T: std::str::FromStr<Err = strum::ParseError>>(name: &str, s: &str) -> PyResult<T> {
    s.parse()
        .map_err(|_| PyValueError::new_err(format!("Invalid {name}: '{s}'")))
}

fn create_array_owned<'py>(py: Python<'py>, v: &[[usize; 2]]) -> Py<PyArray2<u64>> {
    if v.is_empty() {
        return PyArray2::from_owned_array(py, Array2::<u64>::zeros((0, 2))).unbind();
    }
    let flat = v.iter().flatten().map(|x| *x as u64).collect::<Vec<_>>();

    let arr = Array2::from_shape_vec((v.len(), 2), flat).unwrap();
    PyArray2::from_owned_array(py, arr).unbind()
}

fn make_barcode_dict(
    py: Python<'_>,
    h0_barcode: &Option<Vec<Bar>>,
    h1_barcode: &Option<Vec<Bar>>,
) -> PyResult<Py<PyDict>> {
    let res_dict = PyDict::new(py);

    let mut h0_dict = PyDict::new(py);
    let mut h1_dict = PyDict::new(py);

    for (dict, barcodes) in [(&mut h0_dict, h0_barcode), (&mut h1_dict, h1_barcode)] {
        let mut oo_vec = vec![];
        let mut oc_vec = vec![];
        let mut co_vec = vec![];
        let mut cc_vec = vec![];

        match barcodes {
            None => continue,
            Some(barcodes) => {
                for bar in barcodes {
                    match bar {
                        Bar::OpenOpen(b, d) => oo_vec.push([*b, *d]),
                        Bar::OpenClosed(b, d) => oc_vec.push([*b, *d]),
                        Bar::ClosedOpen(b, d) => co_vec.push([*b, *d]),
                        Bar::ClosedClosed(b, d) => cc_vec.push([*b, *d]),
                    }
                }
            }
        };

        dict.set_item("oo", create_array_owned(py, &oo_vec))?;
        dict.set_item("oc", create_array_owned(py, &oc_vec))?;
        dict.set_item("co", create_array_owned(py, &co_vec))?;
        dict.set_item("cc", create_array_owned(py, &cc_vec))?;
    }

    if h0_barcode.is_some() {
        res_dict.set_item("h0", h0_dict)?;
    }

    if h1_barcode.is_some() {
        res_dict.set_item("h1", h1_dict)?;
    }

    Ok(res_dict.into())
}

// Use the modern Bound<PyModule> signature for current PyO3
#[pymodule]
fn _zigvid(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(compute_barcode_from_paths, m)?)?;
    Ok(())
}
