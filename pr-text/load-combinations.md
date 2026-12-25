results: named load combinations of linear static steps (#1779)

Part of #1779

## What and why

A part usually sees several loads at once: weight, pressure, a side load, each with its own factor and sign. Until now FieldCraft could show each step alone. To see them together you had to solve another step for every combination, or add the numbers by hand.

You can now name a sum of solved linear static steps and read its results like those of a step, without solving again:

```json
{"command": "model.combination.create", "params": {"name": "Lift_side_wind",
  "terms": [{"step": "Weight", "factor": 1.35}, {"step": "Wind", "factor": -1.5}],
  "note": "factors from the project's load list"}}
```

- **Where the name works:** every results command that takes a solved step finds a combination by its name: `solve.probe`, `results.contour`, `results.deformed`, `results.reactions`, `results.linearize`, `results.path`, `results.export.vtu`, `results.export.csv` and saved views. In the app, the ribbon has *Steps › Combination*, and combinations are listed with the solved steps in the browser and in the results panel.
- **What is added:** displacements, rotations, reactions, strain and stress tensors, shell and beam section forces. The von Mises stress, the principal stresses and the safety factor are computed from the summed tensor. Scalars are never added.
- **When it is computed:** when a command asks for it. The model file keeps the terms and the note, never a second copy of the results. Only a combination that is on display is kept in memory.
- **When it is stale:** as soon as one of its steps is. `solve.probe`, `results.path`, `results.linearize` and the VTU export refuse a stale one and name the step to solve again.
- **What is refused, with the reason and an unchanged model:** a step that is not linear static or does not exist, steps that hold different degrees of freedom (the message names the node and the direction), a thermal load or an initial stress in a step, contact in the model, steps solved on another mesh or on a grid, a factor that is not finite or beyond 1e9, more than 1000 terms, a step listed twice, a name a step already has.
- **Files:** `combinations` is an optional entry of file format 8, which no release has written yet. A file without combinations is byte for byte what it was before.

The factors are the user's. No design code's factors are built in and no combinations are generated.

### Limits

- A name follows the rules of every other definition (letters, digits, `_`, `-`), so the issue's example `Lift, side wind` is refused. Free text goes into `note`.
- There is no edit command yet: delete the combination and create it again.
- The wall stresses of pipes are left out, with a warning, when only some of the combined steps have a pipe pressure.
- `results.fatigue` refuses a combination by name. #1723 is the place for load histories.
- This change does not depend on #1670 or #1738 and edits none of their lines on purpose.
- The second half of the issue, one factorisation for many loads, is its own pull request.

## Before and after

The same script (`pr-text/load-combinations.json`): the bar of the issue, 200 × 20 × 20 mm, hex8, 20 × 4 × 4 elements, one end fixed, 1000 N along it in step `S0`, 100 N across it in step `S1`, both loads in step `Both`, and the combination `Sum` = 1 · `S0` + 1 · `S1`. Run with `fieldcraft-cli run load-combinations.json --results`.

**Before** (`develop` at f1ce2d8):

```text
error: step 15 (model.combination.create): unknown command `model.combination.create`
```

**After**, von Mises stress in MPa from `solve.probe`:

| Point (mm) | `S0` | `S1` | Larger of the two | `Both`, solved | `Sum`, combined |
|---|---:|---:|---:|---:|---:|
| (50, 0, 0) | 2.500 | 9.925 | 9.925 | 12.418447 | 12.418447 |
| (50, 20, 20) | 2.500 | 9.925 | 9.925 | 7.435490 | 7.435490 |
| (100, 20, 0) | 2.500 | 6.618 | 6.618 | 4.132312 | 4.132312 |

At the first point the larger of the two steps, which is what an envelope shows, is 20 % too low. At the other two it is too high.

Reactions of `Sum`: applied (1000, 100, 0) N, support `root` (-1000, -100, 0) N.

The same script without the combination, saved with the CLI of `develop` and with this branch, gives the same 1,000,327 bytes and the same replies.

In the app, after the same script (drawn offscreen with `ui.capture`). There is no picture from before, because neither the entry nor the form existed:

<!-- Drag in pr-text/pictures/combination-results.png -->
The combination `Sum` in the browser under *Results*, its von Mises contour and its reaction sums.

<!-- Drag in pr-text/pictures/combination-form.png -->
The form behind *Steps › Combination*.

## How it was verified

Reference values come from the direct solution, from theory and from equilibrium. No other solver was run.

| Case | Target | Source | Measured | Test |
|---|---|---|---|---|
| Bar of the issue: `Sum` against both loads solved in one step, at the three points above | equal to 1e-10 relative | the direct solution | displacement 9.4e-16, stress 2.2e-13, principal stress 2.3e-13, von Mises 4.6e-14 | `the_bar_of_the_issue` |
| The same, von Mises at (50, 0, 0) mm | 12.418 MPa, envelope 9.925 MPa | #1779 | 12.418447 and 9.924792 MPa | same |
| Cantilever of hex20 solids, axial and two transverse end loads, four sets of factors with both signs: σx at mid-span on the four corners | N/A + My z/Iy - Mz y/Iz | beam theory (Timoshenko and Goodier 1970) | largest error 4.2e-5 where the largest stress is 16.25, for example 12.262535 for 12.262500 | `a_cantilever_under_three_combined_loads_follows_beam_theory` |
| Cantilever of one three-node beam, the same loads: tip deflection, root forces and moments | the Timoshenko beam | closed form | equal to 1e-9 relative | `a_beam_cantilever_under_three_combined_loads_is_exact` |
| Solids with a distributing coupling, every field | equal to 1e-10 relative | the direct solution | at most 1.1e-13 | `a_combination_is_the_direct_solution_of_solids_and_a_coupled_point` |
| Shells, beams and a pipe under pressure, every field | equal to 1e-10 relative | the direct solution | at most 1.3e-14 | `a_combination_is_the_direct_solution_of_shells_and_beams` |
| Prescribed displacements with factors | equal to 1e-10 relative | the direct solution | at most 3.8e-15 | `prescribed_displacements_add_with_their_factor` |
| Reactions of `Sum` | (-1000, -100, 0) N | the sum of the loads | (-1000.00000000015, -99.99999999931, 8e-12) N | `the_bar_of_the_issue` |
| One step with factor 1; every factor 0 | the step; zero | bit for bit | bit for bit | `factors_of_one_and_zero_are_exact` |

Refusals are tested one by one, each with the message it gives and an unchanged model: `hostile_combinations_are_refused`, `the_steps_must_hold_the_same_degrees_of_freedom`, `a_part_that_does_not_follow_the_load_is_refused` and `contacts_and_later_edits_are_named` in the model, `results_that_do_not_add_are_refused` in the solver, `what_does_not_add_is_refused` and `results_that_no_longer_add_are_refused` through the commands. Saving, loading, undo, renaming and deleting a step, stale results and saved views have tests in `crates/engine/src/combination/tests.rs`.

Checks that ran, on Linux x86_64. c039b33 is the last commit of this branch:

| Check | Commit | Result |
|---|---|---|
| Each commit on its own: `cargo check` of model, solver, io, engine and ui-egui with all targets | 291ad43, 0981947, 97d41ce, db13203; c039b33 changes documentation only | no error, no warning |
| `cargo test -p fieldcraft-model` | c039b33 | 296 passed |
| `cargo test -p fieldcraft-solver --test combine` | c039b33 | 7 passed |
| `cargo test -p fieldcraft-solver`, whole crate | before the last simplification of `combine.rs`, the only solver file this branch adds code to | all passed |
| `cargo test -p fieldcraft-engine` | c039b33 | 994 passed, 28 ignored; the crate's integration tests passed |
| `cargo test -p fieldcraft-ui-egui` | c039b33 | 837 passed, 2 ignored |
| `cargo test -p fieldcraft-io`, `-p fieldcraft-mcp`, `-p fieldcraft-cli` | c039b33 | all passed |
| Heavy tests (`#[ignore = "heavy..."]`, without `nightly_*` and `known_failure_*`) of solver, engine, ui-egui and io; model has none | c039b33; solver as above | all passed (engine 23, ui-egui 2, io 1, `vol_recipes` 1) |
| `cargo fmt --all --check`; `cargo clippy -p <crate> --all-targets -- -D warnings` for model, solver, io, engine and ui-egui | c039b33 | clean |
| `cargo xtask layers`, `unit-factors`, `assets` | c039b33 | OK |
| `docs/features.md` generated again | c039b33 | no difference |

The heavy tests were started from the test binaries one after another instead of through `cargo xtask test --heavy`, because the machine has 15 GB of memory. The numbers for c039b33 were measured on the same code before one comment in `rename.rs` was wrapped. The wasm build, the oracle and the rest of the gate did not run here.

## Checklist
- [ ] The issue was assigned to me before I started (see CONTRIBUTING.md)
- [x] `cargo fmt --all`, `cargo clippy -p <crates I touched> --all-targets -- -D warnings` and their tests pass
- [x] Before/after pictures for any visible change
- [x] A change to `crates/gpu` or `crates/lbm-gpu`: the real GPU it ran on is named above (none is changed)
- [x] No code, text or data from GPL-family projects or commercial CAE products

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7TJFn8wsZCgqovDLx
