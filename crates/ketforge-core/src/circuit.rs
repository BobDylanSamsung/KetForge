use crate::error::Error;
use crate::gate::Gate;
use crate::gate_operation::GateOperation;
use crate::limits::check_qubit_count;
use crate::state_vector::StateVector;

/// A target qubit index validated against its circuit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Target(usize);

/// An ordered list of validated single-qubit gate applications.
#[derive(Debug, Clone)]
pub struct Circuit {
    n_qubits: usize,
    ops: Vec<(Gate, Target)>,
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

    /// Appends a Hadamard on `target`, leaving the circuit unchanged on error.
    pub fn h(&mut self, target: usize) -> Result<(), Error> {
        let target = self.validate_target(target)?;
        self.push(Gate::hadamard(), target);
        Ok(())
    }

    /// Appends a Pauli-X gate on `target`, leaving the circuit unchanged on error.
    pub fn x(&mut self, target: usize) -> Result<(), Error> {
        let target = self.validate_target(target)?;
        self.push(Gate::x(), target);
        Ok(())
    }

    /// Appends a Pauli-Y gate on `target`, leaving the circuit unchanged on error.
    pub fn y(&mut self, target: usize) -> Result<(), Error> {
        let target = self.validate_target(target)?;
        self.push(Gate::y(), target);
        Ok(())
    }

    /// Appends a Pauli-Z gate on `target`, leaving the circuit unchanged on error.
    pub fn z(&mut self, target: usize) -> Result<(), Error> {
        let target = self.validate_target(target)?;
        self.push(Gate::z(), target);
        Ok(())
    }

    /// Appends a S gate on `target`, leaving the circuit unchanged on error.
    pub fn s(&mut self, target: usize) -> Result<(), Error> {
        let target = self.validate_target(target)?;
        self.push(Gate::s(), target);
        Ok(())
    }

    /// Appends a T gate on `target`, leaving the circuit unchanged on error.
    pub fn t(&mut self, target: usize) -> Result<(), Error> {
        let target = self.validate_target(target)?;
        self.push(Gate::t(), target);
        Ok(())
    }

    /// Appends a phase gate by `theta` on `target`, leaving the circuit unchanged on error.
    pub fn phase(&mut self, target: usize, theta: f64) -> Result<(), Error> {
        let target = self.validate_target(target)?;
        self.push(Gate::phase(theta)?, target);
        Ok(())
    }

    /// Appends a X-rotation gate by `theta` on `target`, leaving the circuit unchanged on error.
    pub fn rx(&mut self, target: usize, theta: f64) -> Result<(), Error> {
        let target = self.validate_target(target)?;
        self.push(Gate::rx(theta)?, target);
        Ok(())
    }

    /// Appends a Y-rotation gate by `theta` on `target`, leaving the circuit unchanged on error.
    pub fn ry(&mut self, target: usize, theta: f64) -> Result<(), Error> {
        let target = self.validate_target(target)?;
        self.push(Gate::ry(theta)?, target);
        Ok(())
    }

    /// Appends a Z-rotation gate by `theta` on `target`, leaving the circuit unchanged on error.
    pub fn rz(&mut self, target: usize, theta: f64) -> Result<(), Error> {
        let target = self.validate_target(target)?;
        self.push(Gate::rz(theta)?, target);
        Ok(())
    }

    /// Appends a CNOT gate controlled by `control` targeting `target`.
    pub fn cx(&mut self, _control: usize, _target: usize) -> Result<(), Error> {
        todo!()
    }

    /// Appends a controlled-Z gate controlled by `control` targeting `target`.
    pub fn cz(&mut self, _control: usize, _target: usize) -> Result<(), Error> {
        todo!()
    }

    /// Appends a controlled-phase gate by `theta` controlled by `control` targeting `target`.
    pub fn cp(&mut self, _control: usize, _target: usize, _theta: f64) -> Result<(), Error> {
        todo!()
    }

    /// Appends a Toffoli gate controlled by `control1` and `control2` targeting `target`.
    pub fn ccx(&mut self, _control1: usize, _control2: usize, _target: usize) -> Result<(), Error> {
        todo!()
    }

    /// Adds a gate operation to the circuit, leaving the circuit unchanged on error.
    pub fn apply(&mut self, _operation: GateOperation) -> Result<(), Error> {
        todo!()
    }

    fn validate_target(&self, target: usize) -> Result<Target, Error> {
        if target >= self.n_qubits {
            return Err(Error::QubitOutOfRange {
                qubit: target,
                n_qubits: self.n_qubits,
            });
        }
        Ok(Target(target))
    }

    fn push(&mut self, gate: Gate, target: Target) {
        self.ops.push((gate, target));
    }

    /// Runs the circuit on `|0...0>`.
    pub fn statevector(&self) -> StateVector {
        let mut state = StateVector::zero(self.n_qubits).expect("qubit count validated in new");
        for (gate, target) in &self.ops {
            state
                .apply(gate, target.0)
                .expect("target validated when the gate was added");
        }
        state
    }
}
