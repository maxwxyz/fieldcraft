results.bolt_check: strength, separation and slip of bolted joints from the solved bolt forces

### Current behaviour

Tested with the v0.11.0 release CLI on Linux x86_64. Code references are `develop` at f1ce2d8.

There is no bolt command in v0.11.0. The bolt itself is on its way: #1736 adds a linear bolt between two faces and reads its axial force, shear and moment, and #882 plans pretension. Neither says whether the bolt holds. A user still has to copy the forces into a separate sheet.

### What you need and why

For most bolted parts the stress plot around the hole is not the result. The questions are: does the bolt break, does the joint open, does it slip, and does the smallest preload still hold it together after scatter and settling. The answer must use the largest preload for strength and the smallest preload for opening. A single solve with the nominal preload shows neither.

### Expected behaviour

A read-only command on solved bolts, with the formulas of a freely available standard (NASA-STD-5020B) in the first version:

```json
{"command": "results.bolt_check", "params": {"step": "Lift", "bolts": ["B1", "B2"],
  "preload": {"nominal": "20 kN", "scatter": 0.25, "tool": [0.95, 1.05], "settling": 0.05},
  "joint": {"load_introduction": 0.5, "stiffness_ratio": 0.2, "friction": 0.1},
  "allowable": {"tension": "40 kN", "shear": "24 kN", "source": "bolt data sheet"},
  "factors": {"fitting": 1.15, "ultimate": 1.4, "separation": 1.2}, "threads_in_shear": true}}
```

Reply per bolt: smallest and largest preload, bolt force under load, margins for tension, shear, combined load, separation and slip, and which of them governs. Every value names its formula, so it can be checked by hand.

What it computes, with the standard's equation numbers:

| Step | Rule |
|---|---|
| Largest and smallest initial preload | c_max (1 + Γ) P_nom and c_min (1 − Γ) P_nom (Eq. 3, 4) |
| Smallest preload in service | minus settling, creep and temperature losses (Eq. 2) |
| Bolt force while the joint is closed | P_p + n φ P_t with φ = k_b / (k_b + k_c) (Eq. 8, 9) |
| Load that opens the joint at the largest preload | P_p,max / (1 − n φ) (Eq. 11) |
| Tension margin | separation before rupture or not decides between Eq. 6 and Eq. 7 |
| Separation margin | P_p,min / (FF · FS_sep · P_tL) − 1 (Eq. 19) |
| Tension with shear | exponents differ for threads or full shank in the shear plane (Eq. 20 to 23) |

**The applied load must be the right one.** The formulas need the load P_t that pulls the joint apart, not the force in a bolt that already shares the load with clamped faces. The first version therefore accepts:

- loads given by the user, or
- end forces of bolts from #1736 in a linear step where the bolts alone connect the parts.

If the clamped faces are also tied or in contact, part of the load bypasses the bolt. The command then refuses and says why. The case with pretension and contact follows after #882.

### Checks

My own example, calculated with the formulas above from the values in the command, applied load 8 kN tension and 6 kN shear at limit load:

| Quantity | Value |
|---|---:|
| Largest / smallest initial preload | 26.25 / 14.25 kN |
| Smallest preload after 5 % settling | 13.54 kN |
| Bolt force at limit load | 27.05 kN |
| Load that opens the joint at the largest preload | 29.17 kN |
| Separation margin | 0.226 |
| Tension margin at ultimate load | 2.106 |
| Combined tension and shear, threads in shear | 0.439 (must be ≤ 1) |

- Unit tests for every formula, for both orders of separation and rupture.
- Two blocks with one bolt from #1736: the check uses the solved force and gives the same margins as the same load typed in.
- Four bolts with an eccentric load against the rigid plate solution for the load per bolt.
- Zero load, zero preload, compression and missing allowable values give a defined result or a named refusal. Never a positive margin by accident.

### Dependencies

- #1736 for bolts in the model, #882 for pretension.
- Margins can feed #NEW-05. Factored combinations come from #NEW-01.
- Overview: #NEW-00.

### Limits

Metal bolts under static load first. Bolt fatigue, thread stripping, bearing and tear-out of the plate, and gaskets are separate steps. Other rule sets can be added later as further `method` values from texts that may be used. Allowable values are entered by the user with their source.

**Question for the maintainers:** is a check from a public spaceflight standard acceptable as the first rule set? I chose it because the full text is free, so anyone can verify the implementation.

### Pictures

None yet. A useful one is the diagram of bolt force over applied load, with smallest and largest preload and the opening point.

### References

- NASA-STD-5020B, *Requirements for Threaded Fastening Systems in Spaceflight Hardware*, 2021: https://standards.nasa.gov/sites/default/files/standards/NASA/B/0/2021-08-06-nasa-std-5020b_final.pdf
- J. Kim, J.-C. Yoon, B.-S. Kang, "Finite element analysis and modeling of structure with bolted joints", *Applied Mathematical Modelling* 31 (2007) 895-911 (already cited in #882).
