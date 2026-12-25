decks: read Nastran bulk data (first the entries FieldCraft writes itself)

### Current behaviour

Tested with the v0.11.0 release CLI on Linux x86_64. Code references are `develop` at f1ce2d8.

FieldCraft writes Nastran bulk data for linear static and normal modes runs ([`crates/decks/src/nastran/mod.rs:1-60`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/decks/src/nastran/mod.rs#L1-L60)) but cannot read it. `deck.read` with `"format": "nastran"` answers `only abaqus is supported by deck.read` ([`crates/engine/src/cmd/deck.rs:33-36`](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/crates/engine/src/cmd/deck.rs#L33-L36)). The roadmap lists the reader as open in M9. I found no issue for it.

### What you need and why

Bulk data is a common way to pass on existing shell and beam models, for example of frames, housings and lightweight structures. Reading it lets people open models they already own, check them, solve them again and compare. It also gives the writer a strong test, because a deck can be written, read and compared.

### Expected behaviour

`deck.read {"format": "nastran", "path": "frame.bdf", "units": "mm-t-s-N-MPa"}` replaces the model as the Abaqus reader does. Bulk data has no units, so the reply states which ones were assumed.

**File syntax**

- Small-field, large-field and comma-separated entries, also mixed in one file.
- Continuation lines, comments, numbers such as `7.85-9` without the letter E, entries in any order.
- `INCLUDE` only inside the folders FieldCraft may read, with a depth limit.

**First set of entries**, chosen so that everything the writer produces comes back:

| Group | Entries |
|---|---|
| Points and systems | GRID, CORD2R, CORD2C, CORD2S |
| Elements | CTETRA, CPENTA, CPYRAM, CHEXA, CTRIA3, CQUAD4, CTRIA6, CQUAD8, CBAR, CBEAM, CROD |
| Properties and materials | PSOLID, PSHELL, PBAR, PBARL, PBEAM, PBEAML, PROD, MAT1, MATS1 with TABLES1, MAT8, MAT9 |
| Supports and loads | SPC, SPC1, SPCADD, FORCE, MOMENT, PLOAD4, GRAV, RFORCE, LOAD |
| Connections and masses | RBE2, RBE3, MPC, CONM1, CONM2, CELAS2, CDAMP2, CBUSH with PBUSH |
| Cases | SOL 101 and 103, SUBCASE with SPC, LOAD and METHOD, EIGRL |

**Nothing is dropped silently.** The reply counts what was read and lists every other entry with its line. An unknown entry that changes the stiffness, mass, load or support (another element, constraint or load type) marks the affected subcase as incomplete. It then cannot be solved until the user confirms it, because a missing load would look like a normal result.

### Checks

- Every writer test deck: write, read, write again gives the same deck. Model values agree to the digits of the field format.
- One hand-written deck of our own in each of the three field formats, with the same model as result.
- Points in cylindrical and nested coordinate systems against hand-calculated positions.
- A solved cantilever, a plate and a frame give the same displacements before and after the round trip.
- Node order of CHEXA with 20 points and of CTETRA with 10 points: patch test after reading.
- Broken input: cut lines, repeated ids, missing points, circular coordinate systems, circular `INCLUDE`, huge counts. Each gives a named error with its line and leaves the current model unchanged.

### Dependencies

- Shares limits, unit choice and reply form with the Abaqus reader (#98, #1191).
- Displacements in a point's own output system need local frames (#NEW-03). Until then such points are listed.
- Overview: #NEW-00.

### Limits

No result files, no matrix input, no optimisation entries, no aeroelastic entries. No example decks from other products. All test decks are our own.

### Pictures

None needed.

### References

- *The NASTRAN User's Manual (Level 17.0)*, NASA SP-222(04), 1979, a public NASA document that describes the bulk data format and the classic entries: https://ntrs.nasa.gov/citations/19800018195
- Newer entries from the vendors' public quick reference guides, as the writer already cites them.
