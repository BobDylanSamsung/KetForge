# Backlog

Deferred work, grouped by the milestone that triggers it. Every entry needs an ID, a trigger and a one-line description. Decided questions go in `DECISIONS.md`.

## After Milestone 3

- **BL-007: Dependency-free SVG diagrams.** Trigger: inline notebook diagrams wanted without the `plot` extra. A `_repr_svg_` renderer over `draw.layout` (`DEC-010` D3).
- **BL-008: Full-system operator in the core.** Trigger: operators needed above 4 qubits or outside `explain`. Build it by applying the kernel to each basis state; keep the `np.kron` version as a test oracle (`DEC-010` D2).
- **BL-009: Bloch spheres and reduced single-qubit states.** Trigger: a partial trace exists in the core. Per-qubit Bloch vectors for product and entangled states.
- **BL-010: Diagram packing and wrapping.** Trigger: example diagrams wider than 100 columns. Pack non-overlapping operations into one column and wrap long circuits.
- **BL-011: Interactive or animated state evolution.** Trigger: tutorial feedback asks for it. Step through `run_steps()` with widgets or animation.

- **BL-013: Named custom gates.** Trigger: users want diagrams and explanations to show their own gate names. `add_gate(matrix, target, label=None)` stores the label on the custom kind and exposes `Operation.label`; `draw` uses it instead of `U1`, `U2` and the legend. Alternative: label by Euler angles, `U(θ, φ, λ)`, which drops global phase (`DEC-010`).

## Unscheduled

- **BL-015: Mid-circuit measurement and feed-forward.** Trigger: an algorithm needs it. Shots can then no longer all be sampled from one final state, and `Circuit` needs an `enum Op` for the second kind of operation.
- **BL-016: Noise models and density matrices.** Trigger: first need to model imperfect hardware.
- **BL-017: Circuit interchange.** Trigger: circuits must move to or from another tool. Evaluate OpenQASM first.
- **BL-018: Parallel CPU, SIMD, GPU, distributed or lower-precision execution.** Trigger: Milestone 6 benchmarks show a bottleneck.
- **BL-019: Persistent sessions or remote execution.** Trigger: a use case that one in-process call cannot serve.
- **BL-020: Zero-copy input arrays.** Trigger: copying input states shows up in a profile.
- **BL-004: Multi-target unitaries.** Trigger: first need for a non-controlled two-qubit gate. `apply(&gate, targets: &[usize])` with a 2^k x 2^k matrix. Needs a dynamically sized `Gate` matrix (the const-generic `UnitaryMatrix<N>` fixes the size at compile time), a gather/scatter kernel with the single-target stride loop kept as a fast path, and `DuplicateTarget` and matrix-size errors. Not in the architecture.
  - Native swap: today `swap` records three controlled-X operations, so diagrams and explanations show three columns. Trigger: swap or Fredkin drawn as one operation. Options: a dedicated `Swap` operation with a one-pass kernel (smallest), a group tag on the three CNOTs, or a two-qubit `Gate` from this entry. `Operation.target` would become `targets`.
- **BL-006: `StateVector` equality, hashing and pickling.** Trigger: first need to compare, key or ship states between processes, for example parallel work in Milestone 6. Python `StateVector` has no `__eq__`, `__hash__` or pickle support; decide a tolerance policy for equality first.
