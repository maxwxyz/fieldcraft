### One named coordinate system for materials, results and supports

A suggestion before the first PR here is written. Three pieces of work need the same thing, a rectangular or cylindrical system placed in the model:

| Work | What it needs |
|---|---|
| Material orientations and ply angles (this issue) | axes per element |
| Displacements in a general local frame (M7 in the roadmap, #980) | axes per node for constraints |
| Stresses and displacements in local axes (#NEW-03) | axes per node for output |

If each defines its own frame, a user has to enter the same bore axis three times, and a design change moves only some of them.

Proposal: one model definition, created with `model.coordinate_system.create`, of type `rectangular` or `cylindrical`, given by origin and axes or taken from a face of the design. Orientations, supports and results refer to it by name. The projection onto the shell surface and the ply angles stay with this issue.

Details that all three share and that should be decided once:

- which axis is 1, 2, 3 in a cylindrical system (r, θ, z),
- what happens at a node on the axis, where r and θ do not exist. The cylindrical support on `develop` already handles this for constraints ([`crates/model/src/bcs.rs:546`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/model/src/bcs.rs#L546)).
- whether the axes follow the part in large-rotation steps,
- that a system taken from a face follows that face after a design change.

**Check that covers all three:** a thick tube with an orthotropic material whose 1-axis is radial, held by a cylindrical support, with the result read in the same system. Turning the whole model by any rotation must not change the r, θ, z values.

It can be a small first PR of its own, so neither this issue nor #NEW-03 has to wait for the other.
