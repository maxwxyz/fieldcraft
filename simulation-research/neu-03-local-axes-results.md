results: stresses and displacements in cylindrical and local axes, from named coordinate systems

### Current behaviour

Tested with the v0.11.0 release CLI on Linux x86_64. Code references are `develop` at f1ce2d8.

Stress components are available along the global axes only ([`crates/engine/src/results.rs:532`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/engine/src/results.rs#L532)). `results.contour` refuses `stress_rr`. Principal stresses are given as values without their directions.

I solved a tube with 20 mm inner and 40 mm outer radius under 10 MPa inner pressure (hex20). The hoop stress at the bore is 16.667 MPa everywhere (Lamé).

| Point on the bore | stress_xx | stress_yy | stress_xy | Hoop stress |
|---|---:|---:|---:|---:|
| at 0° | −9.993 MPa | 16.672 MPa | −0.003 MPa | 16.672 MPa, read from yy |
| at 45° | 3.339 MPa | 3.339 MPa | −13.333 MPa | 16.672 MPa, only by hand |

The solution is right. The number an engineer needs is not there as a stress component except at 0° and 90°. In this simple tube the largest principal stress happens to equal the hoop stress. That no longer holds with torsion, bending or a high axial stress, and the reply does not say which direction a principal stress has. The same holds for a bore that is not parallel to a global axis, a sloped weld or an inclined plate.

<details>
<summary>Script for the tube</summary>

Save as `case.json` and run `fieldcraft-cli run case.json --results`.

```json
[
  {"command": "model.units", "params": {"system": "mm-t-s-N-MPa"}},
  {"command": "mesh.block", "params": {"body": "Tube", "kind": "hex20", "corners": [[20.0, 0, 0], [40.0, 0, 0], [0, 40.0, 0], [0, 20.0, 0], [20.0, 0, 10], [40.0, 0, 10], [0, 40.0, 10], [0, 20.0, 10]], "divisions": [12, 16, 1], "edges": [{"corners": [2, 3], "arc": {"center": [0, 0, 0]}}, {"corners": [1, 4], "arc": {"center": [0, 0, 0]}}, {"corners": [6, 7], "arc": {"center": [0, 0, 10]}}, {"corners": [5, 8], "arc": {"center": [0, 0, 10]}}], "faces": {"1": "bot", "2": "top", "3": "y0", "5": "x0", "6": "bore"}}},
  {"command": "model.set.create", "params": {"name": "all", "geometry": [{"body": "Tube"}]}},
  {"command": "model.set.create", "params": {"name": "bot", "geometry": [{"body": "Tube", "face": "bot"}]}},
  {"command": "model.set.create", "params": {"name": "top", "geometry": [{"body": "Tube", "face": "top"}]}},
  {"command": "model.set.create", "params": {"name": "y0", "geometry": [{"body": "Tube", "face": "y0"}]}},
  {"command": "model.set.create", "params": {"name": "x0", "geometry": [{"body": "Tube", "face": "x0"}]}},
  {"command": "model.set.create", "params": {"name": "bore", "geometry": [{"body": "Tube", "face": "bore"}]}},
  {"command": "model.material.create", "params": {"name": "Steel", "density": 7.85e-09, "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}},
  {"command": "model.section.create", "params": {"name": "S", "set": "all", "material": "Steel", "kind": {"type": "solid"}}},
  {"command": "model.boundary_condition.create", "params": {"name": "bbot", "type": "symmetry", "target": {"set": "bot"}, "plane": "z"}},
  {"command": "model.boundary_condition.create", "params": {"name": "btop", "type": "symmetry", "target": {"set": "top"}, "plane": "z"}},
  {"command": "model.boundary_condition.create", "params": {"name": "by0", "type": "symmetry", "target": {"set": "y0"}, "plane": "y"}},
  {"command": "model.boundary_condition.create", "params": {"name": "bx0", "type": "symmetry", "target": {"set": "x0"}, "plane": "x"}},
  {"command": "model.load.create", "params": {"name": "P", "type": "pressure", "set": "bore", "magnitude": 10.0}},
  {"command": "model.step.create", "params": {"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["bbot", "btop", "by0", "bx0"], "loads": ["P"]}},
  {"command": "solve.static", "params": {"step": "Load"}},
  {"command": "solve.probe", "params": {"step": "Load", "at": [[20.0, 0, 0], [14.14213562373095, 14.14213562373095, 0]]}}
]
```

</details>

### What you need and why

Hoop, radial and axial stress for tubes, bearing seats, press fits and flanges. Normal and shear stress in the plane of a weld or a glued joint. Radial displacement of a bore. Stress along the print direction or the fibre direction of a part. Strain gauges, which are always glued in a local direction.

### Expected behaviour

**1. Named coordinate systems in the model**

```json
{"command": "model.coordinate_system.create", "params": {"name": "Bore", "type": "cylindrical",
  "face": {"body": "Hub", "face": "bore"}, "zero": [1, 0, 0]}}
```

- Types `rectangular` and `cylindrical`. Given by origin and axes, or taken from a cylindrical or flat face so that it follows a design change.
- Saved with the model, shown in the browser, drawn as a small triad.

**2. Results in these axes**

- `results.contour`, `solve.probe`, `results.path`, the envelope and the exports accept `"axes": "Bore"`.
- The fields keep their names by axis number and are labelled with the letters of the system: r, θ, z. Suggested names are `stress_rr`, `stress_tt`, `stress_zz`, `stress_rt`, `stress_rz`, `stress_tz`, `displacement_r`, `displacement_t`.
- The stored tensor is rotated at the node: σ' = R σ Rᵀ. Averaging between elements happens first, in global axes. The other order would mix components of different directions.
- On the axis itself, radial and hoop directions do not exist. Such nodes get no value and the reply counts them.
- Principal stresses also give their directions in `solve.probe`.

### Checks

- The tube above: σ_θ = 16.667 MPa and σ_r = −10 MPa at the bore for all angles, within the mesh error seen at 0°.
- The same tube turned by an arbitrary rotation gives the same r, θ, z values to 1e-10 relative.
- Von Mises and principal values are the same in every coordinate system.
- A uniform stress state in a turned rectangular system against Mohr's circle.
- A system taken from a face still fits after the design changed the bore's position.
- A cylinder with zero-length axis, a missing face or a non-cylindrical face is refused.

### Dependencies

- The cylindrical support already works out radial, axial and tangential directions per node ([`crates/model/src/bcs.rs:546`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/model/src/bcs.rs#L546)), including the case of a node on the axis. The same rule should be used here.
- Displacements in a general local frame are planned in M7 (ROADMAP, #980), and #887 needs rectangular and cylindrical frames for material orientations. One shared definition avoids three different ones. Please agree on it with #887 before code is written.
- Used by #NEW-07 (stress across a weld) and #NEW-08 (strain gauges).
- Overview: #NEW-00.

### Limits

Solids, 2D sections and shells for stresses, all elements for displacements. No spherical system in the first version. No curved systems that follow a shell's surface.

### Pictures

None yet. A useful one is the tube coloured by `stress_xx` beside the same tube coloured by hoop stress: the first shows a false pattern, the second is uniform around the bore.

### References

- S. P. Timoshenko, J. N. Goodier, *Theory of Elasticity*, 3rd ed., McGraw-Hill, 1970 (stress transformation, thick cylinder).
- A. P. Boresi, R. J. Schmidt, *Advanced Mechanics of Materials*, 6th ed., Wiley, 2003 (transformation of stress).
