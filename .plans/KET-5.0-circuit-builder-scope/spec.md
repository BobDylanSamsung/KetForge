# KET-5.0: Interactive circuit builder

Ticket: `KET-5.0` (local ID). Milestone 5 (Circuit builder). Plan steps S1 to S7 are work packages KET-5.1 to KET-5.7.

## Goal

A light, interactive page where a learner builds a circuit by hand and sees how each gate changes the state. It runs the existing Rust core, with no second simulator. Swap also becomes one recorded operation instead of three CNOTs.

The starting point is a working prototype, the [KetForge circuit builder](https://claude.ai/artifact/L1QJg6stmMC64TWWZ4PSHG) artifact (private to its owner), called "the prototype" below. Its layout, colours and interactions are the visual reference.

## Non-goals

- Custom 2x2 gates (naming them is `BL-013`) and custom initial states.
- Packing gates into shared columns (`BL-010`).
- Mid-circuit measurement (`BL-015`) and noise (`BL-016`).
- Accounts, saved circuits, sharing links, or importing Python code.
- A notebook widget (`BL-023`).
- A server for circuits too large for the browser (`BL-019`).
- Publishing the page to a public host (`BL-021`).
- Controls on swap (`BL-022`).

## Requirements

R1 to R14 and R16 are as requested; R15 was never used. R17 records the separate request for a dedicated swap.

**Build a circuit**

- R1: A user shall be able to place, move and delete gates on qubit wires by dragging, and by clicking or keyboard alone.
- R2: The palette shall offer H, X, Y, Z, S, T, P, Rx, Ry, Rz, CX, swap and a control that can be added to any single-qubit gate.
- R3: When a gate is selected, the user shall be able to change its target, controls and angle. Angles are shown as π-fractions, following `format_angle`.
- R4: The user shall be able to change the qubit count, undo, redo, clear, and load examples (at least Bell, GHZ, Grover and QAOA Max-Cut).
- R5: The page shall not allow an operation the core would reject, such as a control on its own target.

**See the state evolve**

- R6: Below the circuit, aligned with its gates, the page shall show every basis state's amplitude and phase before the first gate and after each one.
- R7: Between steps, the page shall show how each amplitude contributes to the next state, so that splitting and cancellation are visible.
- R8: The user shall be able to step forward and back, jump to any step, and play the evolution.
- R9: For the selected step, the page shall show probabilities, amplitudes, the state in ket notation, the operator in factored form (as in `explain`), and a Bloch vector for each qubit.
- R10: When a gate or angle changes, every view shall update together, while the user is still dragging the angle. Target: under 50 ms at the size limit in R14 (not yet measured).

**Connect it to KetForge**

- R11: All gate application, step states and sampling shall come from `ketforge-core`, compiled to WebAssembly. The page shall need no server and no Python install.
- R12: The page shall show Python code that rebuilds the circuit, and let the user copy it.
- R13: The user shall be able to sample the final state with a chosen number of shots and a seed. The same circuit, shots and seed shall give the same counts as Python.

**Limits and quality**

- R14: The first version shall support up to 5 qubits and 48 gates, as in the prototype. The core allows 12 qubits for step states, but 32 rows is about the most that stays readable.
- R16: `ketforge-core` shall stay free of WebAssembly, PyO3 and UI dependencies.

**Swap**

- R17: `circuit.swap(a, b)` shall be recorded, drawn and explained as one operation.

### Clarifications

- R2: CX is stored as X with one control. Controls apply to single-qubit gates only.
- R3: like `format_angle`, multiples of π/12 are shown as fractions and anything else as rounded radians. The prototype shows `0.195π` instead.
- R9: swap's factored form is `|0⟩⟨0|⊗|0⟩⟨0| + |1⟩⟨1|⊗|1⟩⟨1| + |0⟩⟨1|⊗|1⟩⟨0| + |1⟩⟨0|⊗|0⟩⟨1|`, with `I` on the other qubits.
- R11: "no server" means no backend. Browsers do not load WebAssembly modules from `file://`, so the built files still need a static host or the local preview command.
- R13: seeds are whole numbers from 0 to 2^53 − 1 (JavaScript's exact integer range), and shots are 1 to 100,000.

## Acceptance

- A user can build a Bell circuit from an empty page, step through it, and see the amplitudes match `circuit.run_steps()`.
- For every built-in example, running the copied Python gives the same final state within `1e-12` and identical seeded counts.
- The site builds to static files with one documented command, and CI runs that build and the checks above.

## Decisions

- D1: Chose a new binding crate, `crates/ketforge-wasm`, beside `ketforge-py`. It converts types only, like the Python bindings, and uses the same ChaCha8 seeding.
- D2: Chose React, TypeScript and Vite for the front end.
- D3: Chose to compute the single-qubit states behind the Bloch vectors in the core.
- D4: The browser interface is a new layer above the core, so `ARCHITECTURE.md` changes. It describes only what exists (`DEC-013` D3), so each step updates it as code lands.
- D5: Chose `enum Operation { Gate(GateOperation), Swap(SwapOperation) }` in the core over tagging three CNOTs or adding general two-qubit matrices (`BL-004`), because it is the smallest change that gives one column and one step. Python's `Operation.target` becomes `Operation.targets`. This is a breaking change with a low cost: KetForge installs only from a clone and has no tagged release.
- D6: Chose to compute amplitude flows (R7) in the core, by applying the existing kernel to each occupied basis state and scaling by its amplitude, over computing `U·ψ` in TypeScript, which would be a second simulator.
- D7: Chose the standard library's sine and cosine over a shared `libm` crate. Native and WebAssembly builds can differ in the last bit of an amplitude, but that changes a seeded count only if a draw lands in a gap of about 1e-16, which does not justify a dependency.
- D8: Chose to port display formatting (angles, kets, factored form) to TypeScript over moving it into Rust, which would rewrite working Python for a small amount of string code. The text may differ from Python in small ways; the numbers come from the shared core, and the generated Python is checked by running it.
- D9: Chose SVG for the circuit and Canvas for the evolution view over SVG for both. At the R14 limit the evolution view has about 1,600 discs and up to 3,000 ribbons, and updating that many SVG nodes on each drag event puts R10 at risk. The step table gives the selected step's values as text for screen readers.
- D10: Chose few front-end dependencies: `useReducer` for state and history, pointer events for dragging (HTML drag-and-drop lacks touch support), plain CSS and fonts bundled with the site. Tools are npm, Biome and Vitest. Browser tests are Gherkin features run by Cucumber.js, with Playwright driving the browser.
- D11: Chose `wasm-bindgen`, with its CLI pinned to the crate version, over the prototype's hand-written memory interface, which has no error messages or types.

## Design

**Core.**

- `SwapOperation { targets: [usize; 2] }` validates range, then duplicates. Its kernel exchanges amplitudes whose two target bits differ, in one pass.
- `Circuit::operations()` returns `&[Operation]`; `add_gate(GateOperation)` keeps its signature.
- `StateVector::bloch_vector(qubit) -> Result<[f64; 3], Error>`.
- `Operation::amplitude_flows(&self, &StateVector) -> Result<Vec<AmplitudeFlow>, Error>`, where `AmplitudeFlow { from, to, amplitude }`. It is limited by `MAX_STEP_QUBITS` and omits exact zeros. Flows with the same `to` sum to that amplitude of the next state.

**`ketforge-wasm`.** Core error text becomes a JavaScript error. It is always seeded, so it needs no operating-system randomness.

- `Circuit`: `new(n)`, `gate(name, target, controls, theta?)`, `swap(a, b)`, `runSteps() -> Run`.
- `Run`: `amplitudes(step)`, `bloch(step)` and `amplitudeFlows(step)` as flat `Float64Array`s, and `sample(shots, seed)`, which takes the seed as a `bigint` and returns one count per basis state.

**`web/`.**

- `model/`: circuit type, pure reducer, history and placement rules (R5). Angles are stored in units of π, and the generated Python evaluates them in the same order (`k * pi / d`), so both sides get the same double.
- `sim/simulate.ts`: one pure `simulate(circuit) -> Simulation`, which copies everything out of WebAssembly and frees it. Every view reads this one object, so all views update together (R10).
- `format/`: angles, kets, factored form and Python code.
- `examples.ts`: the prototype's six examples (Bell, GHZ, Grover, QAOA Max-Cut, Interference, Fourier). Fourier covers swap.
- `components/`: palette, circuit, inspector, evolution view and step panels.

## Risks

- The 50 ms target is unmeasured. KET-5.7 measures it; if it misses, the first fallback is redrawing only the columns after the changed gate.
- Node.js becomes a requirement for `just check` from KET-5.3. `just setup`, `just examples` and `just tutorial` stay free of it, so the README's install route does not change.
