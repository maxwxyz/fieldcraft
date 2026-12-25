solver: natural frequencies of rotating shafts, gyroscopic terms and a Campbell diagram (beams first)

### Current behaviour

Code references are `develop` at f1ce2d8.

`solve.frequency` gives the natural frequencies of a part at rest. Rotating shafts behave differently: the spin splits each bending mode into one that runs with the rotation and one that runs against it, and both change with speed. FieldCraft has no gyroscopic terms. The roadmap names "rotating machinery (Campbell diagrams, gyroscopic terms)" in M16. I found no issue for it. #1725 excludes gyroscopic matrices from its first version, and the discussion in #1248 mentions Campbell diagrams for cyclic parts as a later option.

### What you need and why

Fans, pumps, spindles, turbochargers, propeller shafts and electric motors. The question is simple: at which speeds does unbalance hit a natural frequency, and is the operating range far enough away. A slender shaft with a large disk on an overhung end can be clearly off if the spin is ignored.

### Expected behaviour

Start with shafts made of beams, disks as point masses with inertia, and bearings as springs and dampers. All these parts exist.

```json
{"command": "solve.rotor", "params": {"step": "Shaft modes",
  "rotating": {"set": "shaft", "axis": {"point": [0, 0, 0], "direction": [1, 0, 0]}},
  "speeds": {"from": 0, "to": "12000 rpm", "count": 25}, "modes": 8}}
```

- For every speed Ω it solves M ü + (C + Ω G) u̇ + K u = 0, where G holds the gyroscopic moments of the shaft and the disks.
- Reply per speed and mode: frequency, damping, direction (with or against the rotation), and the mode shape as an ellipse per node.
- The Campbell diagram is an XY plot of frequency over speed with lines for 1×, 2× and other orders. Crossings are listed as critical speeds with their distance to a given operating range.
- Modes are followed from one speed to the next by their shape, not by their position in the list, because curves cross.
- A mode with negative damping is reported as unstable.

**First version.** Reduce the system to the lowest modes at rest and solve the small unsymmetric problem per speed. The reply states how many modes were used and how much the result changes when that number is raised by half. This needs a dense eigenvalue routine for unsymmetric matrices, which FieldCraft does not have today, but no change to the large sparse solvers.

### Checks

- Uniform round shaft on two rigid pin supports with rotary inertia. For mode n with k = nπ/L the frequency follows from
  ω² (ρA + ρI k²) − 2 Ω ρI k² ω − E I k⁴ = 0.
  Steel shaft, 1 m long, ⌀50 mm (E = 210 GPa, ρ = 7850 kg/m³), calculated from this formula:

| Mode | Speed | With rotation | Against rotation |
|---|---:|---:|---:|
| 1 | 0 | 101.478 Hz | 101.478 Hz |
| 1 | 10,000 rpm | 101.735 Hz | 101.221 Hz |
| 2 | 0 | 404.976 Hz | 404.976 Hz |
| 2 | 30,000 rpm | 408.053 Hz | 401.922 Hz |

- Shear stiffness set high enough to compare with this formula, and a second run with the real shear stiffness.
- Speed 0 gives the frequencies of `solve.frequency`.
- One disk on a light shaft against the closed form with four roots, including the large split for an overhung disk.
- Symmetric bearings with damping: a rigid rotor against its own exact small eigenvalue problem.
- Reversing the speed exchanges the two directions and nothing else.
- Same bytes for 1, 2 and 7 threads.

### Dependencies

- Bearings with coupled stiffness or damping: #1645 and #1731.
- Complex modes with damping are useful beyond rotors (M16).
- Prestressed modes (#1650) are needed later for thin disks and blades.
- Overview: #NEW-00.

### Limits

Lateral and axial vibration of rotationally symmetric rotors, seen from the resting frame. No blades, no cracked or oval shafts, no oil-film model, no start-up through a resonance. Solids and shells follow after the beam version is verified.

### Pictures

None yet. A useful one is the Campbell diagram of the shaft above with the 1× line.

### References

- H. D. Nelson, J. M. McVaugh, "The Dynamics of Rotor-Bearing Systems Using Finite Elements", *Journal of Engineering for Industry* 98 (1976) 593-600.
- A. Kahraman, H. N. Ozguven, D. R. Houser, J. J. Zakrajsek, "Dynamic Analysis of Geared Rotors by Finite Elements", *Journal of Mechanical Design* 114 (1992) 507, open copy (describes the beam elements with rotary inertia and gyroscopic moments): https://ntrs.nasa.gov/api/citations/20150021002/downloads/20150021002.pdf
