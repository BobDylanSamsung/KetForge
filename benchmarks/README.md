# Benchmark

`just bench` times KetForge against Qiskit's two state-vector simulators, and first checks that KetForge and `Statevector` agree on every circuit.

| Qubits | KetForge | Qiskit `Statevector` | Qiskit Aer, 1 thread |
|---|---|---|---|
| 16 | 3.8 ms | 21.5 ms | 6.0 ms |
| 18 | 17.1 ms | 81.9 ms | 22.3 ms |
| 20 | 78.2 ms | 301.6 ms | 94.2 ms |
| 22 | 589.9 ms | 3445.5 ms | 471.7 ms |

- **Circuit:** a Hadamard on every qubit, a chain of CNOTs, then a different X rotation on every qubit.
- **Timing:** the median of 7 runs after one warm-up. Each run starts from a built circuit and ends with the final state.
- **Machine:** a 4-core cloud virtual machine, Intel Xeon at 2.30 GHz, on Linux with Python 3.13, on 2026-12-24. Expect different times on yours.

KetForge uses one thread, so Aer is limited to one here. Aer uses every core by default, and is faster than this when it does. It also overtakes KetForge at 22 qubits even on one thread. This is one circuit shape, so it does not show how either behaves on others.
