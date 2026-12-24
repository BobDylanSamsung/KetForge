# Backlog

Deferred work, grouped by the milestone that triggers it. Every entry needs an ID, a trigger and a one-line description. Decided questions go in `DECISIONS.md`.

## After Milestone 3

- **BL-007: Dependency-free SVG diagrams.** Trigger: inline notebook diagrams wanted without the `plot` extra. A `_repr_svg_` renderer over `draw.layout` (`DEC-010` D3).
- **BL-008: Full-system operator in the core.** Trigger: operators needed above 4 qubits or outside `explain`. Build it by applying the kernel to each basis state; keep the `np.kron` version as a test oracle (`DEC-010` D2).
- **BL-009: Bloch vectors in Python.** Trigger: KET-5.2 adds them to the core and Python users ask for them. Expose per-qubit Bloch vectors on `StateVector` and draw them in `ketforge.plot`.
- **BL-010: Diagram packing and wrapping.** Trigger: example diagrams wider than 100 columns. Pack non-overlapping operations into one column and wrap long circuits.

- **BL-013: Named custom gates.** Trigger: users want diagrams and explanations to show their own gate names. `add_gate(matrix, target, label=None)` stores the label on the custom kind and exposes `Operation.label`; `draw` uses it instead of `U1`, `U2` and the legend. Alternative: label by Euler angles, `U(θ, φ, λ)`, which drops global phase (`DEC-010`).

## After Milestone 4

- **BL-024: Prebuilt wheels and PyPI.** Trigger: people want KetForge without cloning it or installing Rust. Build wheels in CI and publish them.

## After Milestone 5

- **BL-021: Publish the circuit builder.** Trigger: the page is worth sharing. Deploy the static build, for example to GitHub Pages.
- **BL-022: Controlled swap.** Trigger: an algorithm or a user needs a Fredkin gate. Give the swap operation a control mask, `swap(a, b, controls=...)` and controls in the circuit builder.
- **BL-023: Notebook widget.** Trigger: tutorial feedback asks for interaction inside a notebook. Reuse the circuit builder's views.

## Unscheduled

- **BL-015: Mid-circuit measurement and feed-forward.** Trigger: an algorithm needs it. Shots can then no longer all be sampled from one final state, and `Operation` needs a variant that is not unitary, so `run`, `run_steps` and `explain` need a new design.
- **BL-016: Noise models and density matrices.** Trigger: first need to model imperfect hardware.
- **BL-017: Circuit interchange.** Trigger: circuits must move to or from another tool. Evaluate OpenQASM first.
- **BL-018: Parallel CPU, SIMD, GPU, distributed or lower-precision execution.** Trigger: Milestone 7 benchmarks show a bottleneck.
- **BL-019: Persistent sessions or remote execution.** Trigger: a use case that one in-process call cannot serve.
- **BL-020: Zero-copy input arrays.** Trigger: copying input states shows up in a profile.
- **BL-004: Multi-target unitaries.** Trigger: first need for a non-controlled two-qubit gate. `apply(&gate, targets: &[usize])` with a 2^k x 2^k matrix. Needs a dynamically sized `Gate` matrix (the const-generic `UnitaryMatrix<N>` fixes the size at compile time), a gather/scatter kernel with the single-target stride loop kept as a fast path, and `DuplicateTarget` and matrix-size errors. Not in the architecture.
- **BL-006: `StateVector` equality, hashing and pickling.** Trigger: first need to compare, key or ship states between processes, for example parallel work in Milestone 7. Python `StateVector` has no `__eq__`, `__hash__` or pickle support; decide a tolerance policy for equality first.
