# Load combinations of a cantilever: end force and distributed load (hex20)

The 10 × 1 × 1 bar of `cantilever-hex20` (20 × 2 × 2 hex20 elements, clamped at x = 0, E = 1000,
ν = 0) in two linear static steps: `End` has a total force P = 1 in −z on the free end, `Spread` a
pressure of 0.2 on the top face, w = 0.2 per length. Two load combinations add them with factors
of both signs: `Sum` = 1.5 `End` − 0.8 `Spread` and `Turned` = 0.5 `End` − 1.5 `Spread`.

Timoshenko beam theory gives for the steps, with EI = 1000/12 and κGA = 5/6 · 500:

- tip deflection PL³/(3EI) + PL/(κGA) = 4.024 and wL⁴/(8EI) + wL²/(2κGA) = 3.024;
- bending moment at mid-span PL/2 = 5 and w(L/2)²/2 = 2.5, so σ = Mc/I = 30 and 15 on top;
- moment at the root PL = 10 and wL²/2 = 10, reaction P = 1 and wL = 2.

| | Sum | Turned |
|---|---|---|
| tip deflection u_z | −(1.5 · 4.024 − 0.8 · 3.024) = −3.6168 | −(0.5 · 4.024 − 1.5 · 3.024) = 2.524 |
| σ_xx on top at mid-span | 1.5 · 30 − 0.8 · 15 = 33 | 0.5 · 30 − 1.5 · 15 = −7.5 |
| reaction z | 1.5 · 1 − 0.8 · 2 = −0.1 | |
| moment of the reactions about y | −(1.5 · 10 − 0.8 · 10) = −7 | |

The von Mises stress of `Turned` at mid-span is 7.5, the magnitude of the summed σ_xx. Adding the
steps' von Mises stresses with their factors would give −7.5, which is no von Mises stress.
