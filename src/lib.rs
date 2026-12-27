//! # conservation-core
//!
//! One conservation core, reinvented purpose-first from the 28 narrow
//! conservation crates in the SuperInstance estate (see
//! `SuperInstance/synergy-brainstorming` COMBINATIONS.md).
//!
//! Knowing the goal from the start, the whole subject is four questions:
//!
//! 1. **What is the budget?** — [`Ledger`]: named quantities and their total.
//! 2. **What must hold?** — [`Law`]: the two-term law γ + H = C, and
//!    one-sided floors for quantities that must not decrease.
//! 3. **How does it move?** — [`Graph`]: diffusion on a weighted graph,
//!    which conserves the total by construction, plus the spectral gap
//!    λ₂ that says how fast it mixes.
//! 4. **How spread out is it?** — [`entropy`]: Shannon/Rényi entropy and
//!    KL divergence, the information-side budget.
//!
//! Everything else in the old cluster — checkers, enforcers, guards,
//! trackers, verifiers, spectral variants, sheaf flow, edge audit — is one
//! of these four questions wearing a different hat. Here they are one type
//! each, zero dependencies, and the narrow crates become examples and
//! parity tests instead of separate surfaces.
//!
//! ```
//! use conservation_core::{Ledger, Law};
//!
//! let mut ledger = Ledger::new(vec![("gamma".into(), 3.0), ("h".into(), 4.0)]);
//! let before = ledger.snapshot();
//! ledger.transfer("gamma", "h", 1.5).unwrap();
//! let audit = ledger.audit(&before, 1e-12);
//! assert!(audit.conserved);
//! assert_eq!(Law::new(1.5, 5.5).constant(), 7.0);
//! ```

#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
use std::collections::HashMap;
use std::fmt;

/// A named set of quantities with a total — the budget.
///
/// Replaces the tracker/checker/guard/enforcer split: one ledger, snapshot
/// before a transform, [`Ledger::audit`] after.
#[derive(Clone, Debug)]
pub struct Ledger {
    names: Vec<String>,
    values: Vec<f64>,
    index: HashMap<String, usize>,
}

/// An immutable copy of a ledger's values at a point in time.
#[derive(Clone, Debug)]
pub struct Snapshot {
    values: Vec<f64>,
    total: f64,
}

/// The result of auditing a ledger against an earlier snapshot.
#[derive(Clone, Debug)]
pub struct Audit {
    pub total_before: f64,
    pub total_after: f64,
    /// total_after − total_before. Zero (within tolerance) = conserved.
    pub drift: f64,
    /// Largest per-quantity absolute change.
    pub max_abs_change: f64,
    pub conserved: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LedgerError {
    UnknownQuantity(String),
    DuplicateQuantity(String),
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LedgerError::UnknownQuantity(n) => write!(f, "unknown quantity: {n}"),
            LedgerError::DuplicateQuantity(n) => write!(f, "duplicate quantity: {n}"),
        }
    }
}
impl std::error::Error for LedgerError {}

impl Ledger {
    pub fn new(entries: Vec<(String, f64)>) -> Self {
        let mut names = Vec::with_capacity(entries.len());
        let mut values = Vec::with_capacity(entries.len());
        let mut index = HashMap::with_capacity(entries.len());
        for (name, value) in entries {
            index.insert(name.clone(), names.len());
            names.push(name);
            values.push(value);
        }
        Ledger {
            names,
            values,
            index,
        }
    }

    pub fn total(&self) -> f64 {
        self.values.iter().sum()
    }

    pub fn get(&self, name: &str) -> Option<f64> {
        self.index.get(name).map(|&i| self.values[i])
    }

    pub fn set(&mut self, name: &str, value: f64) -> Result<(), LedgerError> {
        match self.index.get(name) {
            Some(&i) => {
                self.values[i] = value;
                Ok(())
            }
            None => Err(LedgerError::UnknownQuantity(name.into())),
        }
    }

