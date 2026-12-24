//! WebAssembly bindings for KetForge.

use ketforge_core::{Gate, GateOperation, Operation, StateVector};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use wasm_bindgen::prelude::*;

fn gate_from(name: &str, theta: Option<f64>) -> Result<Gate, JsError> {
    let angle = || theta.ok_or_else(|| JsError::new(&format!("gate '{name}' needs an angle")));
    let gate = match name {
        "h" => Gate::hadamard(),
        "x" => Gate::x(),
        "y" => Gate::y(),
        "z" => Gate::z(),
        "s" => Gate::s(),
        "t" => Gate::t(),
        "phase" => Gate::phase(angle()?)?,
        "rx" => Gate::rx(angle()?)?,
        "ry" => Gate::ry(angle()?)?,
        "rz" => Gate::rz(angle()?)?,
        _ => return Err(JsError::new(&format!("unknown gate '{name}'"))),
    };
    Ok(gate)
}

fn at_step<T>(items: &[T], step: usize) -> Result<&T, JsError> {
    items
        .get(step)
        .ok_or_else(|| JsError::new(&format!("step {step} is out of range")))
}

#[wasm_bindgen]
pub struct Circuit {
    inner: ketforge_core::Circuit,
}

#[wasm_bindgen]
impl Circuit {
    #[wasm_bindgen(constructor)]
    pub fn new(n_qubits: usize) -> Result<Circuit, JsError> {
        Ok(Circuit {
            inner: ketforge_core::Circuit::new(n_qubits)?,
        })
    }

    /// Appends a gate by its Python method name; `theta` is ignored by gates without an angle.
    pub fn gate(
        &mut self,
        name: &str,
        target: usize,
        controls: &[usize],
        theta: Option<f64>,
    ) -> Result<(), JsError> {
        let gate = gate_from(name, theta)?;
        let operation = GateOperation::controlled(self.inner.n_qubits(), gate, target, controls)?;
        Ok(self.inner.add_gate(operation)?)
    }

    pub fn swap(&mut self, target1: usize, target2: usize) -> Result<(), JsError> {
        Ok(self.inner.swap(target1, target2)?)
    }

    /// Runs on `|0...0>`, keeping the state before the first operation and after each one.
    #[wasm_bindgen(js_name = runSteps)]
    pub fn run_steps(&self) -> Result<Run, JsError> {
        Ok(Run {
            operations: self.inner.operations().to_vec(),
            states: self.inner.run_steps()?,
        })
    }
}

/// The states of one run. Step 0 is the initial state; step `k` follows `k` operations.
#[wasm_bindgen]
pub struct Run {
    operations: Vec<Operation>,
    states: Vec<StateVector>,
}

#[wasm_bindgen]
impl Run {
    /// Returns `[re, im]` for each basis state, flattened.
    pub fn amplitudes(&self, step: usize) -> Result<Vec<f64>, JsError> {
        let state = at_step(&self.states, step)?;
        Ok(state
            .amplitudes()
            .iter()
            .flat_map(|a| [a.re, a.im])
            .collect())
    }

    /// Returns `[x, y, z]` for each qubit, flattened.
    pub fn bloch(&self, step: usize) -> Result<Vec<f64>, JsError> {
        let state = at_step(&self.states, step)?;
        let mut vectors = Vec::with_capacity(3 * state.n_qubits());
        for qubit in 0..state.n_qubits() {
            vectors.extend(state.bloch_vector(qubit)?);
        }
        Ok(vectors)
    }

    /// Returns `[from, to, re, im]` for each flow from `step` to the next step, flattened.
    #[wasm_bindgen(js_name = amplitudeFlows)]
    pub fn amplitude_flows(&self, step: usize) -> Result<Vec<f64>, JsError> {
        let operation = at_step(&self.operations, step)?;
        let flows = operation.amplitude_flows(&self.states[step])?;
        Ok(flows
            .iter()
            .flat_map(|f| [f.from as f64, f.to as f64, f.amplitude.re, f.amplitude.im])
            .collect())
    }

    /// Samples the final state, returning the count of each basis state in index order.
    pub fn sample(&self, shots: usize, seed: u64) -> Result<Vec<usize>, JsError> {
        let state = at_step(&self.states, self.operations.len())?;
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut counts = vec![0; state.amplitudes().len()];
        for (index, count) in state.sample(shots, &mut rng)? {
            counts[index] = count;
        }
        Ok(counts)
    }
}
