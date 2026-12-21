//! Python bindings for KetForge.

use ketforge_core::{Gate, GateOperation};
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

fn control_indices(controls: Option<Vec<isize>>) -> Vec<usize> {
    controls
        .unwrap_or_default()
        .into_iter()
        .map(target_index)
        .collect()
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
    ($($fixed:ident => $fixed_gate:path),*; $($angle:ident => $angle_gate:path),*) => {
        #[pymethods]
        impl Circuit {
            #[new]
            fn new(n_qubits: usize) -> PyResult<Self> {
                let inner = ketforge_core::Circuit::new(n_qubits).map_err(to_py_err)?;
                Ok(Circuit { inner })
            }

            $(
                #[pyo3(signature = (target, *, controls = None))]
                fn $fixed<'py>(
                    mut slf: PyRefMut<'py, Self>,
                    target: isize,
                    controls: Option<Vec<isize>>,
                ) -> PyResult<PyRefMut<'py, Self>> {
                    let target = target_index(target);
                    let controls = control_indices(controls);
                    if controls.is_empty() {
                        slf.inner.$fixed(target).map_err(to_py_err)?;
                    } else {
                        let operation = GateOperation::controlled(
                            slf.inner.n_qubits(),
                            $fixed_gate(),
                            target,
                            &controls,
                        )
                        .map_err(to_py_err)?;
                        slf.inner.apply(operation).map_err(to_py_err)?;
                    }
                    Ok(slf)
                }
            )*

            $(
                #[pyo3(signature = (target, theta, *, controls = None))]
                fn $angle<'py>(
                    mut slf: PyRefMut<'py, Self>,
                    target: isize,
                    theta: f64,
                    controls: Option<Vec<isize>>,
                ) -> PyResult<PyRefMut<'py, Self>> {
                    let target = target_index(target);
                    let controls = control_indices(controls);
                    if controls.is_empty() {
                        slf.inner.$angle(target, theta).map_err(to_py_err)?;
                    } else {
                        let gate = $angle_gate(theta).map_err(to_py_err)?;
                        let operation = GateOperation::controlled(
                            slf.inner.n_qubits(),
                            gate,
                            target,
                            &controls,
                        )
                        .map_err(to_py_err)?;
                        slf.inner.apply(operation).map_err(to_py_err)?;
                    }
                    Ok(slf)
                }
            )*

            #[pyo3(signature = (matrix, target, *, controls = None))]
            fn add_gate<'py>(
                _slf: PyRefMut<'py, Self>,
                matrix: &Bound<'py, PyAny>,
                target: isize,
                controls: Option<Vec<isize>>,
            ) -> PyResult<PyRefMut<'py, Self>> {
                let _ = (matrix, target, controls);
                todo!()
            }

            fn cx<'py>(
                mut slf: PyRefMut<'py, Self>,
                control: isize,
                target: isize,
            ) -> PyResult<PyRefMut<'py, Self>> {
                slf.inner
                    .cx(target_index(control), target_index(target))
                    .map_err(to_py_err)?;
                Ok(slf)
            }

            fn cz<'py>(
                mut slf: PyRefMut<'py, Self>,
                control: isize,
                target: isize,
            ) -> PyResult<PyRefMut<'py, Self>> {
                slf.inner
                    .cz(target_index(control), target_index(target))
                    .map_err(to_py_err)?;
                Ok(slf)
            }

            fn cp<'py>(
                mut slf: PyRefMut<'py, Self>,
                control: isize,
                target: isize,
                theta: f64,
            ) -> PyResult<PyRefMut<'py, Self>> {
                slf.inner
                    .cp(target_index(control), target_index(target), theta)
                    .map_err(to_py_err)?;
                Ok(slf)
            }

            fn ccx<'py>(
                mut slf: PyRefMut<'py, Self>,
                control1: isize,
                control2: isize,
                target: isize,
            ) -> PyResult<PyRefMut<'py, Self>> {
                slf.inner
                    .ccx(
                        target_index(control1),
                        target_index(control2),
                        target_index(target),
                    )
                    .map_err(to_py_err)?;
                Ok(slf)
            }

            fn statevector<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<Complex64>> {
                let inner = &self.inner;
                let amplitudes = py.detach(|| inner.statevector().into_amplitudes());
                PyArray1::from_vec(py, amplitudes)
            }
        }
    };
}

circuit_methods!(
    h => Gate::hadamard,
    x => Gate::x,
    y => Gate::y,
    z => Gate::z,
    s => Gate::s,
    t => Gate::t;
    phase => Gate::phase,
    rx => Gate::rx,
    ry => Gate::ry,
    rz => Gate::rz
);

#[pymodule]
fn _ketforge(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(core_version, m)?)?;
    m.add_class::<Circuit>()
}