    /// Move `amount` from one quantity to another. Conserves the total
    /// exactly (same f64 added and subtracted).
    pub fn transfer(&mut self, from: &str, to: &str, amount: f64) -> Result<(), LedgerError> {
        let i = *self
            .index
            .get(from)
            .ok_or_else(|| LedgerError::UnknownQuantity(from.into()))?;
        let j = *self
            .index
            .get(to)
            .ok_or_else(|| LedgerError::UnknownQuantity(to.into()))?;
        self.values[i] -= amount;
        self.values[j] += amount;
        Ok(())
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            values: self.values.clone(),
            total: self.total(),
        }
    }

    /// Compare now against a snapshot. `tol` is the allowed absolute drift.
    pub fn audit(&self, before: &Snapshot, tol: f64) -> Audit {
        let total_after = self.total();
        let drift = total_after - before.total;
        let max_abs_change = self
            .values
            .iter()
            .zip(&before.values)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f64, f64::max);
        Audit {
            total_before: before.total,
            total_after,
            drift,
            max_abs_change,
            conserved: drift.abs() <= tol,
        }
    }

    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn values(&self) -> &[f64] {
        &self.values
    }
}

/// The two-term conservation law γ + H = C.
///
/// γ is what you spend, H is what remains structured, C is the budget.
/// One type covers conservation-law, fleet-conservation (γ + η = C),
/// lau-conservation-engine and the rhythm/music variants — they differ in
/// what γ and H *mean*, not in the arithmetic.
#[derive(Clone, Copy, Debug)]
pub struct Law {
    pub gamma: f64,
    pub h: f64,
}

impl Law {
    pub fn new(gamma: f64, h: f64) -> Self {
        Law { gamma, h }
    }

    pub fn constant(&self) -> f64 {
        self.gamma + self.h
    }

    /// Does a new (γ, H) pair still satisfy this law's constant?
    pub fn holds(&self, gamma: f64, h: f64, tol: f64) -> bool {
        (gamma + h - self.constant()).abs() <= tol
    }

    /// Drift of a new pair from the constant. Positive = budget created
    /// from nothing; negative = budget leaked.
    pub fn drift(&self, gamma: f64, h: f64) -> f64 {
        gamma + h - self.constant()
    }
}

/// A one-sided law: a quantity that must not decrease below a floor
/// (conservation-checker's budgets/energy/quotas).
#[derive(Clone, Copy, Debug)]
pub struct Floor {
    pub minimum: f64,
}

impl Floor {
    pub fn holds(&self, value: f64) -> bool {
        value >= self.minimum
    }

    /// How far below the floor, or 0 if holding.
    pub fn violation(&self, value: f64) -> f64 {
        (self.minimum - value).max(0.0)
    }
}

/// A weighted undirected graph: diffusion that conserves, and the spectral
/// gap that prices the mixing.
///
/// This is conservation-sheaf-flow with scalar stalks (per-edge weight =
/// restriction gain), conservation-spectral-* and spectral-conservation
/// reduced to the operator they all share: the graph Laplacian.
#[derive(Clone, Debug)]
pub struct Graph {
    pub n: usize,
    edges: Vec<(usize, usize, f64)>,
}

impl Graph {
    pub fn new(n: usize) -> Self {
        Graph {
            n,
            edges: Vec::new(),
        }
    }

    pub fn path(n: usize) -> Self {
        let mut g = Graph::new(n);
        for i in 0..n.saturating_sub(1) {
            g.add_edge(i, i + 1, 1.0);
        }
        g
    }

    pub fn cycle(n: usize) -> Self {
        let mut g = Graph::path(n);
        if n > 2 {
            g.add_edge(n - 1, 0, 1.0);
        }
        g
    }

    pub fn complete(n: usize) -> Self {
        let mut g = Graph::new(n);
        for i in 0..n {
            for j in (i + 1)..n {
                g.add_edge(i, j, 1.0);
            }
        }
        g
    }

    pub fn add_edge(&mut self, u: usize, v: usize, weight: f64) {
        assert!(u < self.n && v < self.n && u != v, "edge out of range");
        self.edges.push((u, v, weight));
    }

    pub fn edges(&self) -> &[(usize, usize, f64)] {
        &self.edges
    }

    /// One explicit diffusion step: x ← x − dt·Lx.
    ///
    /// Conserves Σx for any dt and any symmetric weights, because every
    /// edge moves the same amount out of one endpoint as into the other.
    pub fn diffuse(&self, x: &mut [f64], dt: f64) {
        assert_eq!(x.len(), self.n);
        let mut delta = vec![0.0; self.n];
        for &(u, v, w) in &self.edges {
            let flow = dt * w * (x[u] - x[v]);
            delta[u] -= flow;
            delta[v] += flow;
        }
        for i in 0..self.n {
            x[i] += delta[i];
        }
    }

    /// Dense Laplacian matrix (row-major). For spectral work at the scale
    /// these crates actually run (n ≤ a few thousand).
    pub fn laplacian(&self) -> Vec<f64> {
        let n = self.n;
        let mut l = vec![0.0; n * n];
        for &(u, v, w) in &self.edges {
            l[u * n + u] += w;
            l[v * n + v] += w;
            l[u * n + v] -= w;
            l[v * n + u] -= w;
        }
        l
    }

