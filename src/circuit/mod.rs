//! Circuit model.

mod parser;

use crate::error::{Error, Result};
use crate::linalg::Matrix;
use crate::quantum::{MAX_STATE_QUBITS, gates};

#[derive(Clone, Debug)]
pub struct Operation {
    pub label: String,
    pub matrix: Matrix,
    pub qubits: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Circuit {
    qubits: usize,
    ops: Vec<Operation>,
}

impl Circuit {
    pub fn new(qubits: usize) -> Result<Self> {
        if (1..=MAX_STATE_QUBITS).contains(&qubits) {
            Ok(Self {
                qubits,
                ops: Vec::new(),
            })
        } else {
            Err(Error::Invalid(format!(
                "qubit count must be in 1..={MAX_STATE_QUBITS}, got {qubits}"
            )))
        }
    }

    pub fn qubits(&self) -> usize {
        self.qubits
    }

    pub fn ops(&self) -> &[Operation] {
        &self.ops
    }

    /// Appends a gate by name, with an angle for rotation gates.
    pub fn push(&mut self, name: &str, angle: Option<f64>, qubits: &[usize]) -> Result<()> {
        let (matrix, arity) = gate(name, angle)?;
        if qubits.len() != arity {
            return Err(Error::Invalid(format!(
                "'{name}' takes {arity} qubit(s), got {}",
                qubits.len()
            )));
        }
        for (i, &q) in qubits.iter().enumerate() {
            if q >= self.qubits {
                return Err(Error::Invalid(format!("qubit {q} out of range")));
            }
            if qubits[..i].contains(&q) {
                return Err(Error::Invalid(format!("repeated qubit {q}")));
            }
        }
        let mut label = name.to_string();
        if let Some(a) = angle {
            label += &format!("({a:.4})");
        }
        for q in qubits {
            label += &format!(" {q}");
        }
        self.ops.push(Operation {
            label,
            matrix,
            qubits: qubits.to_vec(),
        });
        Ok(())
    }
}

/// Matrix and qubit count of a named gate.
fn gate(name: &str, angle: Option<f64>) -> Result<(Matrix, usize)> {
    let theta = || {
        angle
            .filter(|a| a.is_finite())
            .ok_or_else(|| Error::Invalid(format!("'{name}' needs a finite angle")))
    };
    Ok(match name {
        "h" => (gates::h(), 1),
        "x" => (gates::x(), 1),
        "y" => (gates::y(), 1),
        "z" => (gates::z(), 1),
        "s" => (gates::s(), 1),
        "sdg" => (gates::sdg(), 1),
        "t" => (gates::t(), 1),
        "tdg" => (gates::tdg(), 1),
        "rx" => (gates::rx(theta()?), 1),
        "ry" => (gates::ry(theta()?), 1),
        "rz" => (gates::rz(theta()?), 1),
        "p" => (gates::phase(theta()?), 1),
        "cx" => (gates::controlled(&gates::x(), 1), 2),
        "cz" => (gates::controlled(&gates::z(), 1), 2),
        "swap" => (gates::swap(), 2),
        "ccx" => (gates::controlled(&gates::x(), 2), 3),
        _ => return Err(Error::Invalid(format!("unknown gate '{name}'"))),
    })
}
