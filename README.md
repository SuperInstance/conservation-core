# conservation-core

**Declare a budget, run transforms, audit the drift.** A small, zero-dependency
Rust core for conserved quantities: a ledger of named amounts, a two-term
conservation law, graph diffusion that conserves its total by construction,
the spectral gap that prices how fast diffusion mixes, and the entropy
readings that say how spread out the budget is.

```toml
[dependencies]
conservation-core = "0.1"
```

## Why this exists

This crate is a purpose-first reinvention of the 28 narrow conservation
crates in the SuperInstance estate (design record:
[synergy-brainstorming COMBINATIONS.md #1](https://github.com/SuperInstance/synergy-brainstorming/blob/main/COMBINATIONS.md)).
Those crates each asked one stage question — how do I check it, enforce it,
guard it, track it, verify it, diffuse it over a sheaf, audit its edges? —
and each invented its own types to answer. The question none of them asked,
in the negative space between them, is: **what is the conserved thing itself,
such that checking, enforcing, and diffusing are readings of one object?**

Knowing the goal from the start, the whole subject is four questions, one
type each:

1. **What is the budget?** — `Ledger`: named quantities and their total.
2. **What must hold?** — `Law`: γ + H = C, plus one-sided `Floor`s for
   quantities that must not decrease.
3. **How does it move?** — `Graph`: diffusion that conserves by
   construction, and the spectral gap λ₂ that prices the mixing.
4. **How spread out is it?** — `entropy`: Shannon/Rényi entropy, KL
   divergence, participation entropy.

The narrow crates stay published and untouched; they serve as parity tests
and history, not as separate surfaces to maintain.

## The theory, stated plainly

**Ledger and audit.** A `Ledger` holds named `f64` quantities. `transfer`
moves an amount between two names, so the total is unchanged by construction.
`snapshot` before an arbitrary transform and `audit` after: the audit reports
the drift (total after − total before) and whether |drift| is within a
tolerance you state. Conservation is therefore a measured claim with an
explicit tolerance, not an assertion.

**Two-term law.** `Law::new(γ, H)` fixes the constant C = γ + H. `holds(γ′, H′, tol)`
checks a later pair against it; `drift` returns (γ′ + H′) − C. A `Floor` is
the one-sided version: a quantity that must stay at or above a bound, with
`violation` returning how far below it fell (0 when satisfied).

**Diffusion conserves.** One explicit-Euler step on a weighted undirected
graph moves `dt · w · (x_u − x_v)` across each edge (u, v) — subtracted from
one endpoint, added to the other. Every flow is antisymmetric, so the total
Σx is conserved exactly (up to floating-point rounding) for any `dt`, stable
or not. Stability is a separate question: the step is stable only for
`dt < 2/λ_max`, where λ_max is the largest Laplacian eigenvalue. Above that
the total still conserves while individual values oscillate and diverge —
conservation is not correctness.

**Spectral gap.** The Laplacian L (L_ii = Σ_j w_ij, L_ij = −w_ij) is symmetric
positive semidefinite; λ₁ = 0 always (the constant vector), and λ₂ > 0 iff
the graph is connected. λ₂ (the algebraic connectivity, Fiedler 1973) bounds
the diffusion mixing rate: the deviation from the mean decays at least as
fast as e^(−λ₂t) under the continuous heat flow ẋ = −Lx. Eigenvalues here are
computed by cyclic Jacobi rotation on the dense matrix — deterministic, same
input same output on every machine.

**Entropy readings.** `entropy::shannon` is Shannon entropy in bits of a
count distribution; `renyi(counts, α)` is Rényi entropy of order α (α = 1 is
the Shannon limit); `kl(p, q)` is KL divergence D(p‖q) in bits (infinite if
q assigns 0 where p is positive — that is the mathematics, returned as
`f64::INFINITY`); `participation(x)` is the Shannon entropy of |x|
normalized, i.e. log₂ of the effective number of holders. `Graph::invariant`
returns λ₂ + participation entropy; that sum is a defined diagnostic from the
original crates, not a theorem — treat it as a fingerprint, not a law.

## Worked example

```rust
use conservation_core::{entropy, Graph, Law, Ledger};

// The budget: 3 + 4 = 7, however it is split.
let mut ledger = Ledger::new(vec![("gamma".into(), 3.0), ("h".into(), 4.0)]);
let before = ledger.snapshot();
ledger.transfer("gamma", "h", 1.5).unwrap();
let audit = ledger.audit(&before, 1e-12);
assert!(audit.conserved);
assert_eq!(audit.drift, 0.0);
assert!(Law::new(3.0, 4.0).holds(1.5, 5.5, 1e-12));

// Diffusion on a 64-cycle: total 64 before, 64 after 500 steps.
let g = Graph::cycle(64);
let mut x = vec![0.0; 64];
x[0] = 64.0;
for _ in 0..500 {
    g.diffuse(&mut x, 0.1);
}
assert!((x.iter().sum::<f64>() - 64.0).abs() < 1e-9);
// Mixing is priced by the gap: for a cycle, λ₂ = 2 − 2cos(2π/n).
assert!((g.spectral_gap() - 0.0096305467).abs() < 1e-9);

// Spread: uniform over 8 holders is exactly 3 bits; over 65536, 16 bits.
assert_eq!(entropy::shannon(&[1.0; 8]), 3.0);
assert_eq!(entropy::shannon(&vec![1.0; 65536]), 16.0);
```

Parity with the narrow originals is tested, not claimed: path-256 spectral
gap 0.0001505963, cycle-256 gap 0.0006023626, complete-128 gap exactly 128
(the conservation-sheaf-flow 0.2.0 proving ground); uniform-65536 entropy
exactly 16 bits (edge-conservation 0.2.0). Measured numbers:
[docs/PROVING-GROUND.md](docs/PROVING-GROUND.md).

## API guide

| Type | Key methods | Reading |
|---|---|---|
| `Ledger` | `new`, `total`, `get`, `set`, `transfer`, `snapshot`, `audit`, `names`, `values` | the budget |
| `Snapshot` / `Audit` | `audit.conserved`, `audit.drift` | before/after measurement |
| `Law` | `new(γ, H)`, `constant`, `holds`, `drift` | γ + H = C |
| `Floor` | `holds`, `violation` | one-sided bound |
| `Graph` | `new`, `path`, `cycle`, `complete`, `add_edge`, `diffuse`, `laplacian`, `eigenvalues`, `spectral_gap`, `invariant` | movement + mixing price |
| `entropy` | `shannon`, `renyi`, `kl`, `participation` | spread |
| `jacobi_eigenvalues` | dense symmetric eigensolver | the engine under `eigenvalues` |

Errors are typed (`LedgerError`); library paths do not unwrap.
`Graph::diffuse` panics only on a length mismatch between the state slice
and the graph, which is a programming error, not data.

## Limitations

- **Dense spectral work.** `eigenvalues`/`spectral_gap` build the n×n
  Laplacian and run O(n³) Jacobi sweeps with O(n²) memory. Right for n up to
  a few hundred (the parity numbers above are n = 128–256); wrong for sparse
  10⁵-vertex graphs, where a Lanczos/LOBPCG solver belongs.
- **Explicit Euler only.** No exact heat kernel `e^(−tL)` here (that reading
  lives in [coboundary-core](https://github.com/SuperInstance/coboundary-core));
  respect `dt < 2/λ_max` or values diverge while the total still conserves.
- **`f64` throughout.** Audits compare drift against a tolerance you supply;
  there is no exact-arithmetic or fixed-point mode.
- **Undirected, nonnegatively weighted graphs** are the assumed input;
  negative weights break the Laplacian's positive-semidefiniteness and with
  it the meaning of λ₂. This is assumed, not checked.
- No persistence, serialization, or concurrency control: this is the
  arithmetic core; hosts own storage and locking.

## References

- Fiedler, M. (1973). Algebraic connectivity of graphs. *Czechoslovak
  Mathematical Journal* 23(2), 298–305.
- Chung, F. R. K. (1997). *Spectral Graph Theory.* AMS.
- Cover, T. M. & Thomas, J. A. (2006). *Elements of Information Theory*,
  2nd ed. Wiley. (Shannon/Rényi entropy, KL divergence.)
- Golub, G. H. & Van Loan, C. F. (2013). *Matrix Computations*, 4th ed.
  Johns Hopkins. (Cyclic Jacobi eigensolver.)

## Not this? Look next

- Need sheaf/connection Laplacians, exact heat flow e^(−tL), cohomology (ker L)? Use [coboundary-core](https://github.com/SuperInstance/coboundary-core) — this crate's graph Laplacian is its scalar-stalk case, diffusion here is explicit Euler only (respect dt < 2/λ_max).
- Need to *optimise* under a conserved total (projected gradient flow)? Use [si-gradient-flow](https://github.com/SuperInstance/si-gradient-flow); this crate declares/audits budgets (`Ledger`, `Law`, `Floor`), it does not descend an objective.
- Need a certified spectral-gap enclosure? Use [certified-spectral-gap](https://github.com/SuperInstance/certified-spectral-gap); `spectral_gap` here is a dense O(n³) Jacobi reading, not a residual certificate. Negative edge weights are assumed away, not checked.

## Goes with

Recipe: declare budget in `Ledger` → transforms move amounts → `Audit` reports drift against your tolerance; graph diffusion conserves total by construction, gap prices mixing. Companions: [entropy-codec](https://github.com/SuperInstance/entropy-codec) (entropy as a budget, redundancy R=L−H), [deadband-primitive](https://github.com/SuperInstance/deadband-primitive) (emit only on ≥width budget moves, bounded events), [flux-vm-core](https://github.com/SuperInstance/flux-vm-core) (fuel_used + fuel_remaining = budget, same conserved-ledger pattern). Errors are typed `LedgerError`; `Graph::diffuse` panics only on state/graph length mismatch.

## Help improve / expand

- Sparse diffusion/gap for 10⁵-vertex graphs (Lanczos/LOBPCG) keeping the conservation-by-construction property: done when total drift stays at rounding level in tests at stated n.
- Checked nonnegativity of weights (currently assumed): return a `LedgerError` variant, name it in docs.
- Exact/fixed-point audit mode: state the arithmetic; f64 tolerance audits must not be silently replaced.

## Related

- [coboundary-core](https://github.com/SuperInstance/coboundary-core) — the
  operator L = δᵀδ of which this crate's graph Laplacian is the scalar-stalk
  case; exact heat flow lives there.
- [entropy-codec](https://github.com/SuperInstance/entropy-codec) — entropy
  treated as a budget, codecs as transforms priced by redundancy.

MIT. Zero dependencies.
