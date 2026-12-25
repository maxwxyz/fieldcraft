# Check of the head of PR 1794

Head 4e4eb27 (`claude/mass-check`), on `develop` 57ac8658. Linux x86_64, no GPU hardware. Dev profile, but for the heavy tests of the solver.
The commits were read and built only; nothing was pushed to `claude/mass-check`.

The difference between bac4dc6, which was tested before, and 4e4eb27 is the `develop` commit 57ac8658, byte for byte.

## 1. The commits on their own

| Command | Commit | Result |
|---|---|---|
| `cargo check -p fieldcraft-solver -p fieldcraft-engine -p fieldcraft-ui-egui --all-targets` | 8b15bad | builds, no warnings |
| the same | 53f1e81 | builds, no warnings |

## 2. Tests on 4e4eb27

| Command | Passed | Failed | Ignored |
|---|---|---|---|
| `cargo test -p fieldcraft-model -p fieldcraft-solver` | 789 | 0 | 25 |
| `cargo test -p fieldcraft-engine` | 1055 | 0 | 29 |
| `cargo test --config 'profile.dev.package.epaint.debug-assertions=false' -p fieldcraft-ui-egui` | 869 | 0 | 2 |

CI builds without debug assertions; the `epaint` setting turns them off for that crate only. Without it, a debug build stops in `fields::tests::a_pictured_rows_label_is_described_by_its_help`, which this change does not touch (seen on f1ce2d8e35, not run again here).

Errors: none.

## 3. Heavy tests on 4e4eb27

The tests that `cargo xtask test --heavy` selects (ignored, without `nightly_` and `known_failure_`). They were started from the built test programs, one program after the other, because xtask starts all of them at the same time and the machine has 16 GB of memory.

| Crate | Command for each test program | Passed | Failed |
|---|---|---|---|
| fieldcraft-solver (ci profile) | `<program> --ignored --exact <names>` | 25 | 0 |
| fieldcraft-engine (dev profile) | the same | 24 | 0 |
| fieldcraft-ui-egui (dev profile, `epaint` setting as above) | the same | 2 | 0 |

Errors: none.

Not run on 4e4eb27: the oracle (12 cases ran on bac4dc6), Clippy, fmt and the xtask checks (they ran on bac4dc6), wasm, the nightly tests, macOS and Windows.

The tables "What ran" in `mass-check.md` name the commits before the fold (485b34e, 5cbb489, de2fecf, bac4dc6 and older).
