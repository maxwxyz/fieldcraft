model.mass: mass, centre of gravity and inertia of the model before solving, compared with the design

### Current behaviour

Tested with the v0.11.0 release CLI on Linux x86_64. Code references are `develop` at f1ce2d8.

`model.info` counts nodes, elements and definitions but does not give a mass, and neither does the reply of `solve.static`. The only place I found is the reply of `solve.frequency`: total mass, centre of mass and the diagonal of the inertia tensor ([`crates/solver/src/analysis.rs:205-215`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/solver/src/analysis.rs#L205-L215)). So a user has to create and solve a frequency step to learn whether the density is right.

That reply is correct. For a 200 × 20 × 20 mm steel bar it gives 6.28e-4 t, centre (100, 10, 10) mm and inertia (0.04187, 2.11427, 2.11427) t·mm², which matches the formulas for a block.

### What you need and why

A wrong density unit, a missing part, a wall thickness entered twice or a hole filled by simplification are common mistakes. All of them change the mass, and all of them give a clean looking stress plot. Comparing the mass and the centre of gravity of the model with the design finds them in seconds. It matters most when weight, acceleration, rotation, vibration or a load case from a moving mechanism acts on the part.

### Expected behaviour

A read-only command that needs a mesh, sections and densities, but no step and no solve:

```json
{"command": "model.mass", "params": {"by": "section", "about": [0, 0, 0],
  "expected": {"mass": "0.63 kg", "tolerance": 0.01}}}
```

- Total mass, centre of gravity, the full inertia tensor about the centre and about `about`, and principal values with axes.
- The same per section, body or part instance. Point masses are listed on their own.
- Shells, beams and trusses count with their thickness or profile, including offsets.
- Elements without a density are named and counted. The total is then marked incomplete.
- With an open design: the design's own volume, mass and centre beside the mesh values, per body, with the difference. Straight-sided elements cut the corners of round faces, so the volume difference also shows how coarse the mesh is.
- With `expected`: the reply says whether the values agree within the tolerance.

`model.check` could then report "no density although a step has gravity" and "mass differs from the design by more than x %". The app can show the mass in the model overview.

### Checks

- Block, hollow cylinder and sphere against closed forms, all three axes and one turned position (products of inertia are then not zero).
- A block split into two sections gives the same total as one block (parallel axis theorem).
- Shell plate and beam frame against closed forms, with an offset section.
- A sphere meshed three times finer: the volume error falls at the rate expected for straight and for curved elements.
- Total mass equal to the one `solve.frequency` reports, for consistent and lumped mass.
- Results the same for every unit preset after conversion.

### Dependencies

- #1676 creates materials and sections from the design. This command is the check for it.
- #1696 works out mass properties for load cases by unit loads. It could use this function instead.
- Overview: #NEW-00.

### Limits

Structural mass only. Fluid and electromagnetic domains are not counted. No automatic correction of the density.

### Pictures

None yet. A useful one is the model overview with mass and centre of gravity, and the centre drawn in the view.

### References

- J. L. Meriam, L. G. Kraige, *Engineering Mechanics: Dynamics*, Wiley (mass moments and products of inertia, parallel axis theorem).
- R. D. Cook, D. S. Malkus, M. E. Plesha, R. J. Witt, *Concepts and Applications of Finite Element Analysis*, 4th ed., Wiley, 2002 (consistent and lumped mass, model checks).
