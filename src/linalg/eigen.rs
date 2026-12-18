//! Cyclic complex Jacobi method for Hermitian matrices (ADR-05).

use super::{C64, Matrix};

const MAX_SWEEPS: usize = 60;

impl Matrix {
    /// Eigenvalues of a Hermitian matrix in ascending order.
    pub fn hermitian_eigenvalues(&self) -> Vec<f64> {
        assert!(self.is_hermitian(1e-9), "matrix is not Hermitian");
        let n = self.dim();
        let mut a = self.clone();
        for _ in 0..MAX_SWEEPS {
            let off_diagonal: f64 = (0..n)
                .flat_map(|r| (0..n).map(move |c| (r, c)))
                .filter(|(r, c)| r != c)
                .map(|(r, c)| a.get(r, c).norm_sqr())
                .sum();
            if off_diagonal < 1e-24 {
                break;
            }
            for p in 0..n {
                for q in p + 1..n {
                    rotate(&mut a, p, q);
                }
            }
        }
        let mut values: Vec<f64> = (0..n).map(|i| a.get(i, i).re).collect();
        values.sort_by(f64::total_cmp);
        values
    }
}

/// `A ← J† A J`, with `J` chosen to cancel entry `(p, q)`.
fn rotate(a: &mut Matrix, p: usize, q: usize) {
    let apq = a.get(p, q);
    let magnitude = apq.abs();
    if magnitude < 1e-15 {
        return;
    }
    let theta = (a.get(q, q).re - a.get(p, p).re) / (2.0 * magnitude);
    let t = theta.signum() / (theta.abs() + theta.hypot(1.0));
    let c = 1.0 / t.hypot(1.0);
    let s = t * c;
    // A phase makes the pivot real, then a real rotation removes it.
    let phase = C64::cis(-apq.arg());
    let (jpp, jpq) = (C64::real(c), C64::real(s));
    let (jqp, jqq) = (phase.scale(-s), phase.scale(c));
    for k in 0..a.dim() {
        let (x, y) = (a.get(k, p), a.get(k, q));
        a.set(k, p, x * jpp + y * jqp);
        a.set(k, q, x * jpq + y * jqq);
    }
    for k in 0..a.dim() {
        let (x, y) = (a.get(p, k), a.get(q, k));
        a.set(p, k, jpp.conj() * x + jqp.conj() * y);
        a.set(q, k, jpq.conj() * x + jqq.conj() * y);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{I, ZERO};
    use super::*;

    #[test]
    fn known_complex_spectrum() {
        let (two, five) = (C64::real(2.0), C64::real(5.0));
        let m = Matrix::from_rows(&[two, I, ZERO, -I, two, ZERO, ZERO, ZERO, five]);
        for (got, want) in m.hermitian_eigenvalues().iter().zip([1.0, 3.0, 5.0]) {
            assert!((got - want).abs() < 1e-10);
        }
    }

    #[test]
    fn dense_matrix_preserves_invariants() {
        let a = Matrix::from_fn(8, |r, c| {
            C64::new((3 * r + c) as f64 * 0.11, (r as f64 - c as f64) * 0.07)
        });
        let h = a.add(&a.dagger());
        let values = h.hermitian_eigenvalues();
        let sum: f64 = values.iter().sum();
        let squares: f64 = values.iter().map(|v| v * v).sum();
        assert!((sum - h.trace().re).abs() < 1e-9);
        assert!((squares - h.mul(&h).trace().re).abs() < 1e-8);
    }
}
