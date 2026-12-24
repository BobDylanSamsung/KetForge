# KET-3.0 plan

Requirements and decisions are in `spec.md`. Each step is one Milestone 3 work package (S1 = KET-3.1 … S6 = KET-3.6). Tests are the first phase of every step: write them with compiling stubs, show them failing, get them reviewed, then implement. Do not edit tests to make them pass.

## Supporting docs

These scope Milestone 3 and are committed with this plan before S1.

- [x] `docs/ARCHITECTURE.md`:
  - §2 diagram: presentation node, `operations` and `statevectors` added.
  - §3 table: Python owns presentation.
  - §4.3: `Gate` gains `kind: GateKind`.
  - New §4.10 "Visualisation and explanation".
  - §4.9 repo tree, §5 step-states flow, §7 deferred `BL-007` and `BL-008`.
- [x] `docs/IMPLEMENTATION_PLAN.md` (spec D7):
  - §2 roadmap: new row 3 Visualisation; old rows 3 to 6 become 4 to 7; "Milestones 4–6 are directional" becomes 5–7.
  - New §6 Milestone 3: KET-3.1 to KET-3.5, each with scope, R# and acceptance.
    - Dependencies: KET-1.3 (merged); 3.1 → 3.2 → 3.4; 3.1 → 3.3; 3.5 independent; Milestone 2 is sequence only.
    - Milestone acceptance: a Bell circuit drawn as text and SVG, explained step by step and plotted, with R5 passing.
  - Old §6 becomes §7 Milestone 4 First release (KET-4.1), with a tutorial-notebook bullet; later sections are renumbered.
  - §5 Milestone 2: `sample(circuit, shots, seed=None)` becomes `circuit.sample(shots, seed=None)` (`DEC-006`). Superseded on rebase by KET-2.2’s `StateVector.sample` text.
  - Renumber milestone refs in closed specs (`git grep -n "Milestone [4-6]" .plans`): `.plans/KET-1.1-named-gates/spec.md` 4 → 5, `.plans/KET-1.2-controls/spec.md` 5 → 6.
- [x] `docs/DECISIONS.md`: append `DEC-010`, condensing spec D1 to D8.
- [x] `docs/BACKLOG.md`: new "After Milestone 3" group with BL-007 to BL-012 from the spec non-goals, each with a trigger (`BL-012` later removed, spec D9).
- [x] `docs/LAYERS.md` Layer 3: replace "Later: analysis helpers, plotting…" with the three modules and the presentation-maths rule.
- Done when `just check` passes and `git grep -n "DEC-010\|BL-0\(0[7-9]\|1[01]\)\|Milestone [3-7]"` shows consistent IDs.

### Rework after Milestone 2 (2026-12-23)

The scoping commit predates KET-2.1 and KET-2.2. Rebasing renumbered its IDs (visualisation decisions `DEC-008` → `DEC-010`, backlog `BL-006`–`BL-011` → `BL-007`–`BL-012`, because KET-2.1/2.2 took `DEC-008`, `DEC-009` and `BL-006`). The rework below aligns the design with `run`/`StateVector`/`sample` (spec D8, D9).

- [x] `docs/ARCHITECTURE.md`: §2 diagram lists `run_steps`; §4.10 and §5 step-states flow use `circuit.run_steps(*, initial_state=None) -> list[StateVector]` instead of `statevectors()`; §4.10 dependencies mention `plot_counts`.
- [x] `docs/DECISIONS.md` `DEC-010`: D5 names `run_steps` and cites `DEC-008` D4/D7 instead of `DEC-006`; add D7 for spec D9 (initial state and `plot_counts` in scope).
- [x] `docs/IMPLEMENTATION_PLAN.md` §6: KET-3.3 scope says `circuit.run_steps()`; KET-3.5 scope adds `plot_counts`; drop "Milestone 2 precedes this milestone by sequence only".
- [x] `docs/BACKLOG.md`: delete `BL-012` (spec D9); `BL-011` steps through `run_steps()`.
- [x] `docs/LAYERS.md` Layer 3: `plot` lists `plot_counts`.
- Done when `git grep -n "statevectors\|BL-012\|circuit.sample" docs .plans/KET-3.0-visualisation-scope` returns only historical mentions (spec D8 and this section).

