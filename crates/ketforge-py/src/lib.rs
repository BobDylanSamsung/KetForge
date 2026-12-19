//! Python bindings for KetForge.

use numpy::{Complex64, PyArray1};
use pyo3::prelude::*;

#[pyfunction]
fn core_version() -> &'static str {
    ketforge_core::version()
}

#[pyclass(module = "ketforge._ketforge")]
struct Circuit {
    inner: ketforge_core::Circuit,
}

#[pymethods]
impl Circuit {
    #[new]
    fn new(_n_qubits: usize) -> PyResult<Self> {
        todo!()
    }

    fn h(&mut self, _target: isize) -> PyResult<()> {
        todo!()
    }
}

#[pyfunction]
fn statevector<'py>(
    _py: Python<'py>,
    _circuit: &Circuit,
) -> PyResult<Bound<'py, PyArray1<Complex64>>> {
    let _ = &_circuit.inner;
    todo!()
}

#[pymodule]
fn _ketforge(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(core_version, m)?)?;
    m.add_function(wrap_pyfunction!(statevector, m)?)?;
    m.add_class::<Circuit>()
}
