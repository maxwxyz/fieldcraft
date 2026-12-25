# Check of the head of PR 1794

Head c9d0a65 (`claude/mass-check`), on `develop` 57ac8658. Linux x86_64, no GPU hardware. Dev profile, but for the heavy tests of the solver.

Three commits on 4e4eb27, for the three findings of the review:

| Commit | Finding | What |
|---|---|---|
| 8ff2c33 | 5056046957 | sets with members that are not on the mesh are named in `missing_members`, and the sum is not complete |
| 3ff71d1 | 5056046955 | a point `about` whose inertia is not finite is refused |
| c9d0a65 | 5056046960 | the panel names unmeshed bodies and has the section Details |

The first two were seen on the old code before the fix. With a node of a point mass removed, the reply had a mass too small by that point mass, `complete: true` and `agrees: true`. With `about` at 1e200 mm it had `null` in the three tensors.

## 1. The commits on their own

| Command | Commit | Result |
|---|---|---|
| `cargo check -p fieldcraft-solver -p fieldcraft-engine -p fieldcraft-ui-egui --all-targets` | 8ff2c33 | builds, no warnings |
| the same | 3ff71d1 | builds, no warnings |

The test suites below ran on c9d0a65 only. The mass tests of the solver and the engine also ran while the first two commits were written.

## 2. Tests on c9d0a65

| Command | Passed | Failed | Ignored |
|---|---|---|---|
| `cargo test -p fieldcraft-model -p fieldcraft-solver` | 790 | 0 | 25 |
| `cargo test -p fieldcraft-engine` | 1056 | 0 | 29 |
| `cargo test --config 'profile.dev.package.epaint.debug-assertions=false' -p fieldcraft-ui-egui` | 870 | 0 | 2 |

CI builds without debug assertions; the `epaint` setting turns them off for that crate only. Without it, a debug build stops in `fields::tests::a_pictured_rows_label_is_described_by_its_help`, which this change does not touch (seen on f1ce2d8e35, not run again here).

Errors: none.

## 3. Heavy tests on c9d0a65

The tests that `cargo xtask test --heavy` selects (ignored, without `nightly_` and `known_failure_`). They were started from the built test programs, one program after the other, because xtask starts all of them at the same time and the machine has 16 GB of memory.

| Crate | Command for each test program | Passed | Failed |
|---|---|---|---|
| fieldcraft-solver (ci profile) | `<program> --ignored --exact <names>` | 25 | 0 |
| fieldcraft-engine (dev profile) | the same | 24 | 0 |
| fieldcraft-ui-egui (dev profile, `epaint` setting as above) | the same | 2 | 0 |

Errors: none.

## 4. Other checks on c9d0a65

| What | Result |
|---|---|
| `cargo fmt --all --check` | no findings |
| `cargo clippy --all-targets -- -D warnings` for the model, solver, engine and ui-egui | no findings |
| `cargo xtask layers`, `unit-factors`, `assets`, `libm` | no findings |
| `docs/features.md` against `fieldcraft-cli features` | up to date |
| 12 oracle cases with modes, harmonic, random or implicit dynamic steps (`oracle --case … --no-write`, dev profile) | 60 values pass and match their fixtures |
| the two example scripts of the PR text | the same numbers as on bac4dc6; the first reply has one more key, `missing_members`, which is empty |

Not run: the rest of the oracle, the wasm build, the nightly tests, macOS and Windows.

## Picture

`mass-check-details.png` is the panel on c9d0a65 with Details open. Its sections start closed in the app; for the picture they were set open. The model is a bar with hexahedra, a pin with tetrahedra and a cover without a mesh.
