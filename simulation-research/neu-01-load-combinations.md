results, solver: combine linear load cases with factors, and solve many loads with one factorisation

### Current behaviour

Tested with the v0.11.0 release CLI on Linux x86_64. Code references are `develop` at f1ce2d8.

FieldCraft solves every load case as its own step. There is no command that adds solved steps with factors, and `results.combine` is unknown. #1670 adds an envelope over steps. An envelope answers "which single step is worst". It does not answer "what happens when dead weight, pressure and a side load act together with their factors".

An envelope can be on the unsafe side. I loaded a 200 × 20 × 20 mm steel bar (hex8, 20 × 4 × 4 elements, one end fixed) with 1000 N along its axis in one step and 100 N across it in another. At one corner the von Mises stress is:

| Result | von Mises |
|---|---:|
| Axial step alone | 2.500 MPa |
| Side load alone | 9.925 MPa |
| Envelope of the two steps | 9.925 MPa |
| Both loads in one step, solved directly | **12.418 MPa** |

The sum of the two stress tensors equals the direct solution to 1e-13 MPa, as linear theory says. At two other points the combined value was smaller than the envelope (7.435 and 4.132 MPa), because the stresses partly cancel.

<details>
<summary>Script for the bar</summary>

Save as `case.json` and run `fieldcraft-cli run case.json --results`.

```json
[
  {"command": "model.units", "params": {"system": "mm-t-s-N-MPa"}},
  {"command": "mesh.block", "params": {"body": "Bar", "kind": "hex8", "corners": [[0, 0, 0], [200.0, 0, 0], [200.0, 20.0, 0], [0, 20.0, 0], [0, 0, 20.0], [200.0, 0, 20.0], [200.0, 20.0, 20.0], [0, 20.0, 20.0]], "divisions": [20, 4, 4], "faces": {"6": "root", "4": "tip"}}},
  {"command": "model.set.create", "params": {"name": "all", "geometry": [{"body": "Bar"}]}},
  {"command": "model.set.create", "params": {"name": "root", "geometry": [{"body": "Bar", "face": "root"}]}},
  {"command": "model.set.create", "params": {"name": "tip", "geometry": [{"body": "Bar", "face": "tip"}]}},
  {"command": "model.material.create", "params": {"name": "Steel", "density": 7.85e-09, "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}},
  {"command": "model.section.create", "params": {"name": "S", "set": "all", "material": "Steel", "kind": {"type": "solid"}}},
  {"command": "model.boundary_condition.create", "params": {"name": "clamp", "type": "fixed", "target": {"set": "root"}}},
  {"command": "model.load.create", "params": {"name": "L0", "type": "force", "target": {"set": "tip"}, "vector": [1000, 0, 0]}},
  {"command": "model.step.create", "params": {"name": "S0", "procedure": {"type": "static"}, "boundary_conditions": ["clamp"], "loads": ["L0"]}},
  {"command": "model.load.create", "params": {"name": "L1", "type": "force", "target": {"set": "tip"}, "vector": [0, 100, 0]}},
  {"command": "model.step.create", "params": {"name": "S1", "procedure": {"type": "static"}, "boundary_conditions": ["clamp"], "loads": ["L1"]}},
  {"command": "model.step.create", "params": {"name": "Both", "procedure": {"type": "static"}, "boundary_conditions": ["clamp"], "loads": ["L0", "L1"]}},
  {"command": "solve.run", "params": {}},
  {"command": "solve.probe", "params": {"step": "S0", "at": [[50, 0, 0], [50, 20, 20], [100, 20, 0]]}},
  {"command": "solve.probe", "params": {"step": "S1", "at": [[50, 0, 0], [50, 20, 20], [100, 20, 0]]}},
  {"command": "solve.probe", "params": {"step": "Both", "at": [[50, 0, 0], [50, 20, 20], [100, 20, 0]]}}
]
```

</details>

The second cost is time. Each static step is assembled and factorised again ([`crates/solver/src/analysis.rs:624-690`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/solver/src/analysis.rs#L624-L690)), also when mesh, material and supports are the same. On 23,409 nodes one step took 4.7 s and six steps with the same support took 24.1 s.

### What you need and why

Most parts see several loads: weight, pressure, a bolt load, a side load, each with its own factor and sometimes with both signs. Ten basic loads and thirty combinations are normal. Today that is thirty solves, or a sum made by hand outside FieldCraft.

### Expected behaviour

Two parts that can land one after the other.

**1. Combinations as named definitions**

```json
{"command": "model.combination.create", "params": {"name": "Lift, side wind",
  "terms": [{"step": "Weight", "factor": 1.35}, {"step": "Wind", "factor": -1.5}],
  "note": "factors from the project's load list"}}
```

- `results.contour`, `solve.probe`, `results.reactions`, `results.linearize`, the envelope and the exports accept a combination's name where they accept a step.
- Displacements, reactions and stress **tensors** are added. Von Mises, principal stresses and safety factors are computed from the summed tensor. Scalars are never added.
- A combination is computed when it is asked for. The model file keeps its terms, not a second copy of the results.
- It is stale as soon as one of its steps is stale.

It is refused, naming the reason, when a term is not a linear static result, when the steps hold different degrees of freedom, or when they come from different meshes. A step with an initial stress or a thermal strain needs care: a constant part must not be multiplied by a load factor without the user seeing it. The first version can refuse such steps.

**2. One factorisation for many loads**

`solve.run` groups linear static steps that share mesh, materials, sections and held degrees of freedom, factorises once and solves one right-hand side per step. The results must stay the same bit for bit as separate solves.

### Checks

- The bar above: combination against direct solution, stress and displacement to 1e-10 relative, von Mises 12.418 MPa.
- Cantilever with an axial force and two transverse forces against beam theory, with factors of both signs.
- Factor 1 on one step returns that step exactly. Factor 0 on all steps returns zero, not "no result".
- Equilibrium: combined reactions balance the combined loads.
- Steps with different supports, contact, or a nonlinear procedure are refused and leave the model unchanged.
- Six grouped steps give the same bytes as six single solves, for 1, 2 and 7 threads.

### Dependencies

- Works with the envelope of #1670 and the step difference of #1738, needs neither.
- #1723 combines steps over time for fatigue. Both should share the compatibility check for steps.
- Requirements per load case: #NEW-05.
- Overview: #NEW-00.

### Limits

Linear static steps only. No automatic generation of combinations from a design code, and no factors shipped with FieldCraft. Users enter them with their source.

### Pictures

None yet. A useful one is the bar with both steps, the envelope and the combination side by side.

### References

- S. P. Timoshenko, J. N. Goodier, *Theory of Elasticity*, 3rd ed., McGraw-Hill, 1970 (principle of superposition).
- R. D. Cook, D. S. Malkus, M. E. Plesha, R. J. Witt, *Concepts and Applications of Finite Element Analysis*, 4th ed., Wiley, 2002 (several load vectors on one factorised stiffness matrix).