## Steps

- [x] S1: Circuit introspection: gate kinds and read-only operations (KET-3.1). Satisfies R1.
  - **Tests:**
    - `crates/ketforge-core/tests/gates.rs`: `named_constructors_report_their_kind`, `gate_new_reports_a_named_kind_only_when_the_matrix_matches_one`, `gates_with_equal_matrices_are_equal_whatever_their_kind`, `gates_with_different_matrices_are_not_equal`, `gates_are_approximately_equal_within_the_input_tolerance`.
    - `crates/ketforge-core/tests/operations.rs`: target and controls keep caller order (`ccx(2, 0, 1)`); `swap` is three `X` operations with targets 1, 0, 1.
    - `tests/test_operations.py`: operations rebuild the same circuit (a circuit using every gate, controls and a custom matrix); `Operation` is read-only; `n_qubits`.
  - **Core:**
    - `gate.rs`: `Gate { matrix, kind }` with `kind() -> &GateKind`, `matrix()`, `approx_eq`; `GateKind` re-exported from `lib.rs`.
    - `matrix.rs`: `UnitaryMatrix<N>` is `Copy` and has `approx_eq`.
    - `GateOperation::{gate, target, controls}` and `Circuit::operations()`.
  - **Bindings:** frozen `Operation` pyclass (`name`, `params`, `target`, `controls`, `matrix`); `kind_name` maps kinds to `Circuit` method names; `Circuit.n_qubits` and `Circuit.operations`. `_ketforge.pyi` and `ketforge.Operation` updated.
  - **Deviations:** see `log.md` (stored kind beside matrix, exact `==` with explicit `approx_eq`, named-kind recognition).
  - **Done when:** `just check` passes.

- [x] S2: Text circuit diagram (KET-3.2). Satisfies R2, R7 (angles).
  - **Tests (first):** `tests/test_draw.py` (new), calling `str(circuit)`, expected strings written literally:
    - `test_draw_bell`: `Circuit(2).h(0).cx(0, 1)`. Basic wires, control and `⊕`.
    - `test_draw_control_crosses_middle_wire`: `Circuit(3).x(0, controls=[2])`; the wire for qubit 1 shows `┼`. Catches missing vertical connectors.
    - `test_draw_pads_columns_to_widest_label`: `Circuit(2).rx(0, pi/2).h(1)`; `Rx(π/2)` and `H` in separate columns, wires aligned. Catches width bugs.
    - `test_draw_custom_gate_gets_a_numbered_label_and_legend`, `test_draw_distinct_custom_gates_get_distinct_labels`, `test_draw_repeated_custom_gate_reuses_its_label_within_tolerance` (a 1e-10 perturbation shares `U1`; catches exact comparison).
    - `test_draw_three_qubit_circuit_with_controls_above_and_below` and `test_draw_four_qubit_circuit_records_swap_as_three_cnots`: larger literal diagrams (crossings, controls on both sides, SWAP as three CNOTs).
    - `tests/test_format.py`: `test_format_complex` (moved from S3, with `-i` and `-1/√2` cases for the sign branches) and `test_matrix_text_is_one_line_row_major`.
    - `test_format_angle`: parametrised `pi/2 → "π/2"`, `-pi/4 → "-π/4"`, `pi → "π"`, `1.0 → "1"` (rounded). One case per branch.
  - **Python:**
    - `python/ketforge/_format.py` (new, shared with S3): `format_angle(theta, decimals=3) -> str` recognises multiples of π/12 within `1e-9`; `format_complex(value, decimals=3)` and `matrix_text(matrix, decimals=3)` (one line, row-major: `[[1, 0], [0, -i]]`) are pulled forward from S3 for the legend.
    - `python/ketforge/draw.py` (new):
      - `@dataclass(frozen=True) class Cell: kind: Literal["wire", "control", "target", "cross"]; label: str | None`.
      - `layout(circuit) -> Layout`, where `Layout(columns: list[list[Cell]], legend)` holds one column per operation with cells indexed by qubit, and `legend` pairs each custom label with its matrix. `target` labels: `H X Y Z S T`, `P(θ)`, `Rx(θ)` …, `U1`, `U2` … for custom gates (matrices equal within `1e-8` share a label) with a legend below the diagram, and `⊕` for `x` with controls. `cross` marks wires strictly between the outermost qubits of the operation.
      - `render(circuit) -> str`: rows `q0`, a connector row, `q1`, … (2n−1 lines); each column is padded to its widest label.
    - No `__init__.py` export: `ketforge.draw` stays a module (spec D4).
  - **Subclass:** `#[pyclass(subclass)]` on the native `Circuit`. `python/ketforge/circuit.py` defines `class Circuit(_ketforge.Circuit)` with `__str__` returning `draw.render(self)`, and a docstring saying why it exists. `__init__.py` exports it. In `_ketforge.pyi`, `Circuit` methods return `Self` so chained calls keep the subclass type. `__repr__` is untouched.
  - **Docs:** README "Visualising circuits" section with Bell output; `examples/bell.py` prints the circuit.
  - **Gotchas:** qubit 0 is the top wire (`ARCHITECTURE.md` §4.10). Use `circuit.operations` only; `op.matrix` is read only for custom gates (labels and legend).
  - **Done when:** `just check` passes and `uv run python examples/bell.py` shows the diagram.

