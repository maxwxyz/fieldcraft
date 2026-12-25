interaction.contact: press fits, an interference that is applied as a load

Closes #1780

## What and why

A contact pair can now be a press fit. `initial_penetration` has a third choice beside `adjust` and `refuse`:

```json
{"command": "interaction.contact.pair", "params": {"name": "Fit", "main": "hub_bore", "secondary": "shaft_seat",
  "friction": {"static": 0.15}, "initial_penetration": {"interference": 0.03}}}
```

- `{"interference": 0.03}` is the interference normal to the surface, on a cylinder the difference of the radii. The mesh does not have to show it: the parts can be drawn touching, overlapping or a little apart.
- `{"interference": "mesh"}` takes the overlap the parts are drawn with, node by node, and the reply says how much that is.
- `adjust` and `refuse` are written, saved and solved as before. Old files load unchanged.

The interference is a load. In the first nonlinear static step it grows with the load factor from zero to its full value, and the steps that continue from that step hold it. It depends on the load factor alone, so an increment that is cut back meets the same value again.

`solve.nonlinear` now gives the `interference` reached and the `closed_area` for each contact, beside the normal force and the largest pressure. The contact dialog has the new choice with its help text.

Refused by name: negative, infinite and huge lengths; an interference or an overlap larger than the elements at the joint; surfaces that do not face each other; general contact; linear and explicit steps; the Abaqus and LS-DYNA writers (the Nastran writer refuses contact anyway).

**A question for the maintainers.** The issue asks whether the interference belongs to the contact or should be a load of its own. This makes it a property of the contact. The calculation is kept apart in `crates/solver/src/contact/interference.rs`: the solver only asks `applied(start, load_factor)` for the share that is pressed in, so a separate load would replace that function and the share kept from the last step (`Committed::applied`).

**Friction in a fit.** Parts that are free along the joint slide on each other near its ends while they are pressed together. The solver did not converge there on most meshes, whatever the size of the increment. A fit with friction therefore bounds the friction of a node with the multiplier of the last augmentation (Laursen & Simo 1993) and cuts a Newton correction to where its work vanishes (Matthies & Strang 1979). A model without such a fit runs the code it ran before.

## Before and after

The script of the issue, the parts drawn 0.03 mm into each other. `press-fit.json` beside this text has `{"interference": 0.03}`; the other rows change only that value:

| `initial_penetration` | Before (f1ce2d8) | After |
|---|---|---|
| `"adjust"` | pressure 0, 0 closed nodes, "5 node(s) start inside the main surface … taken out of the gap" | the same |
| `"refuse"` | error: "node 41 starts 3.0000e-5 inside the main surface" | the same |
| `{"interference": 0.03}` | error: "unknown variant `interference`, expected `adjust` or `refuse`" | see below |
| `{"interference": "mesh"}` | the same error | the same result as 0.03, to 10 digits, with "its interference is the overlap of the meshes, 3.0000e-5 m to 3.0000e-5 m at 5 of its 5 nodes" |

```json
{"name": "Fit", "interference": 0.03, "normal_force": 149178.8576693193, "force": [-149178.8576693193, 0.0, 0.0],
 "max_pressure": {"node": 82, "value": 79.06277923403623}, "closed_area": 1886.8405477460299,
 "closed_nodes": 5, "slipping_nodes": 0, "augmentations": 6}
```

Lamé gives 79.121 MPa and 149,139 N. The shaft is drawn to a radius of 30.03 mm here, which is why the area is a little larger than 2 π · 30 · 10 mm².

The same fit as a quarter in 3D, von Mises stress, same view, ten bands from 0 to 200 MPa. Before (`adjust`) and after (`{"interference": 0.03}`):

![before](press-fit-before.png)
![after](press-fit-after.png)

## How it was verified

All checks ran on the code of 9c7c361, the last commit of this branch (Linux x86_64, 4 cores, no GPU). Most of them ran just before a one-line comment was added to `interference.rs`; nothing else differs.

