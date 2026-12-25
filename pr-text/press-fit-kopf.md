# Checks of the rebased branch

Branch `claude/press-fit` at `89d78fd28f399d89c242b2b5ac97bcccc93ee7ea`, on `develop` `57ac8658`. Everything ran on that commit unless a row says otherwise. Nothing had to be changed: the branch was not pushed again and its head is still `89d78fd`.

Machine: Linux x86_64, 4 cores, 15 GB, no GPU. Tests and the oracle were built with the `ci` profile.

## Each commit on its own

`cargo check --all-targets` for `fieldcraft-model`, `-fem`, `-solver`, `-io`, `-decks`, `-explicit`, `-engine` and `-ui-egui`:

| Commit | Subject | Result |
|---|---|---|
| `7411c7b` | model: an interference fit as a contact's initial penetration | builds, no warnings |
| `f545cf0` | solver: press an interference fit in as a load that grows with the step | builds, no warnings |
| `37ddbdd` | engine, ui: interference fits in the contact commands, their form and the reply | builds, no warnings |
| `89d78fd` | docs, oracle: interference fits against Lamé | builds, no warnings (same code as `37ddbdd`) |

`git range-diff f1ce2d8..9c7c361 57ac8658..89d78fd`: the first three commits are the same, the fourth differs only in the total of `docs/oracle.md`.

## Tests on 89d78fd

| Crates | Passed | Failed |
|---|---|---|
| `fieldcraft-model`, `-fem`, `-solver`, `-io`, `-decks`, `-explicit` | 1661 | 0 |
| `fieldcraft-engine`, unit tests (with `hostile_params_never_panic`) | 1036 | 0 |
| `fieldcraft-engine`, integration tests | 8 | 0 |
| `fieldcraft-ui-egui` | 865 | 0 |
| `fieldcraft-mcp`, `-cli`, `-testkit` | 65 | 0 |

Heavy tests (every ignored test but the known failures and the nightly one):

| Crate | Passed | Failed |
|---|---|---|
| `fieldcraft-solver` | 26 | 0 |
| `fieldcraft-engine` | 24 | 0 |
| `fieldcraft-explicit` | 4 | 0 |
| `fieldcraft-ui-egui` | 2 | 0 |
| `fieldcraft-decks` | 1 | 0 |
| `fieldcraft-io` | 1 | 0 |

The heavy tests were run from the test programs directly, not through `cargo xtask test --heavy`: the whole set at once does not fit into the memory of this machine.

## Oracle on 89d78fd

| Check | Result |
|---|---|
| Full run | 682 of 692 quantities pass, 10 known failures, 161 active cases, 131 theory |
| `docs/oracle.md` as the run writes it | byte for byte the file in `89d78fd` |
| `nl-press-fit`, `nl-press-fit-plane-strain` | all 22 quantities pass and match their fixtures |

The `nightly` cases were not solved again; as in every normal run they were checked by their fixtures.

## Other checks on 89d78fd

| Check | Result |
|---|---|
| `cargo fmt --all --check` | clean |
| clippy, `--all-targets -- -D warnings`, the eight crates above | clean |
| `cargo xtask assets`, `layers`, `unit-factors`, `libm` | clean |
| `cargo check --target wasm32-unknown-unknown` for `-solver`, `-io`, `-explicit` | builds |
| `docs/features.md` against `fieldcraft-cli features` | identical |
| The script `press-fit.json`, and the same with `"mesh"` | the reply is identical to that of `9c7c361`, so the numbers in the PR text hold |
| Six of the ten older nonlinear contact cases, against `f1ce2d8` | same reply digit for digit, apart from the new fields |
| Units per quantity (#1592, new in `develop`): length in inches, pressure in psi | `interference` and `max_pressure` follow them |

Not run: the full gate (`cargo xtask ci`), the wasm check of the other crates, and anything on a GPU.

## To update in the PR text

`press-fit.md` was written for the branch before the rebase. Three things in it are out of date:

- "All checks ran on the code of 9c7c361": now `89d78fd`.
- "679 of 689 quantities pass": now 682 of 692.
- The test counts of `-engine` (985, now 1036) and `-ui-egui` (836, now 861 unit tests).
