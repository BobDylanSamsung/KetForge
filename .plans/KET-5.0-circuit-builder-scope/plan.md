# KET-5.0 plan

Requirements and decisions are in `spec.md`. Each step is one Milestone 5 work package (S1 = KET-5.1 … S7 = KET-5.7). Tests are the first phase of every step: write them, get them agreed, then implement. Each step stops for review.

S1 starts only after KET-4.0 is closed.

## Supporting docs

These scope Milestone 5 and come before S1.

- [x] `docs/dev/ROADMAP.md`: new Milestone 5 with KET-5.1 to KET-5.7; Algorithms, Performance and Finance become 6, 7 and 8.
- [x] `docs/dev/DECISIONS.md`: `DEC-016`, condensing spec D1 to D11.
- [x] `docs/dev/BACKLOG.md`: `BL-011` and the native-swap part of `BL-004` removed (now in this milestone); `BL-009` narrowed to Python; milestone numbers in `BL-006` and `BL-018`; new `BL-021` to `BL-023`.
- [x] Milestone references in `.plans/KET-1.1-named-gates/spec.md` and `.plans/KET-1.2-controls/spec.md`.

## Steps

- [x] S1: Swap is one operation (KET-5.1). Satisfies R17, and R9 for swap.
  - **Core:**
    - New `operation.rs`: `Operation` and `SwapOperation`, exported from `lib.rs`.
    - `circuit.rs`: `ops: Vec<Operation>`; `swap`, `add_gate`, `run_on` and `run_steps_from` use it.
    - `state_vector.rs`: one-pass swap kernel.
  - **Bindings:** `to_operation` in `crates/ketforge-py/src/lib.rs` matches the enum.
    - `Operation.targets: list[int]` replaces `target`; `__repr__` prints `targets=[…]`.
    - Swap has `name="swap"`, no params or controls, and a 4x4 `matrix`.
    - `swap` keeps its `qubit_index` checks. Update `_ketforge.pyi`.
  - **Python:** `draw.py` shows `×` on both wires in one column; `plot.py` draws the crosses; `explain.py` handles swap in `operator`, `factored_form`, `_call` and `_description`.
  - **Tests:**
    - `crates/ketforge-core/tests/operations.rs`: replace `swap_is_recorded_as_three_cnots`; adapt the caller-order test to the enum.
    - `tests/test_draw.py`: the four-qubit diagram has one swap column.
    - `tests/test_operations.py`: `_rebuild` and the `repr` test use `targets`.
    - `tests/test_explain.py`: swap's factored form; its operator maps the state before to the state after on non-adjacent qubits.
    - `tests/test_plot.py`: a cross on each swapped wire, with no gate box.
    - `tests/test_swap.py`: the Qiskit comparison starts from a different angle on each qubit; with H on every qubit, no swap changed the state.
    - Behaviour tests in `crates/ketforge-core/tests/swap.rs` pass unchanged.
  - **Docs:** `docs/usage.md` (gate table, `Operation` fields, swap wording); `docs/ARCHITECTURE.md` §4.1 (types table, kernel paragraph); `BL-015` wording, since the enum now exists.
  - **Done when:** `just check` and `just examples` pass, and the examples leave the committed figures unchanged.

- [x] S2: Core read-outs and portable maths (KET-5.2). Satisfies the core part of R7, R9, R13 and R16.
  - **Changes:** `StateVector::bloch_vector`; `Operation::amplitude_flows`; `libm` in `gate.rs` (`phase_unchecked`, `pauli_rotation`).
  - **Tests:**
    - Bloch vectors for `|0⟩`, `|+⟩`, `|+i⟩` (y sign) and one qubit of a Bell pair (zero length); an out-of-range qubit is rejected.
    - Flows summed by `to` equal the next state, for a controlled gate and for swap.
    - H on `|−⟩` gives two flows that cancel.
    - Amplitude flows reject a state above `MAX_STEP_QUBITS` or of the wrong size.
  - **Gotcha:** use `libm` in `gate.rs` only. The tests' own `sin_cos` stays, as an independent check at `1e-12`.
  - **Done when:** `just check` passes and `cargo tree -p ketforge-core` shows no WebAssembly, PyO3 or UI crates.

