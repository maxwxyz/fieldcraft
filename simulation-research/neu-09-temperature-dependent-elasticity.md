materials, solver: elastic constants, expansion and yield strength that depend on temperature

### Current behaviour

Tested with the v0.11.0 release CLI on Linux x86_64. Code references are `develop` at f1ce2d8.

FieldCraft solves temperatures and applies them to the structure as thermal strain. Thermal properties can already depend on temperature ([`crates/model/src/materials.rs:836`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/model/src/materials.rs#L836), used in [`crates/solver/src/heat.rs:175`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/solver/src/heat.rs#L175)). The structure cannot follow: Young's modulus, Poisson's ratio, expansion and yield strength are one number per material. The model's `temperature_dependent` block has no entry for them, and `model.material.create` in v0.11.0 has no parameter for that block.

A small example of the error. A bar with 200 mm length and 400 mm² section is pulled with 1000 N. One end is at 20 °C (E = 210,000 MPa), the other at 400 °C (E = 170,000 MPa, illustrative values), and E falls linearly along the bar.

| | Elongation |
|---|---:|
| E at 20 °C everywhere (possible today) | 0.002381 mm |
| E follows the temperature, exact | **0.002641 mm** (+10.9 %) |

The loss of yield strength is usually larger than the loss of stiffness, so a safety factor computed with cold values is on the unsafe side.

### What you need and why

Exhaust parts, brakes, moulds, engine brackets, plastic parts near a heat source and printed parts in summer heat. For polymers a difference of 40 K can change the stiffness a lot.

### Expected behaviour

- Elastic constants, expansion, yield strength and the hardening curve accept a table over temperature. A constant value stays as it is written today.
- Static, coupled and nonlinear static steps evaluate the table at every integration point from the temperature field they already have.
- Values between table points are linear. Outside the table the end value is used and the reply says how many points and which temperatures were outside, as the thermal tables do today.
- `safety_factor` uses the yield strength at the local temperature.

**Expansion needs a clear definition.** Data sheets give a mean coefficient measured from a reference temperature. The strain between the start temperature T_i and T is then

ε_th = α(T) (T − T_ref) − α(T_i) (T_i − T_ref)

The table therefore carries its reference temperature. Without it the command refuses instead of guessing.

### Checks

- The bar above: u = F L / (A (E₀ − E₁)) · ln(E₀ / E₁) = 0.0026414 mm.
- Constant table gives the same bytes as the constant value.
- Free expansion of a block with a mean coefficient table, start temperature not equal to the reference temperature: no stress, exact strain.
- Clamped bar heated evenly: stress −E(T) ε_th(T).
- Two-material strip with temperature-dependent values against beam theory with the values inserted.
- Plastic bar at two temperatures follows the two input curves, and an average at the temperature between them.
- Tables with one point, unsorted or repeated temperatures, negative stiffness or a Poisson's ratio at 0.5 are refused.

### Dependencies

- Elastic part first, yield and hardening second. The first part does not touch the plasticity routines.
- #1674 brings thermal strain to beams, trusses and shells. Both should use the same expansion function.
- Creep and stress relaxation (M17) need the same tables later.
- Overview: #NEW-00.

### Limits

Static steps first. Frequency, buckling and dynamic steps, and the deck writers, refuse a table by name until they support it. No new entries in the material library without a citable source.

**Question for the maintainers:** the table can sit beside each constant or in one `temperature_dependent` block as for the thermal properties. I suggest the existing block, so that a material has one place for tables.

### Pictures

None yet. A useful one is the bar with its temperature and the two displacement curves.

### References

- S. P. Timoshenko, J. N. Goodier, *Theory of Elasticity*, 3rd ed., McGraw-Hill, 1970 (thermal stress).
- J. C. Simo, T. J. R. Hughes, *Computational Inelasticity*, Springer, 1998 (plasticity with changing yield strength).
