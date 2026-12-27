use conservation_core::{entropy, Graph, Law, Ledger};

fn main() {
    // Budget + audit: the checker/guard/tracker job in five lines.
    let mut ledger = Ledger::new(vec![
        ("gamma".into(), 3.0),
        ("h".into(), 4.0),
        ("reserve".into(), 10.0),
    ]);
    let before = ledger.snapshot();
    ledger.transfer("reserve", "gamma", 2.0).unwrap();
    ledger.transfer("gamma", "h", 1.5).unwrap();
    let audit = ledger.audit(&before, 1e-12);
    println!(
        "total {} -> {}, drift {}, conserved {}",
        audit.total_before, audit.total_after, audit.drift, audit.conserved
    );

    // The law γ + H = C.
    let law = Law::new(3.5, 3.5);
    println!(
        "law constant {}, holds(2,5)={}",
        law.constant(),
        law.holds(2.0, 5.0, 1e-12)
    );

    // Diffusion conserves; spectral gap prices the mixing.
    let g = Graph::cycle(64);
    let mut x = vec![0.0; 64];
    x[0] = 64.0;
    for _ in 0..500 {
        g.diffuse(&mut x, 0.1);
    }
    println!(
        "diffused total {:.12}, spectral gap {:.10}, entropy {:.4} bits",
        x.iter().sum::<f64>(),
        g.spectral_gap(),
        entropy::shannon(&x)
    );
}
