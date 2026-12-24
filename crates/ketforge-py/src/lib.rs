//! Python bindings for KetForge.

use std::collections::BTreeMap;

use ketforge_core::{Gate, GateKind, GateOperation};
use numpy::ndarray::Array2;
use numpy::{AllowTypeChange, Complex64, PyArray1, PyArray2, PyArrayLike1, PyArrayLike2};
use pyo3::exceptions::{PyIndexError, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

const INVALID_MATRIX_MESSAGE: &str = "gate matrix must be a 2x2 complex array";
const REPR_AMPLITUDES: usize = 8;
const INVALID_STATE_MESSAGE: &str = "state amplitudes must be a 1-D complex array";

fn to_py_err(error: ketforge_core::Error) -> PyErr {
    let message = error.to_string();
    match error {
        ketforge_core::Error::QubitOutOfRange { .. } => PyIndexError::new_err(message),
        _ => PyValueError::new_err(message),
    }
}

fn extract_2x2(matrix: &Bound<'_, PyAny>) -> PyResult<[[Complex64; 2]; 2]> {
    let array: PyArrayLike2<'_, Complex64, AllowTypeChange> = matrix
        .extract()
        .map_err(|_| PyValueError::new_err(INVALID_MATRIX_MESSAGE))?;
    let view = array.as_array();
    if view.shape() != [2, 2] {
        return Err(PyValueError::new_err(INVALID_MATRIX_MESSAGE));
    }
    Ok([[view[[0, 0]], view[[0, 1]]], [view[[1, 0]], view[[1, 1]]]])
}

fn extract_state(amplitudes: &Bound<'_, PyAny>) -> PyResult<ketforge_core::StateVector> {
    let array: PyArrayLike1<'_, Complex64, AllowTypeChange> = amplitudes
        .extract()
        .map_err(|_| PyValueError::new_err(INVALID_STATE_MESSAGE))?;
    ketforge_core::StateVector::from_amplitudes(array.as_array().to_vec()).map_err(to_py_err)
}

/// Resolves an `initial_state` argument: an existing `StateVector` is cloned, anything else
/// is validated as amplitudes.
fn initial_state_from(value: &Bound<'_, PyAny>) -> PyResult<ketforge_core::StateVector> {
    match value.cast::<StateVector>() {
        Ok(existing) => Ok(existing.get().inner.clone()),
        Err(_) => extract_state(value),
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

#[pyclass(module = "ketforge._ketforge", frozen)]
struct StateVector {
    inner: ketforge_core::StateVector,
}

#[pymethods]
impl StateVector {
    #[new]
    fn new(amplitudes: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(StateVector {
            inner: extract_state(amplitudes)?,
        })
    }

    #[staticmethod]
    fn zero(n_qubits: usize) -> PyResult<Self> {
        let inner = ketforge_core::StateVector::zero(n_qubits).map_err(to_py_err)?;
        Ok(StateVector { inner })
    }

    #[getter]
    fn n_qubits(&self) -> usize {
        self.inner.n_qubits()
    }

    fn amplitudes<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<Complex64>> {
        PyArray1::from_slice(py, self.inner.amplitudes())
    }

    fn probabilities<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f64>> {
        PyArray1::from_vec(py, self.inner.probabilities())
    }

    #[pyo3(signature = (dtype = None, copy = None))]
    fn __array__<'py>(
        &self,
        py: Python<'py>,
        dtype: Option<Bound<'py, PyAny>>,
        copy: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        if copy == Some(false) {
            return Err(PyValueError::new_err(
                "amplitudes are always copied into a NumPy array",
            ));
        }
        let array = self.amplitudes(py).into_any();
        match dtype {
            Some(dtype) => array.call_method1("astype", (dtype,)),
            None => Ok(array),
        }
    }

    #[pyo3(signature = (shots, *, seed = None))]
    fn sample(
        &self,
        py: Python<'_>,
        shots: isize,
        seed: Option<u64>,
    ) -> PyResult<BTreeMap<String, usize>> {
        let shots = usize::try_from(shots).unwrap_or(0);
        let mut rng = match seed {
            Some(seed) => ChaCha8Rng::seed_from_u64(seed),
            None => ChaCha8Rng::try_from_rng(&mut getrandom::SysRng)
                .map_err(|e| PyRuntimeError::new_err(e.to_string()))?,
        };
        let inner = &self.inner;
        let counts = py
            .detach(|| inner.sample(shots, &mut rng))
            .map_err(to_py_err)?;
        let width = inner.n_qubits();
        Ok(counts
            .into_iter()
            .map(|(index, count)| (format!("{index:0width$b}"), count))
            .collect())
    }

    fn __len__(&self) -> usize {
        self.inner.amplitudes().len()
    }

    fn __repr__(&self) -> String {
        let amplitudes = self.inner.amplitudes();
        let shown: Vec<String> = amplitudes
            .iter()
            .take(REPR_AMPLITUDES)
            .map(|a| format!("{:.4}{:+.4}j", a.re, a.im))
            .collect();
        let ellipsis = if amplitudes.len() > REPR_AMPLITUDES {
            ", ..."
        } else {
            ""
        };
        format!(
            "StateVector(n_qubits={}, amplitudes=[{}{}])",
            self.inner.n_qubits(),
            shown.join(", "),
            ellipsis
        )
    }
}

/// A read-only view of one circuit operation.
#[pyclass(frozen, get_all, module = "ketforge._ketforge")]
struct Operation {
    name: &'static str,
    params: Vec<f64>,
    target: usize,
    controls: Vec<usize>,
    matrix: Py<PyArray2<Complex64>>,
}

/// The `Circuit` method name and parameters that rebuild a gate of this kind.
fn kind_name(kind: &GateKind) -> (&'static str, Vec<f64>) {
    match kind {
        GateKind::H => ("h", vec![]),
        GateKind::X => ("x", vec![]),
        GateKind::Y => ("y", vec![]),
        GateKind::Z => ("z", vec![]),
        GateKind::S => ("s", vec![]),
        GateKind::T => ("t", vec![]),
        GateKind::Phase(theta) => ("phase", vec![*theta]),
        GateKind::Rx(theta) => ("rx", vec![*theta]),
        GateKind::Ry(theta) => ("ry", vec![*theta]),
        GateKind::Rz(theta) => ("rz", vec![*theta]),
        GateKind::Custom(_) => ("custom", vec![]),
    }
}

fn to_operation(py: Python<'_>, operation: &GateOperation) -> Operation {
    let gate = operation.gate();
    let (name, params) = kind_name(gate.kind());
    let matrix = gate.matrix();
    let array = Array2::from_shape_fn((2, 2), |(row, col)| matrix.get(row, col));
    Operation {
        name,
        params,
        target: operation.target(),
        controls: operation.controls().to_vec(),
        matrix: PyArray2::from_owned_array(py, array).unbind(),
    }
}

#[pyclass(module = "ketforge._ketforge", subclass)]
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

            #[getter]
            fn n_qubits(&self) -> usize {
                self.inner.n_qubits()
            }

            #[getter]
            fn operations(&self, py: Python<'_>) -> Vec<Operation> {
                self.inner
                    .operations()
                    .iter()
                    .map(|operation| to_operation(py, operation))
                    .collect()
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
                        slf.inner.add_gate(operation).map_err(to_py_err)?;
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
                        slf.inner.add_gate(operation).map_err(to_py_err)?;
                    }
                    Ok(slf)
                }
            )*

            #[pyo3(signature = (matrix, target, *, controls = None))]
            fn add_gate<'py>(
                mut slf: PyRefMut<'py, Self>,
                matrix: &Bound<'py, PyAny>,
                target: isize,
                controls: Option<Vec<isize>>,
            ) -> PyResult<PyRefMut<'py, Self>> {
                let matrix = extract_2x2(matrix)?;
                let gate = Gate::new(matrix).map_err(to_py_err)?;
                let target = target_index(target);
                let controls = control_indices(controls);
                let operation = if controls.is_empty() {
                    GateOperation::new(slf.inner.n_qubits(), gate, target)
                } else {
                    GateOperation::controlled(slf.inner.n_qubits(), gate, target, &controls)
                }
                .map_err(to_py_err)?;
                slf.inner.add_gate(operation).map_err(to_py_err)?;
                Ok(slf)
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

            fn swap<'py>(
                mut slf: PyRefMut<'py, Self>,
                target1: isize,
                target2: isize,
            ) -> PyResult<PyRefMut<'py, Self>> {
                slf.inner
                    .swap(target_index(target1), target_index(target2))
                    .map_err(to_py_err)?;
                Ok(slf)
            }

            #[pyo3(signature = (*, initial_state = None))]
            fn run(
                &self,
                py: Python<'_>,
                initial_state: Option<&Bound<'_, PyAny>>,
            ) -> PyResult<StateVector> {
                let circuit = &self.inner;
                let inner = match initial_state {
                    None => py.detach(|| circuit.run()),
                    Some(initial) => {
                        let mut state = initial_state_from(initial)?;
                        py.detach(|| circuit.run_on(&mut state)).map_err(to_py_err)?;
                        state
                    }
                };
                Ok(StateVector { inner })
            }

            #[pyo3(signature = (*, initial_state = None))]
            fn run_steps(
                &self,
                py: Python<'_>,
                initial_state: Option<&Bound<'_, PyAny>>,
            ) -> PyResult<Vec<StateVector>> {
                let circuit = &self.inner;
                let steps = match initial_state {
                    None => py.detach(|| circuit.run_steps()),
                    Some(initial) => {
                        let state = initial_state_from(initial)?;
                        py.detach(|| circuit.run_steps_from(&state))
                    }
                };
                Ok(steps
                    .map_err(to_py_err)?
                    .into_iter()
                    .map(|inner| StateVector { inner })
                    .collect())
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
    m.add_class::<Circuit>()?;
    m.add_class::<Operation>()?;
    m.add_class::<StateVector>()
}
