# KET-3.0: Visualisation and mathematical explanation

Ticket: `KET-3.0` (local ID). Milestone 3 (Visualisation). Plan steps S1 to S6 are work packages KET-3.1 to KET-3.6.

## Goal

Make circuits, gate maths and state evolution visible from scripts, terminals and notebooks, without a second circuit model or changes to the kernel. Record the design in `ARCHITECTURE.md` and the work packages in `IMPLEMENTATION_PLAN.md`. KET-3.6 adds `Circuit` presentation methods and one combined figure over the pieces from KET-3.1 to KET-3.5.

## Non-goals

- Dependency-free SVG output, `_repr_svg_` without matplotlib (`BL-007`).
- A full-system operator built in the core (`BL-008`).
- Bloch spheres and reduced single-qubit states; they need a partial trace (`BL-009`).
- Diagram column packing and line wrapping (`BL-010`).
- Animated or interactive state evolution (`BL-011`).
- Exact symbolic forms (sympy) or a general visualisation framework.
- Custom figure layouts beyond `ax=` composition, and mathtext or LaTeX explanations inside figures (KET-3.6).

## Requirements

These requirements belong to the Milestone 3 packages; this package records them.

- R1: Python shall expose `Circuit.n_qubits` and `Circuit.operations`. Each operation is a read-only record with `name` (the Python gate method that recreates it, e.g. `"rx"`, or `"custom"` for a matrix added with `add_gate`), `params`, `target`, `controls` (caller order) and its 2x2 `matrix` (`complex128`).
- R2: `str(circuit)` (so `print(circuit)`) shall render a Unicode diagram: qubit 0 on the top wire, one column per operation in execution order, `●` for controls joined to the target, `⊕` for a controlled X, and labels with parameters (`Rx(π/2)`). Custom gates are labelled `U1`, `U2` … in order of first appearance, gates with equal matrices share a label, and a legend below the diagram lists each matrix. SWAP appears as its three CNOTs.
- R2a: `ketforge.plot.plot_circuit(circuit, ax=None)` shall draw the same diagram as a matplotlib figure from the same layout as R2 (same columns, wire order and labels), so `savefig` produces SVG or PNG.
- R3: `circuit.run_steps(*, initial_state=None)` shall return a list of k+1 `StateVector`s: the initial state and the state after each of the k operations, computed in one core call. `initial_state` is accepted and validated exactly as in `circuit.run`. If n exceeds `MAX_STEP_QUBITS` (12), it shall raise `ValueError` naming the limit.
- R4: `ketforge.explain(circuit, *, initial_state=None)` shall give, for each step, the gate matrix; the full-system operator in factored form (qubit n−1 leftmost: `I ⊗ H ⊗ I`; one control, e.g. `cx(0, 1)`: `I ⊗ |0⟩⟨0| + X ⊗ |1⟩⟨1|`; several controls: `I − P + P_G`, where `P` puts `|1⟩⟨1|` on every control); the dense operator when n ≤ `MAX_OPERATOR_QUBITS` (4); and the states before and after in ket notation. Each step opens with the call that recreates the operation (`x(1, controls=[0])`) and a one-line description. The result is readable as plain text (`str`) and as LaTeX (`latex()`, `_repr_latex_`).
- R5: For every step, the explained operator applied to ψ_k shall equal ψ_{k+1} within `1e-12`.
- R6: `ketforge.plot.plot_state(state, ax=None)` shall take a `StateVector` (or any array NumPy converts to `complex128`) and draw probabilities as bars, with phase as a cyclic colour and little-endian basis labels written as kets (`|01⟩`).
- R6a: `ketforge.plot.plot_counts(counts, ax=None)` shall draw the `dict[str, int]` returned by `StateVector.sample` as bars in ascending key order, labelled with the keys unchanged.
- R6b: matplotlib is the optional extra `ketforge[plot]`; if it is missing, `ketforge.plot` raises `ImportError` naming the extra.
- R7: Formatting shall show 0, ±1, ±i, ±1/2, ±1/√2, ±√3/2 and π-fractions of angles exactly; any other value is rounded to a `decimals` argument.
- R8: `Circuit.explain(*, initial_state=None, decimals=3)` shall return the same `Explanation` as `ketforge.explain`.
- R9: `Circuit.plot_circuit(ax=None)` shall draw the circuit as `plot.plot_circuit` does.
- R10: `Circuit.plot_state(*, initial_state=None, ax=None)` shall plot the state after running the circuit from `initial_state` (default `|0…0⟩`).
- R11: `Circuit.plot_sample(shots, *, seed=None, initial_state=None, ax=None)` shall plot the counts of `circuit.run(initial_state=…).sample(shots, seed=seed)`; the same seed gives the same figure.
- R12: `Circuit.plot(*, initial_state=None, shots=None, seed=None, explain=False, layout="horizontal")` shall return one `Figure`. With `layout="horizontal"` the circuit sits between the input state (left, only when `initial_state` is given) and the output state (right), both as horizontal bars with kets on the y axis, so it reads input → circuit → output. With `layout="vertical"` the circuit is on top and the input and output states are below it, joined on one probability axis with no repeated axis title or values. In both layouts the counts (when `shots` is given) and the explanation text (when `explain` is true) follow below, the state panels share one colourbar and the panels do not overlap.
- R13: When `explain` is true, the explanation panel shall contain exactly `str(explain(circuit, initial_state=initial_state))`, so the `MAX_STEP_QUBITS` limit applies.
- R14: If `seed` is given without `shots`, then `Circuit.plot` shall raise `ValueError`.
- R15: `import ketforge` and `Circuit.explain` shall not import matplotlib; the plot methods shall raise the existing `ImportError` naming `ketforge[plot]` when it is missing.
- R16: If `layout` is neither `"horizontal"` nor `"vertical"`, then `Circuit.plot` shall raise `ValueError`.

