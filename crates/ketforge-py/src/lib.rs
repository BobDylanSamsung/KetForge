//! Python bindings for KetForge.

use numpy::{Complex64, PyArray1};
use pyo3::exceptions::{PyIndexError, PyValueError};
use pyo3::prelude::*;

fn to_py_err(error: ketforge_core::Error) -> PyErr {
    let message = error.to_string();
    match error {
        ketforge_core::Error::QubitOutOfRange { .. } => PyIndexError::new_err(message),
        _ => PyValueError::new_err(message),
    }
}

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
    fn new(n_qubits: usize) -> PyResult<Self> {
        let inner = ketforge_core::Circuit::new(n_qubits).map_err(to_py_err)?;
        Ok(Circuit { inner })
    }

    fn h(&mut self, target: isize) -> PyResult<()> {
        // A negative index is out of range, not a Python-style index from the end.
        let target = usize::try_from(target).unwrap_or(usize::MAX);
        self.inner.h(target).map_err(to_py_err)
    }
}

#[pyfunction]
fn statevector<'py>(py: Python<'py>, circuit: &Circuit) -> Bound<'py, PyArray1<Complex64>> {
    let inner = &circuit.inner;
    let amplitudes = py.detach(|| inner.statevector().amplitudes().to_vec());
    PyArray1::from_vec(py, amplitudes)
}

#[pymodule]
fn _ketforge(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(core_version, m)?)?;
    m.add_function(wrap_pyfunction!(statevector, m)?)?;
    m.add_class::<Circuit>()
}
