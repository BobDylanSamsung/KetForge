use crate::error::Error;
use crate::gate::Gate;
use crate::gate_operation::GateOperation;
use crate::limits::{check_qubit_count, check_step_qubits};
use crate::operation::{Operation, SwapOperation};
use crate::state_vector::StateVector;

/// An ordered list of validated operations.
#[derive(Debug, Clone)]
pub struct Circuit {
    n_qubits: usize,
    ops: Vec<Operation>,
}

impl Circuit {
    /// Creates an empty circuit on `n_qubits` qubits.
    pub fn new(n_qubits: usize) -> Result<Circuit, Error> {
        check_qubit_count(n_qubits)?;
        Ok(Circuit {
            n_qubits,
            ops: Vec::new(),
        })
    }

    pub fn n_qubits(&self) -> usize {
        self.n_qubits
    }

    pub fn operations(&self) -> &[Operation] {
        &self.ops
    }

    /// Appends a Hadamard on `target`, leaving the circuit unchanged on error.
    pub fn h(&mut self, target: usize) -> Result<(), Error> {
        self.add_gate(GateOperation::new(self.n_qubits, Gate::hadamard(), target)?)
    }

    /// Appends a Pauli-X gate on `target`, leaving the circuit unchanged on error.
    pub fn x(&mut self, target: usize) -> Result<(), Error> {
        self.add_gate(GateOperation::new(self.n_qubits, Gate::x(), target)?)
    }

    /// Appends a Pauli-Y gate on `target`, leaving the circuit unchanged on error.
    pub fn y(&mut self, target: usize) -> Result<(), Error> {
        self.add_gate(GateOperation::new(self.n_qubits, Gate::y(), target)?)
    }

    /// Appends a Pauli-Z gate on `target`, leaving the circuit unchanged on error.
    pub fn z(&mut self, target: usize) -> Result<(), Error> {
        self.add_gate(GateOperation::new(self.n_qubits, Gate::z(), target)?)
    }

    /// Appends a S gate on `target`, leaving the circuit unchanged on error.
    pub fn s(&mut self, target: usize) -> Result<(), Error> {
        self.add_gate(GateOperation::new(self.n_qubits, Gate::s(), target)?)
    }

    /// Appends a T gate on `target`, leaving the circuit unchanged on error.
    pub fn t(&mut self, target: usize) -> Result<(), Error> {
        self.add_gate(GateOperation::new(self.n_qubits, Gate::t(), target)?)
    }

    /// Appends a phase gate by `theta` on `target`, leaving the circuit unchanged on error.
    pub fn phase(&mut self, target: usize, theta: f64) -> Result<(), Error> {
        GateOperation::validate_target(self.n_qubits, target)?;
        let operation = GateOperation::new(self.n_qubits, Gate::phase(theta)?, target)?;
        self.add_gate(operation)
    }

    /// Appends a X-rotation gate by `theta` on `target`, leaving the circuit unchanged on error.
    pub fn rx(&mut self, target: usize, theta: f64) -> Result<(), Error> {
        GateOperation::validate_target(self.n_qubits, target)?;
        let operation = GateOperation::new(self.n_qubits, Gate::rx(theta)?, target)?;
        self.add_gate(operation)
    }

    /// Appends a Y-rotation gate by `theta` on `target`, leaving the circuit unchanged on error.
    pub fn ry(&mut self, target: usize, theta: f64) -> Result<(), Error> {
        GateOperation::validate_target(self.n_qubits, target)?;
        let operation = GateOperation::new(self.n_qubits, Gate::ry(theta)?, target)?;
        self.add_gate(operation)
    }

    /// Appends a Z-rotation gate by `theta` on `target`, leaving the circuit unchanged on error.
    pub fn rz(&mut self, target: usize, theta: f64) -> Result<(), Error> {
        GateOperation::validate_target(self.n_qubits, target)?;
        let operation = GateOperation::new(self.n_qubits, Gate::rz(theta)?, target)?;
        self.add_gate(operation)
    }

