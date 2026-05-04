use pyo3::prelude::*;

#[pyfunction]
fn hello() -> PyResult<String> {
    Ok("hello from zigvid".to_string())
}

#[pymodule]
fn _zigvid(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(hello, m)?)?;
    Ok(())
}
