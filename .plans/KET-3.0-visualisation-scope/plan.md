# KET-3.0 plan

Requirements and decisions are in `spec.md`. Each step is one Milestone 3 work package (S1 = KET-3.1 … S5 = KET-3.5). Tests are the first phase of every step: write them with compiling stubs, show them failing, get them reviewed, then implement. Do not edit tests to make them pass.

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
  - **Tests (first):**
    - `crates/ketforge-core/tests/gates.rs` (gate kind and equality) and `operations.rs` (new; circuit operations):
      - `gate_kind_identifies_named_and_custom_gates`: rstest, one case per constructor (`hadamard` → `H`, …, `s` → `S`, `phase(0.3)` → `Phase(0.3)`, `rx`/`ry`/`rz` keep θ, `Gate::new(x_matrix)` → `Custom`). Catches a wrong variant or a lost θ.
      - `named_gates_are_not_equal_to_matching_matrices`: `Gate::s() != Gate::phase(FRAC_PI_2).unwrap()` and `Gate::new(x_matrix) != Gate::x()`. Pins the structural equality in spec D1.
      - Existing matrix-value tests in `tests/gates.rs` and `tests/kernel.rs` already cover every `matrix()` arm; they must stay green unchanged except for the equality test below.
      - `operations_keep_target_and_controls_in_caller_order`: `ccx(2, 0, 1)` gives target 1 and controls `[2, 0]`. Catches controls rebuilt from the mask (which would sort them).
      - `swap_is_recorded_as_three_cnots`: `swap(0, 1)` gives three `X` operations with targets 1, 0, 1.
    - `tests/test_operations.py` (new):
      - `test_operations_rebuild_the_same_circuit`: for each random circuit from the KET-1.3 generator, rebuild a new `Circuit` from `operations` (`getattr(c, op.name)(op.target, *op.params, controls=op.controls)`, or `add_gate(op.matrix, …)` when `name == "custom"`) and compare `run().amplitudes()` within `1e-12`. Catches name/parameter drift from the Python API and matrix conversion.
      - `test_operation_is_read_only`: assigning `op.target` raises `AttributeError`.
      - `test_n_qubits_property`: `Circuit(3).n_qubits == 3`.
  - **Core:**
    - `crates/ketforge-core/src/gate.rs`: replace the struct with `#[derive(Debug, Clone, PartialEq)] pub struct Gate(GateKind)` (private field) and `#[derive(Debug, Clone, PartialEq)] pub enum GateKind { H, X, Y, Z, S, T, Phase(f64), Rx(f64), Ry(f64), Rz(f64), Custom(UnitaryMatrix<2>) }`.
      - Constructors keep their signatures: `hadamard()` → `Gate(GateKind::H)`, `s()` → `Gate(GateKind::S)`, `phase(θ)`/`rx(θ)`/… check finiteness and then wrap the variant, `Gate::new(matrix)` → `Gate(GateKind::Custom(UnitaryMatrix::new(matrix)?))`.
      - `pub fn kind(&self) -> &GateKind`.
      - `pub fn matrix(&self) -> UnitaryMatrix<2>`: one `match` arm per kind, built with `UnitaryMatrix::new_unchecked`; the rotation formulas are those already in the `rx`/`ry`/`rz` docs. `Custom(m)` returns `*m`.
      - Remove `new_unchecked`, `phase_unchecked` and `pauli_rotation`.
    - `matrix.rs`: derive `Copy` on `UnitaryMatrix<N>`; the array is `Copy`.
    - `state_vector.rs::apply_masked`: `let m = gate.matrix();` at the top instead of `&gate.matrix`. The loop is unchanged.
    - `gate_operation.rs`: `pub fn gate(&self) -> &Gate`, `pub fn target(&self) -> usize`, `pub fn controls(&self) -> &[usize]`.
    - `circuit.rs`: `pub fn operations(&self) -> &[GateOperation]`.
    - `lib.rs`: `pub use gate::GateKind`.
  - **Bindings** (`crates/ketforge-py/src/lib.rs`):
    - `#[pyclass(frozen, get_all, module = "ketforge._ketforge")] struct Operation { name: &'static str, params: Vec<f64>, target: usize, controls: Vec<usize>, matrix: Py<PyArray2<Complex64>> }`.
    - `fn kind_name(kind: &GateKind) -> (&'static str, Vec<f64>)` maps kinds to Python method names (`"h"` … `"rz"`, `"custom"`).
    - Inside the existing `circuit_methods!` block (`DEC-007` D5): `#[getter] n_qubits` and `#[getter] operations -> Vec<Operation>`. Build the matrix from `gate.matrix().get(row, col)`. Register `Operation` in `#[pymodule]`.
  - **Python:** `_ketforge.pyi` adds `class Operation` (`name: str`, `params: list[float]`, `target: int`, `controls: list[int]`, `matrix: npt.NDArray[np.complex128]`) and `Circuit.n_qubits` / `Circuit.operations` properties. `__init__.py` exports `Operation`.
  - **Docs:** README API list gains `n_qubits` and `operations`.
  - **Gotchas:**
    - Gate equality becomes structural (spec D1). `tests/gates.rs::gate_new_accepts_unitary_matrices` asserts `Gate::new(x_matrix) == Gate::x()`. Its intent is that `Gate::new` stores the matrix unchanged, so in the tests phase change it to `assert_eq!(gate.matrix(), expected.matrix())`.
    - `matrix()` is computed once per operation per run. That costs a few multiplications plus `sin`/`cos`, against a kernel touching 2^n amplitudes; do not cache it.
    - `cx`/`cz`/`cp`/`ccx` are recorded as `x`/`z`/`phase` with controls; the rebuild test relies on that.
    - The rebuild test needs the KET-1.3 random-circuit generator. If importing it from `tests/test_random_circuits.py` is awkward, move the generator to `tests/common.py`. Its dataclass is also called `Operation`; import it under another name (or rename it `RandomOperation`) so it does not shadow the new `ketforge.Operation`.
    - `Gate` has no public `matrix` field today; `state_vector.rs::apply_masked` and `gate.rs::pauli_rotation` read `gate.matrix` directly. Both go away with the field.
    - Partial work for this step (uncommitted, also kept as `git stash` `ket-3.1 S1 WIP`): core getters, a `todo!()` `Gate::kind`, `tests/introspection.rs`, `tests/test_operations.py`. Its Python test still calls `statevector()`; switch to `run().amplitudes()`.
  - **Done when:** `just check` passes.

