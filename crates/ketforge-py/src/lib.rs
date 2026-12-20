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

/// Converts a Python target; negative indices are out of range, not from the end.
fn target_index(target: isize) -> usize {
    usize::try_from(target).unwrap_or(usize::MAX)
}

#[pyfunction]
fn core_version() -> &'static str {
    ketforge_core::version()
}

#[pyclass(module = "ketforge._ketforge")]
struct Circuit {
    inner: ketforge_core::Circuit,
}

macro_rules! circuit_methods {
    ($($fixed:ident),*; $($angle:ident),*) => {
        #[pymethods]
        impl Circuit {
            #[new]
            fn new(n_qubits: usize) -> PyResult<Self> {
                let inner = ketforge_core::Circuit::new(n_qubits).map_err(to_py_err)?;
                Ok(Circuit { inner })
            }

            $(
                fn $fixed<'py>(
                    mut slf: PyRefMut<'py, Self>,
                    target: isize,
                ) -> PyResult<PyRefMut<'py, Self>> {
                    slf.inner.$fixed(target_index(target)).map_err(to_py_err)?;
                    Ok(slf)
                }
            )*

            $(
                fn $angle<'py>(
                    mut slf: PyRefMut<'py, Self>,
                    target: isize,
                    theta: f64,
                ) -> PyResult<PyRefMut<'py, Self>> {
                    slf.inner
                        .$angle(target_index(target), theta)
                        .map_err(to_py_err)?;
                    Ok(slf)
                }
            )*
        }
    };
}

circuit_methods!(h, x, y, z, s, t; phase, rx, ry, rz);

#[pyfunction]
fn statevector<'py>(py: Python<'py>, circuit: &Circuit) -> Bound<'py, PyArray1<Complex64>> {
    let inner = &circuit.inner;
    let amplitudes = py.detach(|| inner.statevector().into_amplitudes());
    PyArray1::from_vec(py, amplitudes)
}

#[pymodule]
fn _ketforge(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(core_version, m)?)?;
    m.add_function(wrap_pyfunction!(statevector, m)?)?;
    m.add_class::<Circuit>()
}
