# New state for #1793

- Finished state: `7b3a8dc874a07040603781db93872e3a0c7f4705`, 11 commits on `develop` at `e0652cf6600aae9d15968ca96b55195b5d4fd43e`, no merge commit.
- It is on `claude/dazzling-maxwell-6ac2hi`. `claude/load-combinations` is still at `c370c1220eeb1f73e9b5695cd3f3739fd49809f7`: replacing it needs a force push, which Max's task for this session rules out. The commits named in `replies-1793.tsv` are on the pull request only after that step.
- Conflict: only `ROADMAP.md`, row M4. The text of `develop` is kept and the entry on load combinations added at its end. Apart from that the patches are those from before the rebase.

| Commit | What |
|---|---|
| d87d1d6 | model: named combinations of linear static steps |
| 57d8bb3 | solver: add linear static results with factors |
| 0acebac | engine: results commands read load combinations by name |
| ac03f8a | ui: list load combinations with the solved steps |
| 586dc3d | docs: manual page for load combinations |
| 436dd77 | model: supports of a reference point by its active degrees of freedom, named masks |
| c572150 | model: a support along an axis is a global degree of freedom |
| 3a6b419 | views: say why a saved view's load combination cannot be formed |
| 00041b8 | forms: offer only linear static steps for a load combination |
| b238345 | ui: plot a load combination that is not on display along a path |
| 7b3a8dc | oracle: load combinations of a cantilever bent about both axes |

What ran on which commit is in the table of `load-combinations.md`.

## Before posting

- `develop` at e0652cf does not build `crates/solver/tests/thermal.rs` (line 611, `Vec` instead of `AmplitudePoints`, from 0836bb3 and 490fc55). A CI run that tests or lints the solver will be red on this pull request until `develop` is fixed. The fix is `.into()` after the `vec![...]`; it is not in this branch.
- The review comments were not readable here. That 5056232314 is about the reference point and the support direction, and 5056232324 about the path panel, is inferred from the order of the comments. Please check these two answers against the comments.
- The pictures are from the application built at the content of the last commit before the rebase, under Xvfb with software rendering, taken with `ui.screenshot`: `pictures/combination-form.png` and `pictures/combination-results.png`.