    /// Appends a CNOT gate controlled by `control` targeting `target`.
    pub fn cx(&mut self, control: usize, target: usize) -> Result<(), Error> {
        self.add_gate(GateOperation::controlled(
            self.n_qubits,
            Gate::x(),
            target,
            &[control],
        )?)
    }

    /// Appends a controlled-Z gate controlled by `control` targeting `target`.
    pub fn cz(&mut self, control: usize, target: usize) -> Result<(), Error> {
        self.add_gate(GateOperation::controlled(
            self.n_qubits,
            Gate::z(),
            target,
            &[control],
        )?)
    }

    /// Appends a controlled-phase gate by `theta` controlled by `control` targeting `target`.
    pub fn cp(&mut self, control: usize, target: usize, theta: f64) -> Result<(), Error> {
        GateOperation::validate_qubits(self.n_qubits, target, &[control])?;
        let operation =
            GateOperation::controlled(self.n_qubits, Gate::phase(theta)?, target, &[control])?;
        self.add_gate(operation)
    }

    /// Appends a Toffoli gate controlled by `control1` and `control2` targeting `target`.
    pub fn ccx(&mut self, control1: usize, control2: usize, target: usize) -> Result<(), Error> {
        self.add_gate(GateOperation::controlled(
            self.n_qubits,
            Gate::x(),
            target,
            &[control1, control2],
        )?)
    }

    /// Appends a swap of two qubits, leaving the circuit unchanged on error.
    pub fn swap(&mut self, target1: usize, target2: usize) -> Result<(), Error> {
        let swap = SwapOperation::new(self.n_qubits, target1, target2)?;
        self.ops.push(Operation::Swap(swap));
        Ok(())
    }

    /// Appends a gate operation for later execution, leaving the circuit unchanged on error.
    pub fn add_gate(&mut self, operation: GateOperation) -> Result<(), Error> {
        operation.validate_for(self.n_qubits)?;
        self.ops.push(Operation::Gate(operation));
        Ok(())
    }

    /// Runs the circuit on `|0...0>`.
    pub fn run(&self) -> StateVector {
        let mut state = StateVector::zero(self.n_qubits).expect("qubit count validated in new");
        self.run_on(&mut state)
            .expect("zero state has the circuit's qubit count");
        state
    }

    /// Runs the circuit on `state` in place, leaving it unchanged on error.
    ///
    /// Returns `StateSizeMismatch` if `state` does not have the circuit's qubit count.
    pub fn run_on(&self, state: &mut StateVector) -> Result<(), Error> {
        if self.n_qubits != state.n_qubits() {
            return Err(Error::StateSizeMismatch {
                expected: self.n_qubits,
                actual: state.n_qubits(),
            });
        }
        for operation in &self.ops {
            operation.apply_unchecked(state);
        }
        Ok(())
    }

    /// Runs the circuit on `|0...0>`, returning the state before the first operation and after each one.
    ///
    /// Returns `TooManyQubits` above `MAX_STEP_QUBITS`.
    pub fn run_steps(&self) -> Result<Vec<StateVector>, Error> {
        check_step_qubits(self.n_qubits)?;
        let state = StateVector::zero(self.n_qubits).expect("qubit count validated in new");
        self.run_steps_from(&state)
    }

    /// Runs the circuit on `initial`, returning it and the state after each operation.
    ///
    /// Returns `TooManyQubits` above `MAX_STEP_QUBITS`, or `StateSizeMismatch` if `initial`
    /// does not have the circuit's qubit count.
    pub fn run_steps_from(&self, initial: &StateVector) -> Result<Vec<StateVector>, Error> {
        if initial.n_qubits() != self.n_qubits() {
            return Err(Error::StateSizeMismatch {
                expected: self.n_qubits(),
                actual: initial.n_qubits(),
            });
        }
        check_step_qubits(self.n_qubits)?;

        let mut state = initial.clone();
        let mut step_states = vec![state.clone()];

        for operation in &self.ops {
            operation.apply_unchecked(&mut state);
            step_states.push(state.clone());
        }

        Ok(step_states)
    }
}