## Decisions

- D1: Chose a `Gate` that stores its `GateKind` (`H | X | Y | Z | S | T | Phase(θ) | Rx(θ) | Ry(θ) | Rz(θ) | Custom(UnitaryMatrix<2>)`) beside its matrix, over computing the matrix from the kind. Every constructor sets both and the fields are crate-private, so they cannot drift from outside the module. `Gate::new` keeps the supplied matrix and reports a named kind when it matches one within the input tolerance; `phase(π/2)` and `phase(π/4)` report `S` and `T`. `==` compares matrices exactly and ignores the kind; `approx_eq` compares within the input tolerance, because a tolerant `PartialEq` is not transitive. A label on `GateOperation` (can drift from the matrix) and a Python shadow list (breaks `DEC-002`'s single representation) were rejected. Supersedes "matrix only" in `DEC-001`; θ finiteness checks stay in the constructors.
- D2: Chose to build the full-system operator with `np.kron` in `ketforge.explain` over building it in the core, because the tensor product is what the explanation teaches and it gives an independent check (R5). Presentation maths (`np.kron`, `|a|²`, formatting) is allowed in `explain` and `plot` only, never on the execution path. Moving it to the core is `BL-008`.
- D3: Chose text and LaTeX strings (no new runtime dependency; notebooks render LaTeX through MathJax) plus optional matplotlib figures over a hand-written SVG generator. `draw.layout(circuit)` computes one layout that both the text and matplotlib renderers read, so SVG and PNG come from `savefig`.
- D4: Chose plain modules `ketforge/draw.py`, `explain.py` and `plot.py` over a separate package, because `ARCHITECTURE.md` §3 already gives plotting to Python. `explain` and `plot` are functions taking a circuit. `ketforge.Circuit` is a thin Python subclass of the native class whose only addition is `__str__`, which calls `draw.render`: a compiled class cannot gain Python methods afterwards, and the native module must not import the Python package. There is no public `draw` function, because it would duplicate `str(circuit)`. `Circuit` methods for `explain` and the plots were added in KET-3.6 (D10).
- D5: Chose per-feature size limits: none for diagrams, 12 qubits for step states (enforced in the core, about (k+1) × 64 KiB; checked before the zero state is allocated), 4 qubits for dense operators (a 16x16 matrix is the largest that is readable).
- D6: Chose per-step states from one core call over building prefix circuits in Python, which is O(k²) and breaks "one call per run".
- D7: Chose a separate Milestone 3 (Visualisation) ahead of the release milestone, now Milestone 4, over one combined milestone, so feature acceptance and release acceptance stay distinct.
- D8: Chose `circuit.run_steps()` as a `Circuit` execution method returning `list[StateVector]` over `statevectors()` returning a `(k+1, 2^n)` array, because execution methods are verbs (`DEC-008` D4) and `run` already returns a `StateVector` that owns read-out (`DEC-008` D7), so each step can be read with `probabilities()`, `sample()` or `plot_state` like any final state. Chose `draw`, `explain` and the plots as module functions taking a circuit over `Circuit` methods, because they are Python presentation code and the PyO3 class should not call back into Python. `Circuit` methods were added in KET-3.6 (D10), which supersedes this on that point.
- D9: Chose to bring `initial_state` for step states and `plot_counts` into Milestone 3 over keeping them deferred, because Milestone 2 has landed: `run_steps` reuses `run`'s initial-state handling, and `plot_counts` reads the existing `sample` output. Closes the deferred "visualisation for Milestone 2 features" entry, so it gets no `BL` ID.
- D10: Chose `Circuit` methods that delegate to the module functions over replacing them, because `plot_state` and `plot_counts` take a state or counts and must stay functions, and `ketforge.explain(circuit)` is documented. Supersedes D4 and D8 on "functions over methods"; their stated obstacle (a PyO3 class calling back into Python) was removed by the Python `Circuit` subclass. Closes `BL-014`.
- D11: Chose `plot_circuit` for the figure method over `draw`, so all figure methods share the `plot_` prefix and `str(circuit)` remains the only text diagram.
- D12: Chose `plot.plot_run(circuit, …) -> Figure` as the implementation with `Circuit.plot` as its wrapper, so the figure is testable without the method and `circuit.py` stays free of matplotlib.
- D13: Chose to raise on `seed` without `shots` over ignoring it, so a typo cannot pass as a seeded run.
- D14: Chose lazy `ketforge.plot` imports inside the methods over a top-level import, so `import ketforge` stays NumPy-only.
- D15: Chose a `layout` flag (`"horizontal"` default, `"vertical"`) over one fixed layout, because it only moves panels and keeps the return type and contents fixed; the horizontal default reads as a transformation and puts kets on the y axis, which avoids crowded labels. Chose to join the vertical layout's two state panels on one y axis over repeating the axis.

## Design

**Core (KET-3.1, KET-3.3).** `Gate` wraps a private `GateKind`, so variants cannot be built around the validating constructors. `Gate::matrix() -> UnitaryMatrix<2>` holds one formula per kind (the rotation formulas already in the `rx`/`ry`/`rz` docs); `Custom` returns its stored matrix. The kernel computes the matrix once per operation and is otherwise unchanged. `Gate::kind()`, the `GateOperation` getters (`gate`, `target`, `controls`) and `Circuit::operations() -> &[GateOperation]` are read-only. `Circuit::run_steps()` and `Circuit::run_steps_from(&StateVector)` mirror `run` and `run_on`: both check `MAX_STEP_QUBITS` (in `limits.rs`) before allocating, `run_steps_from` also checks the state size, and both run the `run_on` loop, keeping a clone of the state after each operation.

**Bindings.** The frozen pyclass `Operation` is built from `GateOperation`; `name` is the Python gate method name, or `"custom"`. `run_steps` sits beside `run` and shares its initial-state resolution (`None`, a `StateVector`, or an array validated by `from_amplitudes`) through one helper; it releases the GIL and wraps each core state in a `StateVector`. `Circuit.n_qubits` is a read-only property. Error mapping follows `DEC-002`.

**Python.** `draw.layout` produces columns of wire cells (`control`, `target(label)`, `cross`, `wire`); the text renderer joins them, and `plot.plot_circuit` draws the same cells as patches and lines. `explain` pairs `operations` with `run_steps` and builds the operator as a Kronecker product of `I`, `G`, `|0⟩⟨0|` and `|1⟩⟨1|` factors, ordered from qubit n−1 to qubit 0. `plot` imports matplotlib lazily; `plot_state` and `plot_counts` share the little-endian bar-label convention with `sample` keys.

**Circuit methods and master plot (KET-3.6).** `circuit.py` gains five thin methods. `explain` needs no matplotlib. The plot methods do `from ketforge import plot` in the body, run the native `run`, and call the module functions. `plot_run` builds `plt.figure(layout="constrained")` with a `GridSpec`; row heights follow the qubit count (circuit), 1 (states), 1 (counts) and the line count (explanation). It reuses `plot_circuit` and `plot_counts` and a private `_draw_state(ax, state, colorbar)` shared with `plot_state`, then attaches one `fig.colorbar` to the state axes. Panels are titled `input`, `output` and `counts`. The explanation panel is an axis-off axes with `ax.text(0, 1, text, family="monospace", va="top")`; the figure grows with the text. Execution stays in the core.

**Little-endian display.** Qubit 0 is on the top wire, rightmost in kets and count keys, and the rightmost factor in a tensor product.

## Open questions / risks

- Milestones 1 and 2 are merged, so Milestone 3 has no open dependency. Its decisions are recorded as `DEC-010` (`DEC-008` and `DEC-009` belong to KET-2.1 and KET-2.2).
- The 12- and 4-qubit limits are judgement calls; revisit them with real tutorial use.
- A 4-qubit explanation is about 40 lines, so `plot(explain=True)` is tall (opt-in); wide circuits make a wide panel (`BL-010`).