The case of the issue: shaft radii 10 and 30 mm, hub to 60 mm, steel (210,000 MPa, 0.3), 0.03 mm of interference on the radius, plane strain. The source of every reference value is Lamé's solution for the built-up cylinder (Timoshenko & Goodier, *Theory of Elasticity*, 3rd ed., 1970, §28), and Coulomb's law for the pull.

New oracle cases (`tests/oracle/`), with their refinement tables in the READMEs:

| Case | Quantity | Reference | Measured | Error | Tolerance |
|---|---|---|---|---|---|
| `nl-press-fit`, a length | pressure | 79.1209 MPa | 79.1214 | +0.0006 % | 0.1 % |
| | hoop stress, hub at the joint | 131.868 MPa | 132.304 | +0.33 % | 1 % |
| | hoop stress, shaft at its bore | −178.022 MPa | −179.101 | +0.61 % | 1 % |
| | hoop stress, shaft at the joint | −98.901 MPa | −98.860 | −0.04 % | 1 % |
| | radial displacement, outside of the hub | 0.0137143 mm | 0.0137143 | +0.0002 % | 0.1 % |
| | force the shaft slides at, 2 π b L μ p (μ = 0.15, L = 10 mm) | 22,370.9 N | 22,371.0 | +0.0006 % | 0.2 % |
| `nl-press-fit`, `"mesh"` | pressure | 79.1209 MPa | 79.1927 | +0.09 % | 0.2 % |
| | hoop stress, hub at the joint | 131.868 MPa | 132.353 | +0.37 % | 1 % |
| | hoop stress, shaft at its bore | −178.022 MPa | −179.061 | +0.58 % | 1 % |
| | hoop stress, shaft at the joint | −98.901 MPa | −98.828 | −0.07 % | 1 % |
| `nl-press-fit-plane-strain`, 40 facets on 56, finite sliding | mean pressure | 79.1209 MPa | 79.1350 | +0.02 % | 0.5 % |
| | hoop stress, hub at r = 45 mm | 73.260 MPa | 73.271 | +0.01 % | 0.5 % |
| | radial stress, hub at r = 45 mm | −20.513 MPa | −20.519 | +0.03 % | 1 % |
| | hoop stress, shaft at r = 20 mm | −111.264 MPa | −111.275 | +0.01 % | 0.5 % |
| | radial stress, shaft at r = 20 mm | −66.758 MPa | −66.773 | +0.02 % | 1 % |
| | hoop stress, shaft at its bore | −178.022 MPa | −181.663 | +2.05 % | 3.2 % |

Tests in `crates/solver/tests/press_fit.rs`:

| Check | Expected | Measured |
|---|---|---|
| Pressure, axisymmetric, a length, 4 and 8 elements per 10 mm, nodes that match or not | 79.121 MPa (Lamé), error falls | 0.142 %, 0.036 % off |
| The same, the parts drawn overlapping by half | the same | 0.102 %, 0.004 % |
| The same, the parts drawn a little apart | the same | 0.223 %, 0.117 % |
| The same, `"mesh"` | the same | 0.062 %, 0.045 % |
| 3D quarter, a length, matching facets / 6 on 8, then 12 on 16 | the same | 1.50 %, 0.37 % / 1.33 %, 0.32 % |
| 3D quarter, `"mesh"`, matching facets | the same | 0.57 %, 0.08 % |
| 3D quarter, `"mesh"`, 20 facets on 28, then 40 on 56 | the mean overlap of the two polygons, 74.8 % and 93.7 % of the full force | 74.8 %, 93.7 %; with the surfaces swapped 76.3 %, 93.8 % |
| Radial and hoop stress over the radius, a length / `"mesh"` | Lamé | largest error 2.1 %, then 0.7 % / 1.9 %, then 0.4 % of the pressure |
| Interference 0 on touching surfaces | the plain contact, bit for bit | identical |
| The shaft pressed in, then moved along its axis as a whole (L = 20 mm, μ = 0.15) | 2 π b L μ p = 44,741.8 N | 44,782.8 N (+0.09 %) |
| A force on the end of a shaft that is free to contract | μ N = 40,295 N with the normal force left on it | pulled out at 40,262 N (−0.08 %) |
| 0.03 mm in 1 and in 10 increments | equal | 79.49435366 MPa in both |
| 0.6 mm, which needs cutbacks, in 5 and in 50 increments | equal | 1,602.336801 MPa in both |
| Steps that continue | hold the fit | hold it |
| Free ends with friction, three meshes (the finer two in the heavy run), either surface the main one, small and finite sliding | converges, no node above μ p, the normal force settles | 274,271, 274,048, 274,030 N (shaft as the secondary surface, small sliding) |
| 1 and 4 threads | bit for bit | identical |

