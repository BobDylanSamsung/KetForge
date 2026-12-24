"""Times KetForge against Qiskit's two state-vector simulators on the same circuit."""

import statistics
import time
from collections.abc import Callable

import numpy as np
from qiskit import QuantumCircuit  # type: ignore[import-untyped]
from qiskit.quantum_info import Statevector  # type: ignore[import-untyped]
from qiskit_aer import AerSimulator  # type: ignore[import-untyped]

from ketforge import Circuit

QUBIT_COUNTS = (16, 18, 20, 22)
REPEATS = 7


def build(n_qubits: int) -> tuple[Circuit, QuantumCircuit]:
    """A Hadamard on every qubit, a chain of CNOTs, then a different rotation on every qubit."""
    ours, theirs = Circuit(n_qubits), QuantumCircuit(n_qubits)
    for circuit in (ours, theirs):
        for qubit in range(n_qubits):
            circuit.h(qubit)
        for qubit in range(n_qubits - 1):
            circuit.cx(qubit, qubit + 1)
    for qubit in range(n_qubits):
        angle = 0.1 * (qubit + 1)
        ours.rx(qubit, angle)
        theirs.rx(angle, qubit)
    return ours, theirs


def median_ms(run: Callable[[], object]) -> float:
    """The median time of `REPEATS` runs, after one unrecorded warm-up."""
    run()
    times = []
    for _ in range(REPEATS):
        start = time.perf_counter()
        run()
        times.append(time.perf_counter() - start)
    return statistics.median(times) * 1000


def main() -> None:
    aer = AerSimulator(method="statevector", max_parallel_threads=1)
    print("| Qubits | KetForge | Qiskit `Statevector` | Qiskit Aer, 1 thread |")
    print("|---|---|---|---|")
    for n_qubits in QUBIT_COUNTS:
        ours, theirs = build(n_qubits)
        np.testing.assert_allclose(ours.run(), Statevector(theirs).data, atol=1e-12)
        saved = theirs.copy()
        saved.save_statevector()

        timings = [
            median_ms(ours.run),
            median_ms(lambda circuit=theirs: Statevector(circuit)),  # type: ignore[misc]
            median_ms(lambda circuit=saved: aer.run(circuit).result().get_statevector()),  # type: ignore[misc]
        ]
        print(f"| {n_qubits} | " + " | ".join(f"{ms:.1f} ms" for ms in timings) + " |")


if __name__ == "__main__":
    main()