- [x] S3: Step states and mathematical explanation (KET-3.3). Satisfies R3, R4, R5, R7.
  - **Tests (first):**
    - `crates/ketforge-core/tests/steps.rs` (new):
      - `run_steps_trace_the_bell_circuit`: `h(0).cx(0, 1)` gives three states `|00⟩`, `(|00⟩+|01⟩)/√2`, `(|00⟩+|11⟩)/√2`. Catches off-by-one and cloning before vs after the gate.
      - `run_steps_from_starts_at_the_given_state`: `x(0)` from `|01⟩` gives `[|01⟩, |00⟩]`. Catches ignoring the initial state.
      - `run_steps_enforce_max_step_qubits`: rstest over `run_steps()`, 12 → `Ok`, 13 → `Err(TooManyQubits { requested: 13, max: 12 })`.
      - `run_steps_from_rejects_a_state_of_the_wrong_size`: 2-qubit circuit, 1-qubit state → `StateSizeMismatch { expected: 2, actual: 1 }`.
    - `tests/test_explain.py` (new):
      - `test_run_steps_returns_one_state_vector_per_step`: `Circuit(1).h(0)` gives two `StateVector`s, the last equal to `run().amplitudes()`; the 13-qubit `ValueError` names 12. (Bindings: conversion and error mapping only.)
      - `test_run_steps_starts_at_initial_state`: with `initial_state=[0, 1]`, the first step's amplitudes equal `[0, 1]`. Catches the shared initial-state helper not being wired in; its validation is already covered by `tests/test_run.py`.
      - `test_operator_maps_each_step_state_to_next`: R5 over the KET-1.3 random circuits.
      - `test_factored_form`: parametrised `h(0)` on 3 qubits → `I ⊗ I ⊗ H`; `cx(0, 1)` on 2 → `I ⊗ |0⟩⟨0| + X ⊗ |1⟩⟨1|`; `ccx(0, 1, 2)` on 3 → `I ⊗ I ⊗ I − I ⊗ |1⟩⟨1| ⊗ |1⟩⟨1| + X ⊗ |1⟩⟨1| ⊗ |1⟩⟨1|`. One case per branch (uncontrolled, one control, several controls).
      - `test_format_ket_is_little_endian`: `Circuit(2).x(0)` → `|01⟩`.
      - `test_dense_operator_shown_up_to_max_operator_qubits`: parametrised 4 qubits (dense matrix present) and 5 (only the factored form).
      - `test_explanation_renders_latex`: `_repr_latex_()` wraps in `$$` and contains `\otimes` and `\begin{pmatrix}`.
  - **Core:**
    - `limits.rs`: `pub const MAX_STEP_QUBITS: usize = 12;` exported from `lib.rs`.
    - `circuit.rs`, mirroring `run`/`run_on`:
      - `pub fn run_steps(&self) -> Result<Vec<StateVector>, Error>`: checks `n_qubits <= MAX_STEP_QUBITS` (reusing `Error::TooManyQubits`) before allocating `StateVector::zero`, then delegates to `run_steps_from`.
      - `pub fn run_steps_from(&self, initial: &StateVector) -> Result<Vec<StateVector>, Error>`: same limit check, then the `StateSizeMismatch` check from `run_on`, then clones `initial` and pushes a clone after each `apply_unchecked`.
  - **Bindings:**
    - Extract `run`'s `initial_state` match into `fn initial_state(value: &Bound<'_, PyAny>) -> PyResult<ketforge_core::StateVector>` (an existing `StateVector` is cloned, anything else goes through `extract_state`).
    - `#[pyo3(signature = (*, initial_state = None))] fn run_steps(&self, py, initial_state) -> PyResult<Vec<StateVector>>` beside `run`: `None` → `circuit.run_steps()`, otherwise `run_steps_from(&initial_state(value)?)`, inside `py.detach`; wrap each core state in the `StateVector` pyclass.
  - **Python:**
    - `_format.py` adds `format_ket(state, decimals)` (non-zero terms, qubit 0 rightmost) and `matrix_latex` (`format_complex` and `matrix_text` arrive in S2).
    - `python/ketforge/explain.py` (new):
      - `MAX_OPERATOR_QUBITS = 4`.
      - `operator(operation, n_qubits) -> ndarray`, built with `np.kron` over factors from qubit n−1 down to 0. With controls it is `I − P + P_G`, where `P` puts `|1⟩⟨1|` on the controls.
      - `factored_form(operation, n_qubits, latex=False) -> str`.
      - `@dataclass(frozen=True) class Step: operation, before, after`.
      - `class Explanation`: `steps`, `__str__`, `latex()`, `_repr_latex_`.
      - `explain(circuit, *, initial_state=None, decimals=3) -> Explanation`; passes `initial_state` to `run_steps`.
    - `_ketforge.pyi`: `def run_steps(self, *, initial_state: StateVector | npt.ArrayLike | None = None) -> list[StateVector]: ...`. `__init__.py` exports `explain`.
  - **Docs:** README explanation example (Bell walkthrough); `docs/LAYERS.md` communication section gains the step-states flow.
  - **Gotchas:**
    - Single-control form is the textbook two-term sum; several controls use the three-term form. Both must satisfy R5.
    - The dense operator is built only for n ≤ 4; the R5 test uses random circuits of 1 to 4 qubits.
  - **Done when:** `just check` passes.