Existing contacts are unchanged: the recipes of the ten nonlinear contact cases that were in `tests/oracle/` give the same reply with the CLI built from f1ce2d8 and from this branch, digit for digit, apart from the new fields.

Also run on that code:

- `cargo test` for `fieldcraft-model`, `-fem`, `-solver`, `-io`, `-decks`, `-explicit` (101 test groups), `-engine` (985 tests, with `hostile_params_never_panic`, and its integration tests), `-cli`, `-testkit`, `-ui-egui` (836 tests) and `-mcp`: all pass.
- Heavy tests (every ignored test but the known failures and the nightly one) of `fieldcraft-io` (1), `-decks` (1), `-explicit` (4), `-solver` (26), `-engine` (24) and `-ui-egui` (2): all pass.
- The oracle: 679 of 689 quantities pass; the other 10 are the known failures that were there before. No fixture of an older case moved. It ran with the `ci` profile, not the release profile.
- Each commit builds with the engine, the CLI and the app's crates, and the tests of `-model`, `-decks`, `-explicit` and `-solver` pass on the first, those and `-fem`, `-io` on the second. The third and the fourth have the same code.
- `cargo fmt --all --check`, clippy with `-D warnings` on every crate touched, `cargo xtask assets`, `layers`, `unit-factors` and `libm`.
- `cargo check --target wasm32-unknown-unknown` for `fieldcraft-solver`, `-io` and `-explicit`.
- 48 more scripts with free, symmetric and held ends, four meshes, either surface the main one, small and finite sliding, all with friction: all converge.
- Not run: the full gate, and anything on a GPU (this changes neither).

What it does not do:

- With `"mesh"`, curved surfaces whose facets do not match overlap by a different amount at every place. The force is that of the mean overlap, coarse facets touch only in part, and the pressure peaks there. The manual says to give a length instead.
- hex20 on coarse meshes: the multipliers alternate between corner and mid-side nodes and the augmentation stops at its limit with a warning. The mean pressure is within 1 % of Lamé there, the nodal pressures are not.
- With friction, 3D quarters whose ends are free need many augmentations (70 to 140 over the step). One of six test runs reached the limit in its first increment and warned, 1.2e-6 from settled against a tolerance of 1e-6.
- A shrink fit has no temperature of its own. Give the interference that is left when both parts have the same temperature.
- #1694 (the overlap check) is not in `develop`, so showing such a pair as a declared interference there is left for it.

Two limits that were there before and are not changed here: a contact with friction and no interference that is pressed by heat stops at about 65 % of its friction when it is pulled ("tangent stiffness is singular"); and the derivative of the mortar integral misses a term where the edges of the two surfaces are parallel. Fits have that term, every other contact keeps its results.

## Checklist
- [ ] The issue was assigned to me before I started (see CONTRIBUTING.md)
- [x] `cargo fmt --all`, `cargo clippy -p <crates I touched> --all-targets -- -D warnings` and their tests pass
- [x] Before/after pictures for any visible change
- [x] A change to `crates/gpu` or `crates/lbm-gpu`: none
- [x] No code, text or data from GPL-family projects or commercial CAE products

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7GzPXvsbBxGY1KiT6
