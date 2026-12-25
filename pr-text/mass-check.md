model.mass: mass, centre of mass and inertia of the meshed model before a solve

Closes #1782

## What and why

A wrong density, a wall thickness entered twice or a part without a section all give a stress plot that looks fine. They also change the mass, and the mass is easy to check. Until now the only place that named it was the reply of `solve.frequency`, after a solve.

`model.mass` ("Mass Properties", next to Check Model) gives it before a solve. It needs a mesh, sections and densities. It needs no step, no loads and no elastic constants, and it changes nothing.

- Mass, volume, centre of mass, the full inertia tensor about the centre and about a point (`about`), and the principal moments with their axes. The help says which sign the products have: Ixy = −∫ x y dm, the same as in `model.mass.create`.
- The same values for each section, body or part instance (`by`), and for each point mass.
- Elements without a density or without a section are named and counted, and the sum is marked as not complete.
- A section or point mass on a set whose mesh a remesh replaced (#1599) is named in `stale_sets`, and the sum is marked as not complete. The labels of such a set name other elements now.
- `expected` takes a mass and a tolerance. The reply says if the model agrees. A sum that is not complete never agrees.
- With a design open, the volume, mass and centre of its solid bodies stand beside the values of their meshes, with the difference. Beams along the edges of a solid mesh (`mesh.line.generate`, #1543) are not counted as the volume of the body.
- In the app the reply opens as rows with units, a line for the expected mass and a table for each list.

There is one calculation (`model_mass` in `crates/solver/src/mass.rs`). It takes the mass matrices of the elements, so the values are those the solvers use. `solve.frequency` and `solve.implicit_dynamic` now take their total mass from it, and their own sums are gone.

**This also fixes a bug in `solve.frequency`.** For shells with an offset, the centre of mass stayed on the nodes and the inertia was too large. See "Before and after".

## Before and after

The same two scripts with `fieldcraft-cli run … --results`, before (`develop` at f1ce2d8e35) and after.

**A steel block, 200 × 20 × 20 mm** (`mass-check.json`: `mesh.block`, a set, a material with a density, a section, then `model.mass` with `"by": "section"`, `"about": [0, 0, 0]` and an expected mass of 6.3 × 10⁻⁴ t ± 1 %)

Before:

```
error: step 5 (model.mass): unknown command `model.mass`
```

After (part of the reply):

```json
"mass": 0.0006279999999999997,
"volume": 79999.99999999997,
"center_of_mass": [100.0, 10.0, 10.0],
"inertia": [0.041866666666666635, 2.114266666666661, 2.114266666666663, 0.0, 0.0, 0.0],
"inertia_about": [0.16746666666666657, 8.457066666666659, 8.45706666666666, -0.6279999999999999, -0.6279999999999999, -0.06279999999999998],
"principal_inertia": [0.041866666666666635, 2.114266666666661, 2.114266666666663],
"principal_axes": [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
"complete": true,
"expected": {"agrees": true, "difference": -2.000000000000335e-06, "mass": 0.00063, "relative_difference": -0.0031746031746037063, "tolerance": 0.01},
"units": {"length": "mm", "mass": "t", "rotary_inertia": "t·mm²", "volume": "mm³"}
```

In the app the same reply opens beside the model (`mass-check.png`):

<!-- Drag pr-text/mass-check.png in here. -->

**A steel plate of 400 × 250 × 30 mm whose nodes are on its top face** (`offset-plate.json`: one shell element with `offset` 0.5, then `solve.frequency`)

| `solve.frequency` | Before | After | Closed form |
|---|---|---|---|
| `center_of_mass` (mm) | 200, 125, **0** | 200, 125, **−15** | 200, 125, −15 |
| `total_inertia` (t·mm²) | 129.72125, 321.065, 443.72125 | 124.4225, 315.76625, 436.65625 | m (b² + t²)/12, m (a² + t²)/12, m (a² + b²)/12 = 124.4225, 315.76625, 436.65625 |
| `total_mass` (t) | 0.02355 | 0.02355 | ρ a b t = 0.02355 |

Before, the centre was 15 mm off, Ixx 4.3 % and Izz 1.6 % too large. The frequencies and the effective masses of the modes are the same, bit for bit. `rotation_effective_mass` changes for such shells, because it is now about the right centre. In this free plate the modes hold all of Ixx and Iyy and 98.4 % of Izz: the mass matrix of a shell also has a drilling inertia, which is not part of the body.

## How it was verified

References: closed forms from J. L. Meriam and L. G. Kraige, *Engineering Mechanics: Dynamics* (app. B and table D/4), and the order of convergence from P. G. Ciarlet and P.-A. Raviart, *Comput. Methods Appl. Mech. Eng.* 1 (1972) 217–249. The method (RᵀMR of the element mass matrices) is in R. D. Cook et al., *Concepts and Applications of Finite Element Analysis*, 4th ed., ch. 11. No other program was used.

"Largest error" is the larger of the relative error of the mass and the error of the inertia tensor, relative to its largest component. The cases are the tests in `crates/solver/tests/mass.rs`, which check them to a tolerance. A copy of the tests that prints the values gave the numbers below.

| Case | Target | Measured | Largest error |
|---|---|---|---|
| Steel block 200 × 20 × 20 mm, 7.85 × 10⁻⁹ t/mm³ (hex8, hex20, tet4, tet10, wedge6) | 6.28 × 10⁻⁴ t; 0.0418667, 2.1142667, 2.1142667 t·mm² | the same | 2.3 × 10⁻¹⁵ |
| The block turned about two axes, 374 km from the origin | products −0.918233, −0.382597, −0.264875 t·mm² | the same | 8.4 × 10⁻¹⁰ (the coordinates are rounded to 6 × 10⁻¹¹ m there) |
| The block in two sections, 1 : 3 | the total equal to the block; 0.157 and 0.471 kg | the total is equal, bit for bit; the parts are the same | 8.9 × 10⁻¹⁶ (parts) |
| Hollow cylinder, axisymmetric, with and without twist | 4.735008 kg; 8.049514 × 10⁻³, 9.706767 × 10⁻³ kg·m² | the same | 3.6 × 10⁻¹⁵ |
| Hollow cylinder, 24 hex20 around | the same | 4.734962 kg | 1.6 × 10⁻⁵ |
| Cone of axisymmetric shells | 28.45386 kg, integral over the meridian | the same | 3.7 × 10⁻¹⁶ |
| Plate in plane stress and plane strain | 23.55 kg, cuboid of the thickness | the same | 3.7 × 10⁻¹⁵ |
| Shell plate, offsets 0, ±0.5 and 0.2, turned (quad4, tri3) | 23.55 kg, cuboid with its centre moved by the offset | the same | 2.2 × 10⁻¹⁵ |
| Frame of beams, Timoshenko and Euler–Bernoulli | 66.29012 kg, sum of the bars with the parallel axis theorem | the same | 4.2 × 10⁻¹⁶ |
| Rods (rod2, rod3), turned | 4.71 kg, slender bar | the same | 9.0 × 10⁻¹⁶ |

A ball, three mesh sizes (2, 4 and 8 elements along each block edge):

| Element | Mass missing | Order measured | Order expected |
|---|---|---|---|
| hex8 | 23.4 %, 6.51 %, 1.67 % | 1.96 | 2 |
| tet4 | 23.4 %, 6.51 %, 1.67 % | 1.96 | 2 |
| hex20 | 1.78 %, 0.118 %, 0.0075 % | 3.98 | 4 |
| tet10 | 0.70 %, 0.047 %, 0.0030 % | 3.97 | 4 |

Also tested:

- The mass, centre and inertia are equal to those of `solve.frequency` with the consistent and the lumped mass matrix, on a model that mixes a solid, a shell, a beam, rods and a point mass, and on a 2D model.
- The mass is equal to the `total_mass` of `solve.implicit_dynamic` for a solid bar, consistent and lumped.
- Every unit preset gives the same body. So does a unit per quantity (#1592), for example mass in g and length in cm, or mass in lb and inertia in g·cm²: the reply, its `units` and the bare numbers of `about` and `expected` follow it. A value with its own unit (`"0.628 kg"`) is read in that unit.
- A section on labels of a replaced mesh: the reply said `complete: true` before the last commit, and now names the set. After the set is defined again by geometry, the sum is complete.
- A bar with rods on one edge: the volume of the mesh beside the design was 25 % too large before the last commit, and is now equal.
- Elements without a density or a section are named and counted, and the reply says `complete: false`. A material in use cannot be deleted; when its section is gone too, its elements are named as elements without a section.
- An empty model is refused with a message that a mesh is missing. An element turned inside out is refused by its number. 16 bad parameter sets are refused and change nothing, and extreme numbers do not panic.
- `expected` just inside and just outside the tolerance.
- A design beside its mesh: a bar the mesh fills (difference below 10⁻⁹), a pin whose mesh is the square prism inside its circle (2/π − 1 = −36.3 %), and a body with no mesh.
- `model.check` names a material without a density when a step has gravity or a centrifugal load. It did so before; there is now a test.
- The same sum on any number of threads.

What ran, on Linux x86_64. The branch has the commits 485b34e, 5cbb489, de2fecf and bac4dc6 on `develop` 2b85632f74:

| What | Commit | Result |
|---|---|---|
| `cargo test -p fieldcraft-model -p fieldcraft-solver` | bac4dc6 | 789 passed, 0 failed |
| `cargo test -p fieldcraft-engine` | bac4dc6 | 1055 passed, 0 failed |
| `cargo test -p fieldcraft-ui-egui` | bac4dc6 | 868 passed, 0 failed (see the note) |
| 12 oracle cases with modes, harmonic, random or implicit dynamic steps (`oracle --case … --no-write`, dev profile) | bac4dc6 | 60 values pass and match their fixtures |
| `cargo fmt --all --check`, Clippy with `-D warnings --all-targets` for the four crates, `cargo xtask layers`, `unit-factors`, `assets`, `libm` | bac4dc6 | no findings |
| `docs/features.md` against `fieldcraft-cli features` | bac4dc6 | up to date |
| `cargo check --all-targets` of the solver, the engine and the UI | 485b34e, 5cbb489 and de2fecf, each | builds |

The heavy tests ran before the rebase, on `develop` f1ce2d8e35, and not again after it:

| What | Commit | Result |
|---|---|---|
| Heavy tests of the model and the solver (`cargo xtask test --heavy`) | 5d704f1 (now 485b34e), before a last change to the principal axes, which only `model.mass` uses | all passed. Two binaries ran out of memory next to a build and passed when run again alone |
| Heavy tests of the engine and the UI, without the `nightly_` and `known_failure_` ones | e12e110 and e472c48 (now 5cbb489 and de2fecf) | 24 and 2 passed, in the dev profile |

The two example scripts give the same numbers on bac4dc6 as before the rebase, bit for bit. The first reply has one more key, `stale_sets`. The picture and the "After" values above are from e472c48.

Not run: the rest of the oracle, the wasm build, the nightly tests, macOS and Windows.

Note: in a debug build on f1ce2d8e35 `fields::tests::a_pictured_rows_label_is_described_by_its_help` fails. This change does not touch that file. The test drops egui's frame output, and a `debug_assert!` in egui's `epaint` does not allow that. CI builds without debug assertions and does not see it. The UI tests above ran with the assertions of `epaint` off, as in CI.

Limits:

- Explicit dynamics keeps its own mass sum (`crates/explicit/src/integrate.rs`). It is another solver crate, so sharing the calculation would change the layer rules. That is a separate change.
- Rods, beams and point masses in an axisymmetric model are refused, as in the solvers.
- With a design open, the mass of a body of the design is its volume times the density in the model. This checks the mesh, not the density.
- The drilling inertia of a shell (about its normal) only keeps the mass matrix positive definite. It is not counted, so Izz of a flat plate without an offset is now 0.4 % smaller than before for the plate above, and equal to the closed form.

## Checklist
- [ ] The issue was assigned to me before I started (see CONTRIBUTING.md)
- [x] `cargo fmt --all`, `cargo clippy -p <crates I touched> --all-targets -- -D warnings` and their tests pass
- [x] Before/after pictures for any visible change (after only: the command is new)
- [ ] A change to `crates/gpu` or `crates/lbm-gpu`: the real GPU it ran on is named above (no change there)
- [x] No code, text or data from GPL-family projects or commercial CAE products

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx3HR4r4eJ1uKeaS1U6