- [x] S4: Circuit figure with matplotlib (KET-3.4). Satisfies R2a.
  - **Tests (first):** `tests/test_plot.py` (new; Agg backend set in `tests/conftest.py` or at module top):
    - `test_plot_circuit_matches_layout`: for `h(0).cx(0, 1).rx(1, pi/2)`, the axes' text labels, in column order, equal the `layout` target labels, and there is one horizontal line per qubit.
    - `test_plot_circuit_saves_svg`: `savefig(tmp_path / "c.svg")` writes a file containing `<svg`.
    - `test_plot_without_matplotlib_names_extra`: with `sys.modules["matplotlib"] = None` and `ketforge.plot` removed from `sys.modules`, importing raises an `ImportError` matching `ketforge\[plot\]`.
  - **Python:**
    - `python/ketforge/plot.py` (new): lazy matplotlib import that re-raises `ImportError("… pip install 'ketforge[plot]'")`. `plot_circuit(circuit, ax=None) -> Axes` draws wires, boxes with labels, control dots and connectors from `draw.layout`.
    - `pyproject.toml`: `[project.optional-dependencies] plot = ["matplotlib>=3.8"]`; add `matplotlib` to the dev group.
    - `ketforge/__init__.py` must not import `plot`.
  - **Docs:** README install line for the extra and a `savefig` snippet.
  - **Gotchas:** run `uv sync` after editing `pyproject.toml`. matplotlib ships type hints, so mypy strict should not need ignores.
  - **Done when:** `just check` passes.

