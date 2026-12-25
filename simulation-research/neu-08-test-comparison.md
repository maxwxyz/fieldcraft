results: compare a solve with test data, strain gauges, measured points and measured mode shapes

### Current behaviour

Tested with the v0.11.0 release CLI on Linux x86_64. Code references are `develop` at f1ce2d8.

FieldCraft checks itself carefully against theory. A user who has tested a real part has no comparable tool:

- Strain is not a result field for linear steps. `results.contour` refuses `strain_xx`.
- A probe reads one node. A strain gauge measures the average over its grid, in its own direction.
- `results.import.vtu` shows results from elsewhere. It cannot take a table of measured points.
- Mode shapes can be viewed, but not compared with measured ones.

### What you need and why

Test and calculation differ first in the inputs: the support is softer, the load sits elsewhere, the material is different. A clear table "measured, calculated, difference, uncertainty" at the same places and directions shows this quickly. It is also what a reader of a report wants to see before trusting the rest of the model.

### Expected behaviour

Three small steps, each useful alone.

**1. Virtual strain gauges**

```json
{"command": "results.gauge.create", "params": {"name": "SG3", "surface": "arm_top", "at": [42, 10, 8],
  "direction": [1, 0, 0], "length": 3, "width": 1.5, "rosette": [0, 45, 90]}}
```

- Strain along the gauge direction, averaged over the grid area. For elastic linear steps the strain follows from stress and material.
- For a rosette: the three strains and the principal strains with their angle.
- The gauge is stored with the model and follows a new mesh.

**2. Table of measured values**

- `results.test.import` reads a CSV with name, position or gauge, quantity, value, unit and measurement uncertainty.
- `results.test.compare` returns per row: measured, calculated, difference, difference divided by the uncertainty, and distance to the mesh. The summary gives mean difference and spread. It does not say "validated".
- Rows without a match (outside the part, wrong unit, step not solved) are listed.

**3. Measured mode shapes**

- Import of frequencies and shapes at sensor positions and directions from the same kind of CSV.
- Pairs of modes by the modal assurance criterion MAC = |φ_aᵀ φ_t|² / ((φ_aᵀ φ_a)(φ_tᵀ φ_t)), as a matrix with the frequency differences.
- Later: orthogonality checks with the mass matrix reduced to the sensor points.

### Checks

- Bar in tension: a gauge along the bar gives F / (E A), across it −ν F / (E A), at 45° the mean of both.
- Beam in bending with a gauge on a stress gradient: the average over the grid against the integral of the exact field, not the value at the centre.
- A rosette in a known plane state returns the principal strains and the angle, for any rotation of the gauge.
- MAC of a mode with itself is 1, also when it is scaled or changes its sign. Symmetric mode pairs with equal frequency are reported as a pair and not as a mismatch.
- CSV with wrong units, missing columns, repeated names or huge size is refused by name.
- A published test with geometry, material and measured strains as an experiment case. The oracle has one experiment case today, so this also helps the project's own verification.

### Dependencies

- Local directions: #NEW-03. Report: #1732. Requirement rows: #NEW-05.
- Gauge readings under load cases: #NEW-01.
- Overview: #NEW-00.

### Limits

No control of test equipment and no signal processing. No automatic change of the model to fit the test. Comparing measured geometry with the design belongs to SolidCraft (tangency-labs/solidcraft#39276).

### Pictures

None yet. A useful one is a plot of measured against calculated strain with error bars and the line of equality.

### References

- R. J. Allemang, "The Modal Assurance Criterion, Twenty Years of Use and Abuse", *Sound and Vibration* 37(8), 2003, 14-23.
- NASA-STD-5002B, *Load Analyses of Spacecraft and Payloads*, 2026, section 4.9.2 (agreement of frequencies within 5 %, orthogonality and cross-orthogonality checks): https://standards.nasa.gov/system/files/tmp/Final%20Approved%20NASA-STD-5002_REV%20B%20-%2003-10-2026.pdf
- A. P. Boresi, R. J. Schmidt, *Advanced Mechanics of Materials*, 6th ed., Wiley, 2003 (strain transformation and rosettes).