    /// All Laplacian eigenvalues, ascending, via cyclic Jacobi rotation.
    pub fn eigenvalues(&self) -> Vec<f64> {
        jacobi_eigenvalues(&self.laplacian(), self.n)
    }

    /// Spectral gap λ₂: the second-smallest Laplacian eigenvalue.
    /// Zero iff the graph is disconnected; larger = faster mixing.
    pub fn spectral_gap(&self) -> f64 {
        let ev = self.eigenvalues();
        if ev.len() < 2 {
            0.0
        } else {
            ev[1]
        }
    }

    /// The spectral-conservation invariant I = λ₂ + participation entropy
    /// of a distribution over vertices.
    pub fn invariant(&self, x: &[f64]) -> f64 {
        self.spectral_gap() + entropy::participation(x)
    }
}

/// Eigenvalues of a symmetric matrix by cyclic Jacobi sweeps.
/// Deterministic: same input, same output, on every machine.
pub fn jacobi_eigenvalues(matrix: &[f64], n: usize) -> Vec<f64> {
    assert_eq!(matrix.len(), n * n);
    let mut a = matrix.to_vec();
    for _sweep in 0..100 {
        let mut off = 0.0;
        for p in 0..n {
            for q in (p + 1)..n {
                off += a[p * n + q] * a[p * n + q];
            }
        }
        if off.sqrt() < 1e-13 {
            break;
        }
        for p in 0..n {
            for q in (p + 1)..n {
                let apq = a[p * n + q];
                if apq.abs() < 1e-15 {
                    continue;
                }
                let app = a[p * n + p];
                let aqq = a[q * n + q];
                let theta = 0.5 * (aqq - app) / apq;
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..n {
                    let akp = a[k * n + p];
                    let akq = a[k * n + q];
                    a[k * n + p] = c * akp - s * akq;
                    a[k * n + q] = s * akp + c * akq;
                }
                for k in 0..n {
                    let apk = a[p * n + k];
                    let aqk = a[q * n + k];
                    a[p * n + k] = c * apk - s * aqk;
                    a[q * n + k] = s * apk + c * aqk;
                }
            }
        }
    }
    let mut ev: Vec<f64> = (0..n).map(|i| a[i * n + i]).collect();
    ev.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    ev
}

/// The information-side budget: how spread out a distribution is, and how
/// far it has drifted from another. (edge-conservation's entropy/KL,
/// huffman-entropy's Shannon/Rényi, entropy-conservation's meta-law —
/// one module.)
pub mod entropy {
    /// Shannon entropy in bits of a count distribution.
    pub fn shannon(counts: &[f64]) -> f64 {
        let total: f64 = counts.iter().sum();
        if total <= 0.0 {
            return 0.0;
        }
        counts
            .iter()
            .filter(|&&c| c > 0.0)
            .map(|&c| {
                let p = c / total;
                -p * p.log2()
            })
            .sum()
    }

    /// Rényi entropy of order α, in bits. α = 1 is Shannon (limit).
    pub fn renyi(counts: &[f64], alpha: f64) -> f64 {
        let total: f64 = counts.iter().sum();
        if total <= 0.0 {
            return 0.0;
        }
        if (alpha - 1.0).abs() < 1e-12 {
            return shannon(counts);
        }
        let s: f64 = counts
            .iter()
            .filter(|&&c| c > 0.0)
            .map(|&c| (c / total).powf(alpha))
            .sum();
        s.log2() / (1.0 - alpha)
    }

    /// KL divergence D(p ‖ q) in bits. Inputs are distributions
    /// (need not be normalized; they are normalized here).
    pub fn kl(p: &[f64], q: &[f64]) -> f64 {
        assert_eq!(p.len(), q.len());
        let tp: f64 = p.iter().sum();
        let tq: f64 = q.iter().sum();
        p.iter()
            .zip(q)
            .filter(|(&pi, _)| pi > 0.0)
            .map(|(&pi, &qi)| {
                let (pi, qi) = (pi / tp, qi / tq);
                pi * (pi / qi).log2()
            })
            .sum()
    }

    /// Participation entropy: Shannon entropy of |x| normalized —
    /// how many vertices effectively hold the quantity.
    pub fn participation(x: &[f64]) -> f64 {
        let abs: Vec<f64> = x.iter().map(|v| v.abs()).collect();
        shannon(&abs)
    }
}

