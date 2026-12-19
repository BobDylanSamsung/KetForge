//! Python bindings for KetForge.

use pyo3::prelude::*;

#[pyfunction]
fn core_version() -> &'static str {
    ketforge_core::version()
}

#[pymodule]
fn _ketforge(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(core_version, m)?)
}
