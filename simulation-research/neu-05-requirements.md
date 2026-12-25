model.requirement: store acceptance limits with the model and report the margin for every load case

### Current behaviour

Tested with the v0.11.0 release CLI on Linux x86_64. Code references are `develop` at f1ce2d8.

A model holds loads, materials and steps, but not what the part has to fulfil. "Less than 0.5 mm at the tip", "safety factor 1.5 against yield", "first natural frequency above 60 Hz" live in a document beside the model. After every design change someone reads the values again and compares them by hand.

Parts of the answer are being built. #1747 compares the safety factor with a `required` value in one call. #1670 gives the worst step. #1732 plans a report with results and model data. None of them stores the limit itself, so none of them can say "requirement 4 is no longer met since the last change".

### What you need and why

The result of a strength check is rarely a colour plot. It is a short list: what was required, what was reached, how much is left, for which load case and where. That list has to survive a design change, and it must never show an old "passed" for a changed part.

### Expected behaviour

**1. Requirements as model data**

```json
{"command": "model.requirement.create", "params": {"name": "R4 tip deflection",
  "quantity": {"field": "displacement", "set": "tip", "take": "max"},
  "steps": ["Lift", "Lift, side wind"], "limit": {"max": "0.5 mm"}, "factor": 1.0,
  "source": "drawing note 7"}}
```

- Quantities for the first version: any contour field over a set (max or min), reaction force or moment of a set, natural frequency of a mode, buckling factor, mass.
- `steps` may name steps or combinations (#NEW-01). `all` includes steps added later.
- `source` is free text for the origin of the limit.

**2. One read-only command that evaluates them**

`results.requirements` returns one row per requirement and load case: reached value, limit, factor, margin, governing node or element with coordinates, status. The margin is `limit / (factor × value) − 1` for an upper limit, so a value of 0 means exactly met. Status is one of:

| Status | Meaning |
|---|---|
| met | current result, limit kept |
| not met | current result, limit exceeded |
| not evaluated | step not solved, result stale, no value in the set, or a needed material value is missing |

There is no fourth "probably fine". A requirement on a peak stress carries the note of the singularity check (#1652) when there is one.

**3. A record of what was checked**

Each evaluation names the FieldCraft version, model revision, design file with its hash, mesh size and element kinds, solver settings and the warnings of the solve. The report of #1732 can print it as a table.

### Checks

- A cantilever with known deflection: limits just above and just below the closed form value give "met" and "not met", and the margin agrees with the formula.
- Change the load: the row turns to "not evaluated" until the step is solved again.
- Delete a set, rename a step, remove the yield strength: named message, never "met".
- Requirements survive save, load, undo and a design change.
- A limit of zero, negative limits, infinite and missing values are handled as defined and tested.

### Dependencies

- Useful alone. Better with #NEW-01, #1747 and #1732.
- #NEW-06 and #NEW-07 can return their results as requirement rows.
- A parameter study (#841, #984) can use the same rows as output columns.
- Overview: #NEW-00.

### Limits

FieldCraft reports numbers against limits the user entered. It does not certify a part and does not ship limits from standards. No approval workflow and no signatures.

### Pictures

None yet. A useful one is a panel with the rows, sorted by the smallest margin, where a click shows the governing place in the view.

### References

- NASA-STD-5020B, *Requirements for Threaded Fastening Systems in Spaceflight Hardware*, 2021 (public example of margins of safety with factors): https://standards.nasa.gov/sites/default/files/standards/NASA/B/0/2021-08-06-nasa-std-5020b_final.pdf
