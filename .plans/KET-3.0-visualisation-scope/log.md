# KET-3.0 log

## 2026-12-23: S1 deviates from spec D1

- `Gate` stores `matrix` and `kind` rather than computing the matrix from `Gate(GateKind)`. Every constructor sets both; the fields are crate-private.
- `==` is by exact matrix, not structural: `s() == phase(π/2)`. Tolerant comparison is the explicit `UnitaryMatrix::approx_eq` / `Gate::approx_eq`, because a tolerant `PartialEq` is not transitive.
- `Gate::new` recognises H, X, Y, Z, S and T within `INPUT_TOLERANCE` and reports that kind; the stored matrix is the one supplied, so execution is unchanged. `phase(π/2)` and `phase(π/4)` report `S` and `T`.
- Rust `Gate::kind()` and Python `Operation.name` stay as distinct names.
- Plan S1 test bullets for equality and the `Custom` constructor case are superseded by `tests/gates.rs` and `tests/operations.rs`; spec D1 and the S1 gotcha on `gate_new_accepts_unitary_matrices` need rewording.

## 2026-12-23: S2 deviations

- `draw.layout(circuit)` returns a `Layout(columns, legend)` dataclass, not `list[list[Cell]]`, so custom-gate labels carry their matrices to every renderer.
- There is no public `draw` function. `ketforge.Circuit` is a Python subclass of the native class whose `__str__` calls `draw.render`, so the native module never imports Python code (spec D4, `DEC-010` D4).
- Custom gates are labelled `U1`, `U2` … with a legend (spec R2); `format_complex` and `matrix_text` moved from S3 to S2.
- Follow-ups: `BL-013` (named custom gates), `BL-014` (`explain` and `plot` as methods).

## 2026-12-24: S3 deviations

- Each step starts with the call that recreates it (`x(1, controls=[0])`), then an English description line, then the gate matrix and operator as multi-line blocks; the plan listed only matrices and kets.
- `Step` gains `label` and `operator` (`None` above `MAX_OPERATOR_QUBITS`). `factored_form` takes an optional `label` so custom gates keep the same `U1`, `U2` … names in every step; `draw.gate_label` is now public for this.
- `_format.py` gains `format_ket`, `matrix_block`, `matrix_latex` and `latex` (text-to-LaTeX conversion), instead of a LaTeX flag on `factored_form`.
- The random-circuit builders moved from `tests/test_random_circuits.py` to `tests/common.py` so `test_explain.py` does not import across test modules.
- `check_step_qubits` in `limits.rs` is shared by `run_steps` and `run_steps_from`; the limit is checked before the zero state is allocated.

## 2026-12-24: S4 deviations

- The controlled-X target is drawn as a circled plus (patches and lines), not as a `⊕` text label, so `ax.texts` holds only gate labels and the custom-gate legend.
- Wire lines carry `gid="wire"` so tests can count them without depending on geometry.
- The custom-gate legend is one text block under the figure, using `matrix_text` as in the text diagram.
- `tests/conftest.py` selects the Agg backend; matplotlib is in both the `plot` extra and the dev group.
- The legend test uses a quarter-turn matrix: `add_gate` with `[[0, 1], [1, 0]]` is recognised as the named `X` and gets no `U1` label.
- `examples/bell.py` now draws the circuit figure and takes an optional output path, so it needs `ketforge[plot]`; `BL-014` (`explain` and `plot` as `Circuit` methods) is still open.

## 2026-12-24: S5 deviations

- State bars have a thin black edge because phase 0 is almost white in `twilight`.
- `plot_state` raises `ValueError` for a length that is not a power of two of at least 2; this check was not in the spec.
- The plan's separate `examples/visualise_bell.py` is folded into `examples/bell.py`, which writes the circuit SVG and the state and counts PNGs to an optional output directory.

## 2026-12-24: KET-3.6 added

- Added S6 (R8 to R15, D10 to D14) after the Milestone 3 packages: `Circuit` methods and one combined figure. Supersedes D4 and D8 on "functions over methods" and closes `BL-014`.

## 2026-12-24: S6 deviations and close-out of KET-3.0

- The decision record is `DEC-012` (not `DEC-011`, which is the draw/circuit import direction).
- `plot_state` rotates x labels from 3 qubits up, because 3-bit labels overlapped; `tests/conftest.py` closes figures after each test.
- `examples/ghz.py` and `examples/hadamard.py` also write a combined `plot(explain=True)` figure from a different starting state each (`|101>`; `(|000> + i|111>)/√2`). Every example writes to `out/` (ignored by git), and `bell.py` no longer takes an output path.
- `plot_run` layout (overlap, shared colourbar, tall explanation panels) is checked by rendering only; tests find panels by title.
- Follow-ups: `BL-007` to `BL-011` and `BL-013` stay open; `BL-014` is closed by `DEC-012`. The root `bell.svg` committed earlier is a stray generated file and can be removed.
- All steps S1 to S6 are done; Milestone 3 acceptance holds (Bell circuit as text and SVG, explained, plotted from `examples/bell.py`, operators agree with the simulator).

## 2026-12-24: plot layout rework (spec D15)

- `plot_counts` now shows every basis state (zero when unobserved) and basis labels are kets; empty counts or keys of unequal length raise `ValueError`.
- `plot_run` and `Circuit.plot` take `layout="horizontal"` (default) or `"vertical"`; the vertical layout joins input and output on one probability axis. `draw.layout` is imported as `circuit_layout` in `plot.py` because the new parameter shadows the name.
- The explanation width now allows for the shared colourbar, which otherwise clipped wide matrices.
- With `explain=True` a wide text block widens the figure, so the top panels spread out; only checked by rendering.