impl Ledger {
    /// Lego stud: worst conservation error vs `before` (0.0 = conserved).
    pub fn max_constraint_error(&self, before: &Snapshot) -> f64 {
        self.audit(before, 0.0).drift.abs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_conserves_exactly() {
        let mut l = Ledger::new(vec![("a".into(), 10.0), ("b".into(), 0.0)]);
        let before = l.snapshot();
        l.transfer("a", "b", 3.25).unwrap();
        let audit = l.audit(&before, 0.0);
        assert!(audit.conserved);
        assert_eq!(audit.drift, 0.0);
        assert_eq!(l.get("b"), Some(3.25));
    }

    #[test]
    fn audit_catches_a_leak() {
        let mut l = Ledger::new(vec![("a".into(), 10.0), ("b".into(), 5.0)]);
        let before = l.snapshot();
        l.set("a", 9.0).unwrap(); // budget destroyed
        let audit = l.audit(&before, 1e-12);
        assert!(!audit.conserved);
        assert_eq!(audit.drift, -1.0);
    }

    #[test]
    fn law_gamma_plus_h() {
        let law = Law::new(2.0, 5.0);
        assert_eq!(law.constant(), 7.0);
        assert!(law.holds(3.0, 4.0, 1e-12));
        assert_eq!(law.drift(3.0, 5.0), 1.0);
    }

    #[test]
    fn floor_one_sided() {
        let f = Floor { minimum: 1.0 };
        assert!(f.holds(1.0));
        assert_eq!(f.violation(0.25), 0.75);
        assert_eq!(f.violation(2.0), 0.0);
    }

    #[test]
    fn diffusion_conserves_total() {
        // Parity with conservation-sheaf-flow proving ground:
        // 1024-dim total conserved at exactly 1024 (to fp tolerance).
        let g = Graph::cycle(1024);
        let mut x = vec![0.0; 1024];
        x[0] = 1024.0;
        for _ in 0..200 {
            g.diffuse(&mut x, 0.1);
        }
        let total: f64 = x.iter().sum();
        assert!((total - 1024.0).abs() < 1e-9, "total={total}");
        assert!(x.iter().all(|&v| v >= 0.0));
    }

    #[test]
    fn spectral_gap_parity() {
        // Parity with conservation-sheaf-flow 0.2.0 proving-ground numbers.
        let path = Graph::path(256).spectral_gap();
        assert!((path - 0.0001505963).abs() < 1e-9, "path256 gap={path}");
        let cycle = Graph::cycle(256).spectral_gap();
        assert!((cycle - 0.0006023626).abs() < 1e-9, "cycle256 gap={cycle}");
        let complete = Graph::complete(128).spectral_gap();
        assert!((complete - 128.0).abs() < 1e-8, "K128 gap={complete}");
    }

    #[test]
    fn disconnected_graph_has_zero_gap() {
        let mut g = Graph::new(4);
        g.add_edge(0, 1, 1.0);
        g.add_edge(2, 3, 1.0);
        assert!(g.spectral_gap().abs() < 1e-10);
    }

    #[test]
    fn entropy_parity() {
        // Parity with edge-conservation 0.2.0: uniform-65536 = exactly 16 bits.
        let uniform = vec![1.0; 65536];
        assert_eq!(entropy::shannon(&uniform), 16.0);
        // KL known value: D([.5,.5] ‖ [.25,.75])
        let kl = entropy::kl(&[0.5, 0.5], &[0.25, 0.75]);
        let expected = 0.5 * (2.0f64).log2() + 0.5 * (2.0f64 / 3.0).log2();
        assert!((kl - expected).abs() < 1e-12);
        assert_eq!(entropy::kl(&[1.0, 2.0], &[2.0, 4.0]), 0.0);
        // Rényi α→1 limit and α=2 collision entropy of uniform-16 = 4 bits.
        assert!((entropy::renyi(&[1.0; 16], 2.0) - 4.0).abs() < 1e-12);
        assert!((entropy::renyi(&[1.0, 3.0], 1.0) - entropy::shannon(&[1.0, 3.0])).abs() < 1e-12);
    }

    #[test]
    fn invariant_combines_gap_and_participation() {
        let g = Graph::complete(8);
        let uniform = vec![1.0; 8];
        // λ₂(K8)=8, participation entropy of uniform-8 = 3 bits.
        assert!((g.invariant(&uniform) - 11.0).abs() < 1e-8);
    }
}
