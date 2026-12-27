# conservation-core

One conservation core, reinvented purpose-first from the 28 narrow
conservation crates in the SuperInstance estate
(see [synergy-brainstorming](https://github.com/SuperInstance/synergy-brainstorming)
COMBINATIONS.md).

Knowing the goal from the start, the whole subject is four questions:

1. **What is the budget?** — `Ledger`: named quantities and their total.
2. **What must hold?** — `Law`: γ + H = C, plus one-sided `Floor`s.
3. **How does it move?** — `Graph`: diffusion that conserves by
   construction, and the spectral gap λ₂ that prices the mixing.
4. **How spread out is it?** — `entropy`: Shannon/Rényi entropy, KL
   divergence, participation entropy.

Checkers, enforcers, guards, trackers, verifiers, spectral variants,
sheaf flow, edge audit — each was one of these four questions wearing a
different hat. Here they are one type each, zero dependencies. The narrow
crates stay published; they become examples and parity tests, not separate
surfaces to maintain. Dependent → independent → interdependent →
invisibly essential.

```toml
[dependencies]
conservation-core = "0.1"
```

```rust
use conservation_core::{Ledger, Graph};

let mut ledger = Ledger::new(vec![("gamma".into(), 3.0), ("h".into(), 4.0)]);
let before = ledger.snapshot();
ledger.transfer("gamma", "h", 1.5).unwrap();
assert!(ledger.audit(&before, 1e-12).conserved);

let g = Graph::cycle(64);
let mut x = vec![0.0; 64];
x[0] = 64.0;
for _ in 0..500 { g.diffuse(&mut x, 0.1); }
assert!((x.iter().sum::<f64>() - 64.0).abs() < 1e-9);
```

Parity with the narrow originals is tested, not claimed: path-256 spectral
gap 0.0001505963, cycle-256 0.0006023626, complete-128 exactly 128
(conservation-sheaf-flow 0.2.0 proving ground); uniform-65536 entropy
exactly 16 bits (edge-conservation 0.2.0).

MIT. Zero dependencies.

## Related

- [coboundary-core](https://github.com/SuperInstance/coboundary-core) — the Laplacian/diffusion operator this ledger's diffusion reading runs on
- [entropy-codec](https://github.com/SuperInstance/entropy-codec) — entropy treated as a budget, codecs as transforms
