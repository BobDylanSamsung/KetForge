# Notes

Dated notes on non-obvious decisions and lessons.

## Deferred decisions

Not decided; revisit at the trigger.

- **Gate validation API** (trigger: Milestone 1, custom unitaries). The architecture says invalid gates are rejected when added, so `Gate::new` may need to return `Result`, which breaks callers. Decide whether `new` validates or a separate `try_new` does.
- **Qubit limit for `StateVector::from_amplitudes`** (trigger: Milestone 2, initial states). `StateVector::zero` checks `MAX_QUBITS` before allocating; `from_amplitudes` does not. Decide whether to enforce the limit or document it.
