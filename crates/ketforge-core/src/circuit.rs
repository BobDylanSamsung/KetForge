use crate::error::Error;
use crate::gate::Gate;
use crate::limits::check_qubit_count;
use crate::state_vector::StateVector;

/// An ordered list of validated single-qubit gate applications.
#[derive(Debug, Clone)]
pub struct Circuit {
    n_qubits: usize,
    ops: Vec<(Gate, usize)>,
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
        if target >= self.n_qubits {
            return Err(Error::QubitOutOfRange {
                qubit: target,
                n_qubits: self.n_qubits,
            });
        }
        self.ops.push((Gate::hadamard(), target));
        Ok(())
    }

    /// Appends a Pauli-X gate on `target`, leaving the circuit unchanged on error.
    pub fn x(&mut self, _target: usize) -> Result<(), Error> {
        todo!()
    }

    /// Appends a Pauli-Y gate on `target`, leaving the circuit unchanged on error.
    pub fn y(&mut self, _target: usize) -> Result<(), Error> {
        todo!()
    }

    /// Appends a Pauli-Z gate on `target`, leaving the circuit unchanged on error.
    pub fn z(&mut self, _target: usize) -> Result<(), Error> {
        todo!()
    }

    /// Appends a S gate on `target`, leaving the circuit unchanged on error.
    pub fn s(&mut self, _target: usize) -> Result<(), Error> {
        todo!()
    }

    /// Appends a T gate on `target`, leaving the circuit unchanged on error.
    pub fn t(&mut self, _target: usize) -> Result<(), Error> {
        todo!()
    }

    /// Appends a phase gate by `theta` on `target`; `theta` must be finite.
    pub fn phase(&mut self, _target: usize, _theta: f64) -> Result<(), Error> {
        todo!()
    }

    /// Appends a X-rotation gate by `theta` on `target`; `theta` must be finite.
    pub fn rx(&mut self, _target: usize, _theta: f64) -> Result<(), Error> {
        todo!()
    }

    /// Appends a Y-rotation gate by `theta` on `target`; `theta` must be finite.
    pub fn ry(&mut self, _target: usize, _theta: f64) -> Result<(), Error> {
        todo!()
    }

    /// Appends a Z-rotation gate by `theta` on `target`; `theta` must be finite.
    pub fn rz(&mut self, _target: usize, _theta: f64) -> Result<(), Error> {
        todo!()
    }

    /// Runs the circuit on `|0...0>`.
    pub fn statevector(&self) -> StateVector {
        let mut state = StateVector::zero(self.n_qubits).expect("qubit count validated in new");
        for (gate, target) in &self.ops {
            state
                .apply(gate, *target)
                .expect("target validated when the gate was added");
        }
        state
    }
}
