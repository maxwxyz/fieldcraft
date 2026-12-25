# Check of the head of PR 1794

Head 4e4eb27 (`claude/mass-check`), on `develop` 57ac8658. Linux x86_64, dev profile, no GPU hardware.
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

The `epaint` setting is the one CI has. Without it, a debug build stops in `fields::tests::a_pictured_rows_label_is_described_by_its_help`, which this change does not touch (seen on f1ce2d8e35, not run again here).

Errors: none.

## 3. Heavy tests on 4e4eb27

Running. The results follow here.
