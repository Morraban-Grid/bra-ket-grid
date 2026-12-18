//! Figures of merit of a noisy state against the ideal one.

use crate::linalg::ZERO;
use crate::quantum::{DensityMatrix, StateVector};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub trace: f64,
    pub purity: f64,
    /// Von Neumann entropy in bits.
    pub entropy: f64,
    pub fidelity: f64,
    pub trace_distance: f64,
    pub tv_distance: f64,
}

impl Metrics {
    pub const NAMES: [&str; 6] = [
        "trace",
        "purity",
        "entropy",
        "fidelity",
        "trace_distance",
        "tv_distance",
    ];

    /// In the order of [`Self::NAMES`].
    pub fn values(&self) -> [f64; 6] {
        [
            self.trace,
            self.purity,
            self.entropy,
            self.fidelity,
            self.trace_distance,
            self.tv_distance,
        ]
    }

    pub fn compute(noisy: &DensityMatrix, ideal: &StateVector) -> Self {
        let rho = noisy.matrix();
        let difference = rho.sub(DensityMatrix::from_pure(ideal).matrix());
        let norm: f64 = (difference.hermitian_eigenvalues().iter())
            .map(|l| l.abs())
            .sum();
        Self {
            trace: rho.trace().re,
            purity: purity(noisy),
            entropy: entropy(noisy),
            fidelity: fidelity(noisy, ideal),
            trace_distance: 0.5 * norm,
            tv_distance: total_variation(&noisy.probabilities(), &ideal.probabilities()),
        }
    }
}

/// `Tr ρ²`, which for Hermitian `ρ` is its squared Frobenius norm.
pub fn purity(rho: &DensityMatrix) -> f64 {
    rho.matrix().entries().iter().map(|z| z.norm_sqr()).sum()
}

pub fn entropy(rho: &DensityMatrix) -> f64 {
    let sum: f64 = (rho.matrix().hermitian_eigenvalues().into_iter())
        .filter(|&l| l > 1e-12)
        .map(|l| -l * l.log2())
        .sum();
    sum.max(0.0)
}

/// `⟨ψ|ρ|ψ⟩`
pub fn fidelity(rho: &DensityMatrix, psi: &StateVector) -> f64 {
    let amps = psi.amplitudes();
    let mut sum = ZERO;
    for (r, a) in amps.iter().enumerate() {
        for (c, b) in amps.iter().enumerate() {
            sum += a.conj() * rho.matrix().get(r, c) * *b;
        }
    }
    sum.re
}

pub fn total_variation(p: &[f64], q: &[f64]) -> f64 {
    0.5 * p.iter().zip(q).map(|(a, b)| (a - b).abs()).sum::<f64>()
}

/// `(⟨X⟩, ⟨Y⟩, ⟨Z⟩)` of the reduced state of one qubit.
pub fn bloch(rho: &DensityMatrix, qubit: usize) -> [f64; 3] {
    assert!(qubit < rho.qubits(), "qubit out of range");
    let m = rho.matrix();
    let bit = 1 << qubit;
    let (mut x, mut y, mut z) = (0.0, 0.0, 0.0);
    for i in (0..m.dim()).filter(|i| i & bit == 0) {
        let off = m.get(i, i | bit);
        x += 2.0 * off.re;
        y -= 2.0 * off.im;
        z += m.get(i, i).re - m.get(i | bit, i | bit).re;
    }
    [x, y, z]
}
