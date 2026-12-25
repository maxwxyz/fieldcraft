### Follow-up idea: cover the whole movement with a small number of unit load cases

The import by chosen instants in #1696 is the right first step. One point is worth planning for now, because it affects how the interfaces are stored.

**The default can miss the worst instant for stress.** `select: "peaks"` takes the instants where a single interface or the inertial load is largest. The highest stress can lie between them. A simple example: two force components act on the same critical spot with equal effect and follow cos t and sin t. Each peaks at 1.0. Their sum peaks at 1.41 halfway between, where neither component has its peak.

Solving all instants instead is expensive. On v0.11.0 (Linux x86_64) a static step with 23,409 nodes took me 4.7 s and six of them 24.1 s, because every step is factorised again.

**A rigid part in a mechanism needs only a fixed number of solves.** In part axes, every load at any time t is a sum of fixed patterns with factors that change over time:

| Unit cases | Number | Factor over time |
|---|---:|---|
| Force and moment at each interface | 6 per interface | the wrench from the file |
| Gravity minus linear acceleration | 3 | g − a |
| Angular acceleration | 3 | α |
| Centrifugal terms | 6 | the products ω_x², ω_y², ω_z², ω_x ω_y, ω_y ω_z, ω_z ω_x |

The last row works because ω × (ω × r) = (ω ωᵀ − |ω|² I) r is linear in these six products. A part with two interfaces needs 24 solves with one support and one stiffness matrix, no matter whether the run has 50 or 50,000 instants. The stress tensor at time t is then the weighted sum. Von Mises comes after the sum, never before.

This gives:

- the governing instant per node for the whole run, which can then be solved directly as a check,
- load-factor channels for #1723. Up to eight interfaces (60 cases) fit into its limit of 64 steps.

**Conditions to state in the reply:** linear static, small deformation, no contact, the same faces loaded at all times, and a part stiff enough that its own vibration does not matter. The unit cases need a support that only fixes the free movement (for example 3-2-1). Its reactions cancel in the sum when the load case is balanced.

**Suggested checks**

- A lever with two interfaces over one turn: stress from the sum equals the directly solved instant to 1e-10 relative, at the governing instant and at five others.
- A rod turning about one end at constant speed: σ at the pin = ρ ω² L² / 2, for a turning axis along x, y, z and a skew axis. The skew axis tests the mixed products.
- An example with cos t and sin t as above: the governing instant is found at 45°, not at a peak.

**One more condition for the import itself.** SolidCraft can mark a case with `balance.complete = false` while the residual is tiny, for example when a joint sits on its stop ([my test](https://github.com/tangency-labs/solidcraft/issues/10787#issuecomment-7994352684)). I could not find this flag in the description of #1696. I suggest refusing such an instant by default, or keeping the mark on the created step, since the mesh residual alone cannot show that a load is missing.

The solver part (one factorisation for many loads, tensors combined with factors) is described separately in #NEW-01. Nothing here should hold up #1696.