- [x] S5: State and counts plots and Milestone 3 example (KET-3.5). Satisfies R6, R6a and the Milestone 3 acceptance.
  - **Tests (first):** in `tests/test_plot.py`:
    - `test_plot_state_bar_heights_are_probabilities`: `Circuit(2).h(0).ry(1, 1.0)`; heights equal `|a|²`.
    - `test_plot_state_colours_bars_by_phase`: `Circuit(1).h(0).s(0)`; bar 1's colour equals `cmap(0.25)` and differs from bar 0's.
    - `test_plot_state_labels_are_little_endian`: 2-qubit tick labels `["00", "01", "10", "11"]`, where `"01"` is qubit 0 set.
    - `test_plot_counts_sorts_keys_and_uses_counts_as_heights`: `{"11": 3, "00": 5}` gives labels `["00", "11"]` and heights `[5, 3]`. Catches dict-order plotting.
  - **Python:** `plot.py` adds:
    - `plot_state(state: StateVector | npt.ArrayLike, ax=None) -> Axes`: `np.asarray(state, dtype=complex128)` (uses `StateVector.__array__`), cyclic colormap `twilight`, phase in `[0, 2π)` normalised to `[0, 1)`, a colorbar labelled "phase". Qubit count is `log2(len)`.
    - `plot_counts(counts: Mapping[str, int], ax=None) -> Axes`: bars in `sorted(counts)` order. Keys are already zero-padded binary, so string order is index order.
  - **Example:** `examples/bell.py` (no separate `visualise_bell.py`, see `log.md`) prints the diagram and explanation, then saves `plot_circuit` as SVG and `plot_state` and `plot_counts` as PNG to `out/`.
  - **Docs:**
    - README links to the example.
    - `docs/LAYERS.md`: the current-support line includes visualisation.
    - Close-out: move any remaining follow-ups to `docs/BACKLOG.md`.
  - **Done when:** `just check` passes and `uv run python examples/bell.py` produces the figures in `out/`.

