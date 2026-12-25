# Part 2 of #1779, one factorisation for many loads: where it stands

Stopped on 2026-12-25 on request. There is no pull request and no branch `claude/shared-factorisation`.

**Commit:** 4dea709 on `claude/shared-factorisation-work`. Its content is the clean series 66b194e (solver), fd02316 (engine), f7ac341 (docs) on `develop` at 57ac8658, which the branch contains. To continue, start from f7ac341. It does not need part 1.

## What works

- `solve.run` factorises once for the linear static and coupled temperature-displacement steps that hold the same degrees of freedom, and solves one load vector per step.
- It solves these steps in a row, where the first of them stands. The reply keeps the order of the model.
- Example `pr-text/shared-factorisation.json` (19,764 nodes, six steps, 4 threads, whole program run): 16.6 to 18.0 s before (4 runs), 4.4 to 4.8 s after (7 runs). Peak memory 1,031 to 1,062 MB before, 888 to 899 MB after.
- Results are equal bit for bit: the saved file with all results is the same from `develop`, from this code on 1, 2 and 7 threads, and from six single `solve.static`.

## What ran

| Check | Commit | Result |
|---|---|---|
| `cargo test -p fieldcraft-solver` | f7ac341 | 486 passed, 0 failed, 25 ignored |
| `cargo test -p fieldcraft-engine` | f7ac341 | 1036 passed, 0 failed, 28 ignored; integration tests passed |
| `cargo fmt --check`, Clippy with `-D warnings` for solver and engine | f7ac341 | clean |
| `cargo xtask layers`, `unit-factors`, `assets`; `docs/features.md` generated again | f7ac341 | OK, no difference |
| First commit on its own, `cargo check` of solver and engine with all targets | 66b194e | no error, no warning |
| Heavy tests of solver (25) and engine (23), timing, saved files | same changes on `develop` at f1ce2d8 (14fa2cc) | all passed |
| Engine's heavy integration test `vol_recipes` | f7ac341 | 1 passed |

## Open

- Heavy tests and timing were not repeated on 57ac8658. The wasm build, the oracle and the full gate did not run.
- Merging with part 1 gave no conflict, and the new solver tests of both parts passed together. That was checked with part 1 at c039b33 on f1ce2d8; with c370c12 only the absence of text conflicts was checked.
- Because of the new order, a linear static step that stands later in the model can be solved before a step that fails, and its result stays. A failing linear static step can stop the run before a frequency step that stands ahead of it.
- Single `solve.static` calls share nothing. Only one factor is held at a time.
- The branch marks the item as done in `ROADMAP.md`. That is only true once it is merged.
