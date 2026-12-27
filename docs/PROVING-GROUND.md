# Proving ground — 2026-12-26

`cargo run --release --example proving_ground`, ProArt (x86_64, WSL) and
Thor (aarch64). Deterministic values identical on both machines:

| quantity | value | parity source |
|---|---|---|
| path-256 spectral gap | 0.0001505963 | conservation-sheaf-flow 0.2.0 |
| cycle-256 spectral gap | 0.0006023626 | conservation-sheaf-flow 0.2.0 |
| complete-128 spectral gap | 128.0000000000 | conservation-sheaf-flow 0.2.0 |
| uniform-65536 entropy | 16 bits exactly | edge-conservation 0.2.0 |
| diffusion 1024-cycle ×200 steps, total | 1024.000000000000 | conservation-sheaf-flow 0.2.0 |
| diffusion checksum Σ(i+1)·xᵢ | 492198.798656 | both machines |

Throughput (single run, shared machines): 1M-part ledger audit ×10 —
ProArt 13.69 ms, Thor 12.67 ms. Path-256 spectral gap (dense Jacobi) —
ProArt 632.94 ms, Thor 329.66 ms.

The reinvention claim is parity, not speed: one zero-dependency core
reproduces the narrow originals' proving-ground numbers exactly.
