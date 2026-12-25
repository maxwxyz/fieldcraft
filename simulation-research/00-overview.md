From a solved model to a decision: what is missing for everyday strength checks, and a suggested order (tracking)

I compared what FieldCraft can do with what common simulation tasks need, from preparing a part to signing off a result. The comparison used the v0.11.0 release CLI on Linux x86_64, `develop` at f1ce2d8, the roadmap and all open issues and pull requests up to 2026-12-25. I read the open pull requests but did not build them.

**Result in short.** Meshing, linear and nonlinear solving, verification and scripting are strong. Most missing solver features already have an issue or a pull request. The gaps without one are mostly at the end of the work: adding load cases, reading stresses in useful directions, checking the mass, storing limits, and turning forces into a check for a bolt or a weld.

This issue collects those gaps. It suggests an order inside the existing roadmap and does not replace it.

### New issues

| Order | Issue | What it gives a user | Size | Roadmap | Needs first |
|---:|---|---|---|---|---|
| 1 | #NEW-01 Load combinations with factors | Dead weight, pressure and side load together, without a new solve for each mix | small to medium | M9 | nothing |
| 2 | #NEW-02 Press fits | Pressure and hoop stress of a bearing seat or shrunk ring | small | M7 | nothing |
| 3 | #NEW-03 Results in cylindrical and local axes | Hoop stress of a tube at any angle | small | M9 | agreement with #887 on one coordinate system |
| 4 | #NEW-04 Mass check | Finds wrong density, missing parts and unit errors before solving | small | M9 | nothing |
| 5 | #NEW-05 Requirements and margins | "Requirement met or not" for every load case after each change | medium | M9 | better with 1 |
| 6 | #NEW-06 Bolt check | Does the bolt hold, does the joint open or slip | medium | M7, M9 | #1736 |
| 7 | #NEW-07 Weld fatigue | Load cycles at a weld toe, independent of the mesh | medium | M20 | 3 |
| 8 | #NEW-08 Comparison with tests | Strain gauges, measured points and mode shapes beside the solve | medium | M9 | 3 |
| 9 | #NEW-09 Temperature-dependent elasticity | Correct stiffness and strength of hot parts | medium | M17 | nothing |
| 10 | #NEW-10 Read Nastran bulk data | Open existing shell and beam models | medium | M9 | nothing |
| 11 | #NEW-11 Fluid loads on a structure | Pressure and wall temperature from a flow solve, one direction | medium | before M13 | nothing |
| 12 | #NEW-12 Rotating shafts | Critical speeds and Campbell diagram | medium | M16 | nothing |
| 13 | #NEW-13 Joints with large rotation | Hinges and sliders that turn with the parts | medium | M7, M15 | agreement with #1645 and #1731 |

"Small" means one pull request in one or two crates, "medium" two to four.

### How it fits together

```mermaid
flowchart TB
  subgraph A[Read results correctly]
    N1[01 Load combinations]
    N3[03 Local axes]
    N4[04 Mass check]
  end
  subgraph B[Model the connection]
    N2[02 Press fit]
    P1736[#1736 bolt, #882 pretension]
    P1745[#1745 seam weld]
  end
  subgraph C[Decide]
    N5[05 Requirements and margins]
    N6[06 Bolt check]
    N7[07 Weld fatigue]
    P1732[#1732 report]
  end
  subgraph D[From movement to life]
    P1651[#1651 load case import]
    P1723[#1723 multiaxial fatigue]
  end
  N1 --> N5
  N1 --> P1723
  P1651 --> N1
  N3 --> N7
  P1736 --> N6
  P1745 --> N7
  N6 --> N5
  N7 --> N5
  N5 --> P1732
  N3 --> N8[08 Test comparison]
```

### Suggested steps

1. **Read results correctly.** 01, 02 and 04 can start at once and touch different code. 03 starts after a short agreement with #887.
2. **Decide.** 05, then 06 as soon as #1736 is in. The surface route of 07 does not need the seam weld and can start after 03.
3. **From movement to life.** #1696 first, then many loads on one factorisation (second part of 01), then the whole movement as input for #1723. Details are in my comment on #1651.
4. **Compare and exchange.** 08 and 10, independent of each other.
5. **More physics.** 09, 11, 12 and 13, each on its own.

### Already covered, no new issue needed

| Topic | Where |
|---|---|
| Envelope, difference, comparison of steps | #1611 with #1670, #1738, #1760 |
| Safety factor per section, hot spots, report | #1747, #1732 |
| Mesh convergence and singularities | #1652 with #1698 |
| Section forces | #1644 with #1699 |
| Submodel | #1653 with #1669 |
| Bolts, spot and seam welds, pretension | #1736, #1737, #1745, #882 |
| Bearings, stops, curves for connectors | #1645, #1731 |
| Shells and beams with large deformation | #1307 with #1682, #1308 with #1677 and #1683 |
| Transient, preloaded modes, response spectrum | #1309, #1650, #1744 |
| Thermal strain in shells and beams, transient coupling | #1654 with #1674, #1733 |
| Load cases from a mechanism, joints | #1651 with #1696, #1393 with #1689 |
| Reduced elastic parts | #1725 |
| Composites, fracture, topology optimisation | #887, #1039 and #1279, #688 |
| Parameter and design studies | #841 with #1709, #984 |

### Smaller findings without their own issue

| Finding | Note |
|---|---|
| Creep and stress relaxation | Planned in M17. Useful after 09, for hot bolts, plastics and glued joints. |
| Scatter of inputs | Random values on top of `study.run` (#1709), with a stored seed and an honest error bar: zero failures in 10,000 runs still allow about 300 per million at 95 % confidence. |
| Re-run after a design change | Takes four commands today and works: sets, supports and loads stayed in place when I changed a length from 100 to 150 mm. One command for it belongs to #984. |
| Move a set-up to a similar part | Needs a mapping from old to new face names. Could follow #984. |
| Strain-life and vibration fatigue | Planned in M20. Vibration fatigue could use `solve.psd`. |
| Glued joints that fail | Cohesive law, planned in M20. |
| Antisymmetric supports | Possible with single displacements, a short option on `symmetry` would help. |
| Measured shape as the starting shape for buckling | Reads a scan as imperfection. Depends on tangency-labs/solidcraft#37825. |
| Free-form mid-surfaces | #1478 covers flat and round walls. |
| Binary result files of other solvers | In M9. The text formats and VTU come first. |
| STEP AP209 | A standard for analysis models. Little benefit until models are exchanged with archives. Suggest waiting. |
| FMI | Belongs to mechanism and control simulation, discussed in tangency-labs/solidcraft#8715. |

### SolidCraft and FieldCraft

SolidCraft moves stiff parts and computes the forces between them. FieldCraft computes how a part deforms and whether it holds. The load of one part goes from SolidCraft to FieldCraft (#1651). A reduced elastic part can go back later (#1725). The proposal for the line between both is in tangency-labs/solidcraft#9719.

### Questions for the maintainers

1. Is this order acceptable, or should one of the later items move up?
2. One named coordinate system for materials, supports and results: agreed? It is the only decision that blocks a small item.
3. Is a public spaceflight standard acceptable as the first rule set for the bolt check? Its full text is free, so everyone can check the implementation.
4. FieldCraft would ship no tables of allowable values, load factors or weld classes. Users enter them with their source. Agreed?
