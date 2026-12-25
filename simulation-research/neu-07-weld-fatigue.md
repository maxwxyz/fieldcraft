results.weld_fatigue: fatigue life at a weld toe from the structural hot-spot stress

### Current behaviour

Tested with the v0.11.0 release CLI on Linux x86_64. Code references are `develop` at f1ce2d8.

`develop` can estimate fatigue life of plain material from an S-N curve ([`crates/fem/src/fatigue.rs:172`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/fem/src/fatigue.rs#L172) counts the cycles). Applied to a weld, this gives a number that depends on the mesh. The stress at a sharp weld toe rises with every refinement, so the life falls with every refinement.

#1737 adds spot welds and #1745 adds seam welds between shells with line forces and a structural stress. #1745 states that a strength or fatigue class is not included.

### What you need and why

Welded frames, brackets and arms usually fail at a weld toe, long before the base material does. A designer needs to know which weld is worst and how many load cycles it takes, with a method that does not change with the element size.

### Expected behaviour

A command that evaluates a line along a weld toe in two steps.

**1. Structural stress at the toe**

- `"stress": "extrapolate"` for solids and shells. It reads the stress on the surface at 0.4 t and 1.0 t in front of the toe (t is the plate thickness) and extends the straight line to the toe: σ_hs = 1.67 σ(0.4 t) − 0.67 σ(1.0 t).
- `"stress": "seam"` uses the structural stress of #1745 where a seam weld is modelled.
- The stress is taken perpendicular to the toe line, in local axes (#NEW-03).

**2. Life from a fatigue class given by the user**

```json
{"command": "results.weld_fatigue", "params": {"toe": "rib_toe", "surface": "plate_top", "thickness": 10,
  "stress": "extrapolate", "range": {"from": "Unloaded", "to": "Loaded"}, "cycles": 500000,
  "class": {"range_at_2e6": "90 MPa", "slope": 3, "source": "project weld specification"}}}
```

- The stress range is the difference of two solved steps, or a load history with the existing cycle counting.
- Life: N = 2·10⁶ (class / range)^slope. A second slope, a cut-off and a thickness factor are optional inputs.
- Reply along the toe: structural stress range, life, damage, the worst place, and the two stresses that were read.

FieldCraft ships no class table. Classes belong to a standard and to a weld detail, so the user enters the value and its source. The reply repeats both.

The command refuses when the mesh has no usable points at 0.4 t and 1.0 t, when the toe line is not on the surface, or when the thickness is missing. It warns when the element size in front of the toe is larger than the distance between the two points.

### Checks

- A stress field that is linear in front of the toe returns the exact value at the toe.
- Life formula: class 90 MPa, slope 3 gives 2,000,000 cycles at 90 MPa, 843,750 at 120 MPa and 250,000 at 180 MPa.
- Plate with a welded rib under tension, three meshes: the hot-spot stress settles while the stress at the toe node keeps rising. The test states the allowed change between the two finest meshes.
- Plate strip in pure bending and in pure tension against plate theory.
- Same joint with the `seam` route and the `extrapolate` route, difference reported.
- One published fatigue test series for a fillet weld as an experiment case in the oracle.

### Dependencies

- Local axes: #NEW-03. Range between factored load cases: #NEW-01.
- Seam route: #1745. The `extrapolate` route does not need it and can start first.
- Mesh trend and singularity note: #1652.
- Overview: #NEW-00.

### Limits

Weld toe only. Cracks that start at the weld root, multiaxial cases with rotating stress directions and the notch-stress method with a rounded toe are later steps. Static weld strength is not part of this.

### Pictures

None yet. A useful one is the surface stress in front of the toe for three meshes with the two reading points and the extended line.

### References

- M. Braun, A.-S. Milaković, F. Renken, W. Fricke, S. Ehlers, "Application of Local Approaches to the Assessment of Fatigue Test results obtained for Welded Joints at Sub-Zero Temperatures", *International Journal of Fatigue* 138 (2020) 105672, open manuscript: https://arxiv.org/pdf/2006.10151 (reading points at 0.4 t and 1.0 t, classes for non-load-carrying and load-carrying fillet welds, and test data)
- E. Niemi, W. Fricke, S. J. Maddox, *Structural Hot-Spot Stress Approach to Fatigue Analysis of Welded Components*, 2nd ed., Springer, 2018, https://doi.org/10.1007/978-981-10-5568-3
- P. Dong, "A structural stress definition and numerical implementation for fatigue analysis of welded joints", *International Journal of Fatigue* 23 (2001) 865-876 (already cited in the roadmap).
