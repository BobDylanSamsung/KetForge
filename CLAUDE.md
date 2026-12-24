# KetForge

Educational quantum-circuit state-vector simulator: a Rust core used through a Python interface. Read `docs/ARCHITECTURE.md` and `docs/dev/ROADMAP.md` before changing anything.

## Working rules

- Work on one work package at a time. Do not build features from later milestones.
- Design before code: agree the concept, the smallest change, alternatives and tests first.
- After planning, write the tests for each step and get them agreed before implementing; tests are the first phase of completing a step, not a separate step in the plan. Bug and CI fixes may go ahead without prior agreement, unless they need a design change.
- Treat agreed decisions as defaults to test, not reasons to defend them. Before writing or keeping any code, ask "is this the best way?" If something fails the sniff test (awkward call sites, forced imports, odd naming, inconsistent API), raise it with a concrete alternative instead of replying that it was already decided. Do not change the agreed architecture silently; record non-obvious decisions and changes in `docs/dev/DECISIONS.md`.
- Prefer `match` statements over multi-branch `if`/`elif`/`else` dispatch chains; keep simple binary `if`/`else`.

## Where things go

Each fact has one home; link to it by ID instead of restating it. Plan IDs are work-package IDs (`KET-x.y`), not Jira tickets.

| Content | File |
|---|---|
| Requirements, design, decisions and non-goals for the current work package | `.plans/<id>/spec.md` |
| Steps and their status | `.plans/<id>/plan.md` |
| Deviations and open questions during the current package | `.plans/<id>/log.md` |
| Decisions that outlive the package (`DEC-nnn`, append-only) | `docs/dev/DECISIONS.md` |
| Deferred or future work (`BL-nnn`, needs a trigger and milestone) | `docs/dev/BACKLOG.md` |
| How the system works, layer by layer | `docs/ARCHITECTURE.md` |
| How to use the public API | `docs/usage.md` |
| How to build, check and contribute | `CONTRIBUTING.md` |
| Milestones and work packages | `docs/dev/ROADMAP.md` |

Specs list out-of-scope items as one-line non-goals pointing at a `BL-nnn`. Closing a package means moving its remaining follow-ups to the backlog or deleting them.
- `ketforge-core` must not depend on PyO3 or NumPy.
- Little-endian qubit indexing everywhere: qubit 0 is the least-significant bit.
- Tests: small, self-contained, one behaviour each, with a readable name that states it. Parameterise instead of looping or copying. Separate arrange, act and assert with blank lines. Add a one-line comment and `// Arrange` / `// Act` / `// Assert` markers (`#` in Python) only in longer tests where the blocks are not obvious.
- Test necessity: before presenting tests, prune them yourself. Each test and each parameter case must catch a bug no other test catches; name that bug, and drop the case if you cannot. Use one case per branch or boundary. A layer tests only what it adds (the bindings test error mapping and array conversion, not range logic already tested in the core). Do not add a test that merely restates a lower layer or a reference oracle's result.
- Keep `python/ketforge/_ketforge.pyi` in step with the functions exposed by `ketforge-py`.

## Commands

Use the `justfile`; run `just` to list recipes. `just check` runs everything.