- [ ] S2: Text circuit diagram (KET-3.2). Satisfies R2, R7 (angles).
  - **Tests (first):** `tests/test_draw.py` (new), expected strings written literally:
    - `test_draw_bell`: `Circuit(2).h(0).cx(0, 1)`. Basic wires, control and `⊕`.
    - `test_draw_control_crosses_middle_wire`: `Circuit(3).x(0, controls=[2])`; the wire for qubit 1 shows `┼`. Catches missing vertical connectors.
    - `test_draw_pads_columns_to_widest_label`: `Circuit(2).rx(0, pi/2).h(1)`; `Rx(π/2)` and `H` in separate columns, wires aligned. Catches width bugs.
    - `test_draw_custom_gate_as_u`.
    - `test_format_angle`: parametrised `pi/2 → "π/2"`, `-pi/4 → "-π/4"`, `pi → "π"`, `1.0 → "1"` (rounded). One case per branch.
  - **Python:**
    - `python/ketforge/_format.py` (new, shared with S3): `format_angle(theta, decimals=3) -> str` recognises multiples of π/12 within `1e-9`.
    - `python/ketforge/draw.py` (new):
      - `@dataclass(frozen=True) class Cell: kind: Literal["wire", "control", "target", "cross"]; label: str | None`.
      - `layout(circuit) -> list[list[Cell]]`: one column per operation, cells indexed by qubit. `target` labels: `H X Y Z S T`, `P(θ)`, `Rx(θ)` …, `U` for custom, and `⊕` for `x` with controls. `cross` marks wires strictly between the outermost qubits of the operation.
      - `draw(circuit) -> str`: rows `q0`, a connector row, `q1`, … (2n−1 lines); each column is padded to its widest label.
    - `__init__.py` exports `draw`.
  - **Docs:** README "Visualising circuits" section with Bell output; `examples/bell.py` prints `draw(circuit)`.
  - **Gotchas:** qubit 0 is the top wire (`ARCHITECTURE.md` §4.10). Use `circuit.operations` only; no matrices are needed.
  - **Done when:** `just check` passes and `uv run python examples/bell.py` shows the diagram.

- [ ] S3: Step states and mathematical explanation (KET-3.3). Satisfies R3, R4, R5, R7.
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
      - `test_format_complex`: parametrised `0`, `-1`, `1j → "i"`, `1/√2 → "1/√2"`, `0.3+0.4j → "0.3+0.4i"`.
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
    - `_format.py` adds `format_complex`, `format_ket(state, decimals)` (non-zero terms, qubit 0 rightmost), `matrix_text` and `matrix_latex`.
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

- [ ] S4: Circuit figure with matplotlib (KET-3.4). Satisfies R2a.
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

- [ ] S5: State and counts plots and Milestone 3 example (KET-3.5). Satisfies R6, R6a and the Milestone 3 acceptance.
  - **Tests (first):** in `tests/test_plot.py`:
    - `test_plot_state_bar_heights_are_probabilities`: `Circuit(2).h(0).ry(1, 1.0)`; heights equal `|a|²`.
    - `test_plot_state_colours_bars_by_phase`: `Circuit(1).h(0).s(0)`; bar 1's colour equals `cmap(0.25)` and differs from bar 0's.
    - `test_plot_state_labels_are_little_endian`: 2-qubit tick labels `["00", "01", "10", "11"]`, where `"01"` is qubit 0 set.
    - `test_plot_counts_sorts_keys_and_uses_counts_as_heights`: `{"11": 3, "00": 5}` gives labels `["00", "11"]` and heights `[5, 3]`. Catches dict-order plotting.
  - **Python:** `plot.py` adds:
    - `plot_state(state: StateVector | npt.ArrayLike, ax=None) -> Axes`: `np.asarray(state, dtype=complex128)` (uses `StateVector.__array__`), cyclic colormap `twilight`, phase in `[0, 2π)` normalised to `[0, 1)`, a colorbar labelled "phase". Qubit count is `log2(len)`.
    - `plot_counts(counts: Mapping[str, int], ax=None) -> Axes`: bars in `sorted(counts)` order. Keys are already zero-padded binary, so string order is index order.
  - **Example:** `examples/visualise_bell.py` prints `draw` and `explain`, then saves `plot_circuit` as SVG, `plot_state(circuit.run())` as PNG and `plot_counts(circuit.run().sample(1000, seed=7))` as PNG to the working directory.
  - **Docs:**
    - README links to the example.
    - `docs/LAYERS.md`: the current-support line includes visualisation.
    - Close-out: move any remaining follow-ups to `docs/BACKLOG.md`.
  - **Done when:** `just check` passes and `uv run python examples/visualise_bell.py` produces all three files.
