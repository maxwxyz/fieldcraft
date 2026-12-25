model.load: take pressure, wall shear and wall temperature from a solved fluid step onto a structure

### Current behaviour

Code references are `develop` at f1ce2d8. I checked the command list of the v0.11.0 release CLI and the project documentation. I did not run a flow case for this issue.

FieldCraft solves flow and structure, but in separate models that do not meet. `results.fluid.forces` gives the total force on a wall group for finite-volume steps, and `results.surface` colours a wall by pressure or temperature. A structural step cannot use these values. `model.initial_field.map` transfers temperature and stress between meshes, but only from heat transfer, coupled and static steps ([`crates/engine/src/cmd/initial.rs:1-40`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/engine/src/cmd/initial.rs#L1-L40)).

The roadmap plans full fluid-structure interaction in M13, where both sides influence each other in every time step.

### What you need and why

Many parts bend so little that the flow does not notice: covers, brackets in an air stream, duct walls, pump housings, heat sinks. There, one transfer in one direction is enough. Solve the flow, put its pressure and wall temperature on the part, solve the part. Today the user replaces the pressure field by one average value, which gives the right force at best and the wrong bending moment.

It is also a useful step before M13, because the transfer between two different meshes and its checks are needed there as well.

### Expected behaviour

```json
{"command": "model.load.from_fluid", "params": {"name": "Wind", "step": "Flow", "frame": "last",
  "walls": ["cover"], "set": "cover_outside", "quantities": ["pressure", "shear"], "tolerance": 0.5}}
```

- Source: a solved fluid step of this model or of another file, one frame, or the mean over a time range.
- Target: element faces of solids or shells.
- Pressure and wall shear become nodal forces by virtual work: the work of the transferred forces equals the work of the fluid traction for the same movement of the wall. This keeps total force and total moment.
- Wall temperature becomes the temperature of the surface in a heat transfer step, or wall heat flux becomes its heat load.
- The load is stored with the model as data, with the name of its source. It is stale when the fluid step changes.
- The user states which side is wet and the pressure on the dry side (gauge pressure 0 by default).

The reply always shows a balance:

| | Fluid side | Structure side | Difference |
|---|---|---|---|
| Force x, y, z | … | … | … |
| Moment x, y, z about a point | … | … | … |
| Area covered | … | … | … |

Faces without a fluid partner within the tolerance are listed and get no load. If the difference in force is larger than a limit, the command refuses.

### Checks

- Constant pressure on a closed body: net force and moment are zero.
- Pressure growing linearly with depth on a closed body: force equals ρ g V upwards and acts at the centre of volume.
- Two meshes that do not match, coarse on fine and fine on coarse: force and moment agree to the stated tolerance, and the difference falls with refinement.
- Constant shear on a flat plate and in a tube against area times shear.
- Plate under a uniform pressure from a fluid step gives the same deflection as the same plate under a `pressure` load.
- Wall temperature that varies linearly is transferred exactly.
- Missing walls, no overlap, an empty frame, a diverged fluid run: named refusal, model unchanged.

### Dependencies

- Builds on the element search of `model.initial_field.map`.
- Independent of the two-way coupling in M13.
- Overview: #NEW-00.

### Limits

One direction only, for small movement of the wall. Steady or averaged flow, or one chosen instant. The accuracy of wall shear is that of the fluid solver, which the known issues on drag and wall stress (#785, #787) describe. The reply should repeat the validity note of the fluid step.

**Question for the maintainers:** should the first version take lattice Boltzmann results, finite-volume results or both? I suggest finite volume first, because its walls are real mesh faces with pressure and shear. The lattice Boltzmann walls come from cells beside the surface.

### Pictures

None yet. A useful one is a cover with the fluid pressure on the left and the transferred load on the right, same scale.

### References

- C. Farhat, M. Lesoinne, P. Le Tallec, "Load and motion transfer algorithms for fluid/structure interaction problems with non-matching discrete interfaces", *Computer Methods in Applied Mechanics and Engineering* 157 (1998) 95-114.
- L. D. Landau, E. M. Lifshitz, *Fluid Mechanics*, 2nd ed., Pergamon, 1987 (stress on a wall, hydrostatics).
