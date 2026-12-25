interaction.connector: joints whose axes turn with the parts in large-displacement steps

### Current behaviour

Tested with the v0.11.0 release CLI on Linux x86_64. Code references are `develop` at f1ce2d8.

Hinges, sliders and the other connectors use small-rotation rules in every step. A nonlinear step with `nonlinear_geometry` accepts them and warns: `connector … use linear small-rotation kinematics and stiffness in this nonlinear step` ([`crates/solver/src/nonlinear.rs:1575-1583`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/solver/src/nonlinear.rs#L1575-L1583)).

The warning is right. The result can be completely wrong:

1. Two reference points A and B at the same place, joined by a slider along the global x axis.
2. A is turned by 90° about y. A real guide then points along z.
3. B is pulled with 100 N along x and held by two springs of 10 N/mm to ground, along x and z.

| | Movement of B in x | Force the guide takes in x |
|---|---:|---:|
| FieldCraft v0.11.0 | 10.000 mm | 0 N |
| Turned guide (correct) | **0 mm** | **100 N** |

The guide keeps sliding along its original direction although it was turned.

<details>
<summary>Script for the turned guide</summary>

Save as `case.json` and run `fieldcraft-cli run case.json --results`.

```json
[
  {"command": "model.units", "params": {"system": "mm-t-s-N-MPa"}},
  {"command": "mesh.block", "params": {"body": "Bar", "kind": "hex8", "corners": [[0, 0, 0], [200.0, 0, 0], [200.0, 20.0, 0], [0, 20.0, 0], [0, 0, 20.0], [200.0, 0, 20.0], [200.0, 20.0, 20.0], [0, 20.0, 20.0]], "divisions": [10, 2, 2], "faces": {"6": "root", "4": "tip"}}},
  {"command": "model.set.create", "params": {"name": "all", "geometry": [{"body": "Bar"}]}},
  {"command": "model.set.create", "params": {"name": "root", "geometry": [{"body": "Bar", "face": "root"}]}},
  {"command": "model.material.create", "params": {"name": "Steel", "density": 7.85e-09, "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}},
  {"command": "model.section.create", "params": {"name": "S", "set": "all", "material": "Steel", "kind": {"type": "solid"}}},
  {"command": "model.boundary_condition.create", "params": {"name": "clamp", "type": "fixed", "target": {"set": "root"}}},
  {"command": "model.reference_point.create", "params": {"name": "A", "xyz": [0, 100, 0]}},
  {"command": "model.reference_point.create", "params": {"name": "B", "xyz": [0, 100, 0]}},
  {"command": "model.connector.create", "params": {"name": "Guide", "kind": "slider", "first": {"reference_point": "A"}, "second": {"reference_point": "B"}, "axis": [1, 0, 0], "axis2": [0, 1, 0]}},
  {"command": "model.spring.create", "params": {"name": "kx", "type": "spring", "stiffness": 10, "first": {"reference_point": "B"}, "direction": {"dof": 1}}},
  {"command": "model.spring.create", "params": {"name": "kz", "type": "spring", "stiffness": 10, "first": {"reference_point": "B"}, "direction": {"dof": 3}}},
  {"command": "model.boundary_condition.create", "params": {"name": "turn", "type": "displacement", "target": {"reference_point": "A"}, "values": [0, 0, 0, 0, -1.5707963267948966, 0]}},
  {"command": "model.load.create", "params": {"name": "P", "type": "force", "target": {"reference_point": "B"}, "vector": [100, 0, 0]}},
  {"command": "model.step.create", "params": {"name": "T", "procedure": {"type": "nonlinear_static", "nonlinear_geometry": true}, "boundary_conditions": ["clamp", "turn"], "loads": ["P"]}},
  {"command": "solve.nonlinear", "params": {"step": "T"}}
]
```

</details>

A hinge about a fixed axis at one point works. I turned a bar by 90° about a grounded hinge and got the exact end position (200 mm lever, displacement −200 and 200 mm, stress below 1e-8 MPa). That part uses the finite-rotation couplings that were added for kinematic couplings ([`docs/manual/structural/constraints-and-connectors.md:120-141`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/docs/manual/structural/constraints-and-connectors.md?plain=1#L120-L141)).

### What you need and why

Flexible hinges, clamps, folding brackets, lever systems and suspension arms, where a deforming part is held by real joints and turns by more than a few degrees. A load case from a mechanism simulation avoids this for stiff parts (#1651). It does not help when the deformation itself changes the mechanism.

### Expected behaviour

- In steps with `nonlinear_geometry`, each connector carries its own axes with the first body: the joint axis at any moment is e(t) = Q₁ e(0), where Q₁ is the rotation of the first end.
- Constraints compare the current positions and axes of both ends. A hinge keeps the points together and the two axes parallel. A slider allows movement along the turned axis only.
- Rotations are combined as rotations, as the existing couplings do, not as added vectors.
- Springs and dampers in a connector act along the turned axes. The hinge angle counts beyond 180°, so a spring with several turns works.
- Small-rotation steps stay as they are. The warning disappears for the joints that support the new form. A joint type without it is refused in such a step, or keeps the warning, whichever the maintainers prefer.
- Results per connector: force and moment in the joint's own axes, sliding distance and angle.

A good order is hinge, slider and spherical joint first, then cylindrical, planar and bushing.

### Checks

- The slider above: 0 mm and 100 N. The same for guide directions along x, y, z and a skew axis.
- Crank and slider with crank r and rod l (stiff bars): x = r cos θ + √(l² − r² sin² θ) for a full turn.
- Spherical joint: two rotations about different axes in both orders give the two different exact end positions.
- Turning the whole model by any rotation turns the result and changes nothing else.
- Very small rotation: same result as the linear joint to 1e-8 relative.
- Quadratic convergence of the Newton iteration near the solution, as evidence for a consistent tangent.
- Moment balance of the joint in the deformed position.

### Dependencies

- Uses the rotation update of the kinematic couplings in nonlinear steps.
- #1721 brings finite-rotation couplings to the explicit solver. Joints there would be a follow-up.
- #1645 (stops) and #1731 (curves) should act on the same relative motion, so this should be agreed with both before they add nonlinear behaviour.
- Overview: #NEW-00.

### Limits

Joints as connections inside a finite element model. Drives, controllers, joint friction and long motion studies with stiff bodies belong to SolidCraft's mechanism simulation (tangency-labs/solidcraft#9719).

### Pictures

None yet. A useful one is the turned guide with the movement today and the correct movement.

### References

- J. C. Simo, L. Vu-Quoc, "A three-dimensional finite-strain rod model. Part II: Computational aspects", *Computer Methods in Applied Mechanics and Engineering* 58 (1986) 79-116 (finite rotations, already used in the manual).
- M. Géradin, A. Cardona, *Flexible Multibody Dynamics: A Finite Element Approach*, Wiley, 2001 (joints between flexible bodies).
