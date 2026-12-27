use conservation_core::{entropy, Graph, Ledger};
use std::time::Instant;

fn main() {
    // Deterministic values first — these must match on every machine.
    println!("path256_gap={:.10}", Graph::path(256).spectral_gap());
    println!("cycle256_gap={:.10}", Graph::cycle(256).spectral_gap());
    println!(
        "complete128_gap={:.10}",
        Graph::complete(128).spectral_gap()
    );
    println!(
        "uniform65536_entropy={}",
        entropy::shannon(&vec![1.0; 65536])
    );

    let g = Graph::cycle(1024);
    let mut x = vec![0.0; 1024];
    x[0] = 1024.0;
    for _ in 0..200 {
        g.diffuse(&mut x, 0.1);
    }
    let checksum: f64 = x
        .iter()
        .enumerate()
        .map(|(i, v)| (i as f64 + 1.0) * v)
        .sum();
    println!("diffuse1024_total={:.12}", x.iter().sum::<f64>());
    println!("diffuse1024_checksum={:.6}", checksum);

    // Throughput: 1M-part ledger audit (edge-conservation parity scale).
    let entries: Vec<(String, f64)> = (0..1_000_000).map(|i| (format!("q{i}"), 1.0)).collect();
    let ledger = Ledger::new(entries);
    let before = ledger.snapshot();
    let t = Instant::now();
    let mut conserved = false;
    for _ in 0..10 {
        conserved = ledger.audit(&before, 1e-9).conserved;
    }
    println!(
        "audit_1m_x10_ms={:.2} conserved={}",
        t.elapsed().as_secs_f64() * 1000.0,
        conserved
    );

    // Spectral gap timing at path-256 (Jacobi, dense).
    let t = Instant::now();
    let gap = Graph::path(256).spectral_gap();
    println!(
        "path256_gap_ms={:.2} gap={:.10}",
        t.elapsed().as_secs_f64() * 1000.0,
        gap
    );
}