- [x] S3: WebAssembly bindings and web toolchain (KET-5.3). Satisfies R11 and R16.
  - **Changes:**
    - `crates/ketforge-wasm`, with the API in the spec.
    - `rust-toolchain.toml`: the `wasm32-unknown-unknown` target.
    - `web/` scaffold: Vite, React, TypeScript, Biome, Vitest.
    - `.gitignore`: `web/src/wasm/`, `web/dist/`, `web/node_modules/`.
  - **`justfile`:** `web-setup`, `web-build` (the one documented build command), `web-dev`, and `web` (all web checks, added to `check`).
  - **CI:** one new `web` job that builds and tests. The existing Python jobs stay free of Node.
  - **Tests (Vitest on the real module):** amplitudes, Bloch vectors and flows arrive in the documented layout for the requested step; a core error arrives as a JavaScript error with its message; an unknown gate, a missing angle and a step past the end are rejected.
  - **Docs:** short `crates/ketforge-wasm/README.md` and `web/README.md`; `CONTRIBUTING.md` setup, commands and layout; `docs/ARCHITECTURE.md` §1 diagram and layer table, plus a new §4 subsection.
  - **Gotchas:** the `wasm-bindgen` CLI and crate versions must match exactly. Node.js must be installed first.
  - **Done when:** `just web-build` produces `web/dist` and `just check` passes.

- [ ] S4: Circuit model, formatting and Python parity (KET-5.4). Satisfies R5, R12 and R13, and the logic of R3, R4 and R14.
  - **Changes:** `web/src/model/`, `sim/simulate.ts`, `format/` and `examples.ts`. No UI yet.
  - **Formatting check:** a Python script writes `web/fixtures/format.json` from `_format.py` and `explain.factored_form`. Vitest compares the port with it, and pytest fails if the file is out of date.
  - **Parity check:** a Node script exports each example's generated Python, amplitudes and counts. `web/parity/test_parity.py` runs that Python and requires amplitudes within `1e-12` and identical counts. It sits outside `tests/`, so plain `pytest` needs no Node.
  - **Tests:** one per reducer rule:
    - Moving a target onto one of its controls swaps their roles.
    - Removing a qubit removes the gates that use it.
    - The 48-gate and 5-qubit limits hold.
    - Undo and redo restore the circuit, and an angle drag is one undo entry.
    - The core never rejects a circuit reached by random edits.
  - **Gotcha:** the core reports `phase(π/2)` and `phase(π/4)` as S and T, while the page keeps the P the user placed. Leave these two out of the factored-form fixtures.
  - **CI:** add Python 3.14 to the `web` job for the parity check.
  - **Done when:** `just web` passes, including parity for all six examples.

- [ ] S5: Circuit editor (KET-5.5). Satisfies R1 to R5 and R14.
  - **Changes:** Playwright, added here because there is no page to test earlier; palette, SVG circuit, gate inspector and toolbar; pointer drag, click-to-place and keyboard control.
  - **Tests (Playwright):** build a Bell circuit by dragging, and again with the keyboard alone; move a gate; drag one off the circuit to delete it.
  - **Done when:** `just web` passes and the user has tried the editor in `just web-dev`.

- [ ] S6: State evolution (KET-5.6). Satisfies R6 to R8.
  - **Changes:** a pure `evolutionLayout(simulation)`, a Canvas renderer aligned with the circuit columns, ribbons, tooltip, step slider and playback, with reduced-motion support.
  - **Tests:** discs share x positions with their gates; ribbon width and phase come from amplitude flows; stepping stops at both ends; editing stops playback.
  - **Done when:** `just web` passes and cancellation is visible in the Interference example.

- [ ] S7: Step panels, sampling and acceptance (KET-5.7). Satisfies R9, R10, R12 and R13, and the milestone acceptance.
  - **Changes:** probabilities and amplitudes table, ket and operator text, Bloch vectors, counts, and Python code with a copy button.
  - **Tests (Playwright):** from an empty page, build Bell, step through it and match the amplitudes to values from `circuit.run_steps()`; the copied text equals the generated Python.
  - **Performance:** measure an angle drag at 5 qubits and 48 gates, from input event to painted frame. Record the result and the machine in `log.md`. It is not a CI gate, because shared runners are too noisy.
  - **Docs:** a short README mention with a screenshot, a "Circuit builder" section in `docs/usage.md`, final `docs/ARCHITECTURE.md` wording, and Milestone 5 marked done in `docs/dev/ROADMAP.md`.
  - **Done when:** `just check` and CI pass, the drag is under 50 ms or the miss has been reported to the user, and follow-ups are in the backlog.

Order: S1 to S7 in sequence. S1 can ship on its own.

## Verification of the milestone

1. `just check` runs the Rust, Python and web checks, including parity.
2. `just web-build`, serve `web/dist` with any static host, and confirm in the browser's network panel that only its own static files are requested.
3. Build Bell by hand, copy the Python, run it with `uv run python`, and compare the counts with the page.
