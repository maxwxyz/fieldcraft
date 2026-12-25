### What a mechanism simulation would need from the exported file

The export in this first version could later let SolidCraft simulate a mechanism with an elastic part (tangency-labs/solidcraft#9719 names flexible bodies as out of scope for its first version). Most of it is already in your scope. A few additions to the JSON would make the file usable for that without a format change later.

**Useful in the first version**

| Content | Why |
|---|---|
| Per interface: name, origin, three axes, order and unit of its degrees of freedom | The receiver must attach a joint to it. The same names and origins as in `motion.load_case` would match both directions. |
| Mass, centre of gravity and inertia of the full mesh | The receiver can compare them with the design before it runs. |
| Unit system, sign convention, FieldCraft version, model revision, mesh size | To notice that a file is older than the part. |
| Highest kept fixed-interface frequency | Tells the receiver up to which frequency the part is meaningful. |
| `damping: none` as an explicit statement | The first version excludes damping. A receiver should not have to guess. |

**A simple integrity check that both sides can run.** Let R be the 6 rigid movements written at the interface degrees of freedom, with zeros for the modes. For interfaces with rotations (reference points):

- K_red R = 0, up to round-off relative to K_red,
- Rᵀ M_red R = the 6 × 6 rigid mass matrix of the part: total mass, first moments and inertia.

Both hold for Craig-Bampton with any number of modes, also zero, because the static constraint modes contain rigid movement exactly. This would be a strong test in the oracle case as well, and it finds wrong units, axes or signs in one step. It needs a part without supports, which your free-free case already covers.

**Better as a second step**

- Stress recovery: for chosen node sets, the stress per unit interface movement and per mode. The receiver returns the reduced coordinates over time and FieldCraft computes σ(t) as a weighted sum of tensors. The same summing is needed in #1651 and #NEW-01.
- Coupling between large rotation and deformation. Ellenbroek and Schilder (2018, open access) show a formulation for exactly this kind of basis that uses the interface coordinates directly. So interface modes plus fixed-interface modes are a good basis for the receiver.
- Damping and spin (#NEW-12).

**Limits worth writing into the file's description:** linear material, small deformation relative to a frame that moves with the part, fixed loaded faces, no contact inside the part.

I have not run this. The proposal is based on the issue text and the two papers.

- R. R. Craig Jr., M. C. C. Bampton, "Coupling of Substructures for Dynamic Analyses", *AIAA Journal* 6(7) (1968) 1313-1319, https://doi.org/10.2514/3.4741
- M. Ellenbroek, J. Schilder, "On the use of absolute interface coordinates in the floating frame of reference formulation for flexible multibody dynamics", *Multibody System Dynamics* 43 (2018) 193-208, https://doi.org/10.1007/s11044-017-9606-3
