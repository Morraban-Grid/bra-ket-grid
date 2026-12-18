use super::Channel;
use super::local::Local;
use crate::linalg::C64;
use crate::linalg::{Matrix, ONE, ZERO};

pub const MAX_STATE_QUBITS: usize = 20;
pub const MAX_DENSITY_QUBITS: usize = 8;

/// A pure state.
#[derive(Clone, Debug)]
pub struct StateVector {
    qubits: usize,
    amps: Vec<C64>,
}

impl StateVector {
    /// `|0…0⟩`
    pub fn zero(qubits: usize) -> Self {
        assert!(
            (1..=MAX_STATE_QUBITS).contains(&qubits),
            "unsupported qubit count"
        );
        let mut amps = vec![ZERO; 1 << qubits];
        amps[0] = ONE;
        Self { qubits, amps }
    }

    pub fn qubits(&self) -> usize {
        self.qubits
    }

    pub fn amplitudes(&self) -> &[C64] {
        &self.amps
    }

    pub fn apply(&mut self, op: &Matrix, qubits: &[usize]) {
        let len = self.amps.len();
        Local::new(op, qubits, self.qubits).apply(&mut self.amps, 0, 1, len);
    }

    pub fn probabilities(&self) -> Vec<f64> {
        self.amps.iter().map(|a| a.norm_sqr()).collect()
    }
}

/// A possibly mixed state.
#[derive(Clone, Debug)]
pub struct DensityMatrix {
    qubits: usize,
    rho: Matrix,
}

impl DensityMatrix {
    /// `|0…0⟩⟨0…0|`
    pub fn zero(qubits: usize) -> Self {
        Self::from_pure(&StateVector::zero(qubits))
    }

    /// `|ψ⟩⟨ψ|`
    pub fn from_pure(psi: &StateVector) -> Self {
        assert!(psi.qubits <= MAX_DENSITY_QUBITS, "too many qubits");
        let a = &psi.amps;
        Self {
            qubits: psi.qubits,
            rho: Matrix::from_fn(a.len(), |r, c| a[r] * a[c].conj()),
        }
    }

    pub fn qubits(&self) -> usize {
        self.qubits
    }

    pub fn matrix(&self) -> &Matrix {
        &self.rho
    }

    /// `ρ ← U ρ U†`
    pub fn apply_unitary(&mut self, u: &Matrix, qubits: &[usize]) {
        self.rho = self.sandwich(u, qubits);
    }

    /// `ρ ← Σ_k K_k ρ K_k†`
    pub fn apply_channel(&mut self, channel: &Channel, qubit: usize) {
        let dim = self.rho.dim();
        self.rho = (channel.kraus().iter())
            .map(|k| self.sandwich(k, &[qubit]))
            .fold(Matrix::zeros(dim), |acc, term| acc.add(&term));
    }

    /// `A ρ A†`: `A` acts on every column and `conj(A)` on every row.
    fn sandwich(&self, a: &Matrix, qubits: &[usize]) -> Matrix {
        let conj = a.conj();
        let left = Local::new(a, qubits, self.qubits);
        let right = Local::new(&conj, qubits, self.qubits);
        let mut out = self.rho.clone();
        let d = out.dim();
        let data = out.entries_mut();
        for col in 0..d {
            left.apply(data, col, d, d);
        }
        for row in 0..d {
            right.apply(data, row * d, 1, d);
        }
        out
    }

    /// Born-rule probabilities of the computational basis.
    pub fn probabilities(&self) -> Vec<f64> {
        (0..self.rho.dim())
            .map(|i| self.rho.get(i, i).re.max(0.0))
            .collect()
    }
}
