// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use conservation_core::Ledger;
    let mut l = Ledger::new(vec![("gamma".into(), 3.0), ("h".into(), 4.0)]);
    let before = l.snapshot();
    l.transfer("gamma", "h", 1.0).unwrap();
    assert!(l.audit(&before, 1e-12).conserved);
}
