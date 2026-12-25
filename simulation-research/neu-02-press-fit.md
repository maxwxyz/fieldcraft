interaction.contact: press fits, an interference that is applied as a load instead of being removed

### Current behaviour

Tested with the v0.11.0 release CLI on Linux x86_64. Code references are `develop` at f1ce2d8.

A contact has two choices for surfaces that overlap at the start: `adjust` (take the overlap out of the gap, no stress) and `refuse` ([`crates/model/src/contact.rs:140`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/model/src/contact.rs#L140)). A press fit is exactly this overlap, and there is no way to say that it is wanted.

I modelled a hollow shaft in a hub, axisymmetric, 10 mm long and held against axial movement: shaft radii 10 to 30 mm, hub radii 30 to 60 mm, steel (210,000 MPa, 0.3), radial interference 0.03 mm.

| Setting | Result |
|---|---|
| `adjust` | contact pressure 0, no closed nodes, warning that the overclosure is taken out of the gap |
| `refuse` | error: `node 41 starts 3.0000e-5 inside the main surface` |
| Expected from theory | **79.12 MPa** contact pressure, 131.87 MPa hoop stress in the hub's bore |

The only way I found is an invented temperature. Heating the shaft by 60 K with 1e-5 1/K gives a free interference of 0.0234 mm. The contact force was 116,337 N and Lamé's formula gives 116,329 N. So the contact itself is already good enough, only the input is missing. The detour blocks real temperatures and adds a false axial stress to the shaft. `interaction.bond` in the grid solver holds two faces together, but it does not press them against each other either.

<details>
<summary>Script for the first row. Replace `adjust` by `refuse` for the second row.</summary>

Save as `case.json` and run `fieldcraft-cli run case.json --results`.

```json
[
  {"command": "model.units", "params": {"system": "mm-t-s-N-MPa"}},
  {"command": "mesh.block", "params": {"body": "Shaft", "kind": "quad4", "corners": [[10.0, 0, 0], [30.03, 0, 0], [30.03, 10.0, 0], [10.0, 10.0, 0]], "divisions": [40, 4], "edges": [{"corners": [1, 2], "name": "bot"}, {"corners": [2, 3], "name": "out"}, {"corners": [3, 4], "name": "top"}]}},
  {"command": "mesh.block", "params": {"body": "Hub", "kind": "quad4", "corners": [[30.0, 0, 0], [60.0, 0, 0], [60.0, 10.0, 0], [30.0, 10.0, 0]], "divisions": [50, 6], "edges": [{"corners": [1, 2], "name": "bot"}, {"corners": [4, 1], "name": "in"}, {"corners": [3, 4], "name": "top"}], "merge": 0}},
  {"command": "model.set.create", "params": {"name": "shaft", "geometry": [{"body": "Shaft", "face": "area"}]}},
  {"command": "model.set.create", "params": {"name": "hub", "geometry": [{"body": "Hub", "face": "area"}]}},
  {"command": "model.set.create", "params": {"name": "sout", "geometry": [{"body": "Shaft", "edge": "out"}]}},
  {"command": "model.set.create", "params": {"name": "hin", "geometry": [{"body": "Hub", "edge": "in"}]}},
  {"command": "model.set.create", "params": {"name": "flat", "geometry": [{"body": "Shaft", "edge": "bot"}, {"body": "Shaft", "edge": "top"}, {"body": "Hub", "edge": "bot"}, {"body": "Hub", "edge": "top"}]}},
  {"command": "model.material.create", "params": {"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}},
  {"command": "model.material.create", "params": {"name": "SteelT", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "thermal": {"expansion": 1e-05, "reference_temperature": 0}}},
  {"command": "model.section.create", "params": {"name": "S", "set": "shaft", "material": "Steel", "kind": {"type": "axisymmetric"}}},
  {"command": "model.section.create", "params": {"name": "H", "set": "hub", "material": "Steel", "kind": {"type": "axisymmetric"}}},
  {"command": "interaction.contact.pair", "params": {"name": "Fit", "main": "hin", "secondary": "sout", "initial_penetration": "adjust"}},
  {"command": "model.boundary_condition.create", "params": {"name": "Plane", "type": "displacement", "target": {"set": "flat"}, "values": [null, 0, null, null, null, null]}},
  {"command": "model.step.create", "params": {"name": "Press", "procedure": {"type": "nonlinear_static", "nonlinear_geometry": false, "max_iterations": 60}, "boundary_conditions": ["Plane"], "loads": []}},
  {"command": "solve.nonlinear", "params": {"step": "Press"}},
  {"command": "solve.probe", "params": {"step": "Press", "set": "hin"}}
]
```

</details>

### What you need and why

Bearings on shafts, bushings in arms, dowel pins, gears on hubs and shrunk rings all hold by interference. The questions are the pressure, the hoop stress in the hub, the torque the joint can carry and whether it opens under load. A fit has a smallest and a largest interference, so the same model is solved at least twice.

### Expected behaviour

A third choice on the contact:

```json
{"command": "interaction.contact.pair", "params": {"name": "Fit", "main": "hub_bore", "secondary": "shaft_seat",
  "friction": {"static": 0.15}, "initial_penetration": {"interference": 0.03}}}
```

- `{"interference": <length>}` sets the interference normal to the surface whatever the mesh shows. The mesh may be drawn at nominal size, which is what CAD usually gives.
- `{"interference": "mesh"}` uses the overlap of the mesh itself.
- `adjust` and `refuse` keep their meaning and stay as they are written today.

In the first nonlinear static step the interference grows from zero to its full value with the load factor, and later steps that continue from it keep it. The solver already holds a gap offset per contact node ([`crates/solver/src/contact.rs:966-1002`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/solver/src/contact.rs#L966-L1002)). For a mesh overlap, the offset that `adjust` writes would be reduced to zero over the step. For a given value, it would be driven to that value.

The reply lists the interference reached, contact force, largest pressure and closed area. The overlap check of #1516 and #1694 should then show such a pair as "declared interference" and not as a defect.

### Checks

- The case above, for both forms, against Lamé. For plane strain with inner radius a, joint radius b, outer radius c and radial interference δ:
  p = E' δ (b² − a²)(c² − b²) / (2 b³ (c² − a²)), E' = E / (1 − ν²).
- Stresses in shaft and hub along the radius against Lamé, with meshes that do not match at the joint.
- The same fit as a 3D quarter model.
- Interference 0 on touching surfaces gives the same result as today, bit for bit.
- Continue with a pull along the axis: the joint slips at 2 π b L μ p within the stated tolerance (long joint, uniform pressure).
- An interference larger than the elements beside the joint is refused with a clear message.

### Dependencies

None for the first version. A steady press fit under rotation is a good follow-up test with the existing centrifugal load.

### Limits

Implicit nonlinear static steps first. Explicit steps and the deck writers refuse the new setting by name until they support it. Assembly force and damage while pressing are not part of this. Tables of fits are not included, the user enters the interference.

**Question for the maintainers:** I suggest a property of the contact, because it belongs to the pair and not to one step. A named load with its own `load_paths` entry would allow several fits at different times. Which do you prefer?

Overview: #NEW-00.

### Pictures

None yet. A useful one is the hoop stress over the radius with the Lamé curve.

### References

- S. P. Timoshenko, J. N. Goodier, *Theory of Elasticity*, 3rd ed., McGraw-Hill, 1970 (thick cylinders and shrink fits, after Lamé).
- A. P. Boresi, R. J. Schmidt, *Advanced Mechanics of Materials*, 6th ed., Wiley, 2003 (thick-wall cylinders, composite cylinders).
