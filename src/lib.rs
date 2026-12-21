use pyo3::prelude::*;

/// A Rust port of the Python `inflection` library.
#[pymodule]
fn inflectrs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