- [x] S6: Circuit methods and master plot (KET-3.6). Satisfies R8 to R15. Tests first; phase A (methods), then phase B (master plot).
  - **Tests (first):**
    - New `tests/test_circuit_methods.py`, with compiling stubs:
      - `test_explain_method_passes_initial_state`: `Circuit(2).h(0).cx(0, 1).explain(initial_state=[0, 1, 0, 0])`, first step `before` is `|01⟩`. Catches dropped `initial_state` (R8).
      - `test_plot_circuit_method_draws_the_circuit`: `Circuit(1).h(0).plot_circuit()` labels `["H"]` (R9).
      - `test_plot_state_method_plots_the_output_state`: from `initial_state=[0, 1, 0, 0]`, bar heights equal `|run(...).amplitudes|²`. Catches plotting the input or ignoring it (R10).
      - `test_plot_sample_method_is_seeded`: same seed gives equal heights; heights sum to `shots`. Catches an unwired seed (R11).
      - `test_import_and_explain_do_not_load_matplotlib`: subprocess `python -I -c` imports `ketforge`, calls `Circuit(1).h(0).explain()`, asserts `"matplotlib" not in sys.modules` (the in-process suite loads matplotlib via `conftest.py`) (R15).
      - `test_plot_methods_without_matplotlib_name_the_extra`: with `sys.modules["matplotlib"]` blocked, `Circuit(1).plot_circuit()` raises `ImportError` matching `ketforge\[plot\]` (R15).
      - `test_circuit_plot_method_matches_plot_run`: `circuit.plot(shots=100, seed=1)` returns a `Figure` with the same panel titles as `plot_run` (wiring, R12).
    - `tests/test_plot.py`:
      - `test_plot_run_shows_circuit_and_output_by_default`: titles contain `output`, not `input` or `counts`; no explanation text (R12).
      - `test_plot_run_adds_an_input_panel_for_an_initial_state`: titles contain `input`; input heights equal `|initial|²`, output heights equal the final probabilities. Catches swapped panels or a reused zero state (R12).
      - `test_plot_run_adds_a_counts_panel_for_shots`: titles contain `counts` (R12).
      - `test_plot_run_explanation_panel_is_the_explain_text`: with `explain=True` and an `initial_state`, a figure text equals `str(explain(circuit, initial_state=…))`. Catches truncation or a missing initial state (R13).
      - `test_plot_run_rejects_seed_without_shots`: `ValueError` (R14).
  - **Python:**
    - `python/ketforge/circuit.py`: methods `explain`, `plot_circuit`, `plot_state`, `plot_sample`, `plot`, delegating to `ketforge.explain.explain` (imported under an alias; the method has the same name) and a lazy `ketforge.plot`. `Axes` and `Figure` are imported under `TYPE_CHECKING`.
    - `python/ketforge/plot.py`: extract private `_draw_state(ax, state, colorbar)` from `plot_state` (behaviour unchanged, existing tests must pass); add `plot_run(circuit, *, initial_state=None, shots=None, seed=None, explain=False) -> Figure`.
  - **Docs and decisions:**
    - `docs/DECISIONS.md`: `DEC-012` condensing D10 to D14 (`DEC-011` is taken); notes it supersedes `DEC-010` D4/D8 on functions versus methods.
    - `docs/BACKLOG.md`: delete `BL-014`.
    - `docs/ARCHITECTURE.md` §4.10 and `docs/LAYERS.md`: presentation methods on the Python `Circuit`; `plot_run`.
    - `docs/IMPLEMENTATION_PLAN.md` §6: add the KET-3.6 row after KET-3.5 and extend the order note.
    - `README.md`: show the five methods and the master figure; switch existing snippets to the methods and note that the module functions remain.
    - `examples/bell.py`: also write `bell_run.png` from `circuit.plot(shots=1000, seed=7, explain=True)` (still one example file).
  - **Gotchas:** inside `Circuit` the method `explain` and the function share a name, so alias the import. `plot_state` keeps exactly one colourbar per standalone call; `plot_run` passes `colorbar=False` and adds one shared bar. Check layout by rendering a default Bell figure, one with `initial_state=[0, 1, 0, 0]` + `shots` + `explain=True`, and a 4-qubit circuit with `explain=True`.
  - **Done when:** `just check` passes, the rendered figures look right, and `uv run python examples/bell.py <dir>` writes `bell_circuit.svg`, `bell_state.png`, `bell_counts.png` and `bell_run.png`.

### Rework after S6: plot layout (2026-12-24)

Satisfies R6, R6a, R12, R16 (spec D15). Tests first.

- **Tests:**
  - `tests/test_plot.py`:
    - `test_plot_state_labels_are_little_endian` and the counts tests expect kets (`|01⟩`); `test_plot_counts_shows_every_basis_state_in_order` (zero counts for unobserved states) and `test_plot_counts_rejects_keys_of_unequal_length` replace the sorted-keys test.
    - `test_plot_run_horizontal_puts_the_circuit_between_input_and_output`: panel `x0` order input < circuit < output, and the input's y tick labels are kets. Catches a stacked or swapped layout (R12).
    - `test_plot_run_vertical_stacks_and_joins_the_state_panels`: circuit above input and output, input left of output, y axes shared, the output has no y label and no tick labels. Catches the repeated axis (R12).
    - `test_plot_run_rejects_an_unknown_layout`: `ValueError` (R16).
    - Existing `plot_run` tests read bar sizes through a helper that handles both orientations.
  - `tests/test_circuit_methods.py`: `test_plot_method_passes_layout`: `Circuit(1).h(0).plot(layout="diagonal")` raises `ValueError`.
- **Python:** `plot._draw_state(ax, state, *, horizontal=False)` (barh, y ticks, inverted axis); `plot_run(..., layout="horizontal")`; `Circuit.plot(..., layout=...)` passes it through; `draw.layout` imported as `circuit_layout` in `plot.py` to free the name.
- **Docs:** README layout paragraph, `DEC-012` D6.
- **Done when:** `just check` passes and the renders (default, vertical, 4 qubits with `explain`) look right.
