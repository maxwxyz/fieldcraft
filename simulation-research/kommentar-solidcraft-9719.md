### Where SolidCraft ends and FieldCraft begins, and how an elastic part could come later

The first version leaves flexible bodies and FEA coupling out, which I think is right. Since rigid runs, reactions and `motion.load_case` now exist and FieldCraft is working on both ends of the exchange, here is a proposal for the line between the two apps. It adds nothing to the current steps.

| Question | App | Why |
|---|---|---|
| How does the assembly move, which torque does the drive need, which force does a pin carry? | SolidCraft | Joints, masses and drives live in the design |
| Where does the mechanism settle under load, and does it hold? | SolidCraft | Same equations without time |
| Joint limits, joint friction, simple contact of stiff parts | SolidCraft | Part of the movement |
| Does the pin, arm or weld survive this force? | FieldCraft | Needs a mesh and materials |
| Contact pressure, plastic deformation, impact of a deforming part | FieldCraft | Needs local deformation, see also #10040 |
| Hinges and sliders inside a finite element model | FieldCraft | As connections in a mesh, not as a mechanism simulation |
| Vibration of an elastic part inside a moving mechanism | both | FieldCraft reduces the part once, SolidCraft simulates with it |

```mermaid
flowchart LR
  A[SolidCraft: assembly, joints, drives] --> B[Rigid run: movement and reactions]
  B -->|load case per part| C[FieldCraft: stress, fatigue, checks]
  C -.->|later: reduced elastic part| B
```

**First direction, in progress.** `motion.load_case` writes the loads of one part. tangency-labs/fieldcraft#1651 with tangency-labs/fieldcraft#1696 reads them.

**Second direction, later.** tangency-labs/fieldcraft#1725 plans to reduce a meshed part to a small stiffness and mass matrix at its interfaces. For this RFC that suggests three small preparations, none of them urgent:

1. **Stable interface names.** The load case, the joint and the reduced part should name the same interface with the same origin and axes.
2. **A body type that is not fully rigid.** The state per body is position, orientation and velocity today. An elastic body adds a short list of deformation coordinates. If the solver core allows a body to bring its own coordinates and mass matrix, this fits in later without a rewrite.
3. **An implicit integrator first.** Elastic parts add high frequencies. Explicit steps would become very small. The RFC already lists an implicit scheme as a later step, and it is a precondition here.

**When is a rigid run good enough?** A useful rule for the reply of `motion.load_case` or for the manual: the rigid result is meaningful when the lowest natural frequency of the held part is well above the frequencies in the load. FieldCraft can compute that frequency, SolidCraft can show the highest relevant frequency of the run. The factor between them should be stated with its source and not be hidden in the software.

**Checks for the second direction, when it comes**

- A very stiff elastic part gives the rigid result.
- A pendulum with an elastic rod: frequency and tip movement against beam theory for small swings.
- A turning beam that is brought to speed smoothly: mean shape against the static solution under the same centrifugal load.
- Total mass, centre of gravity and inertia of the reduced part equal those of the design's part within the mesh error.

**Question:** do you agree with this line, especially that friction in joints and simple contact between stiff parts stay on the SolidCraft side? Then both projects can point to it when requests arrive.

References for the later part: R. R. Craig Jr. and M. C. C. Bampton, *AIAA Journal* 6(7) (1968) 1313-1319, https://doi.org/10.2514/3.4741. M. Ellenbroek and J. Schilder, *Multibody System Dynamics* 43 (2018) 193-208, open access, https://doi.org/10.1007/s11044-017-9606-3.
