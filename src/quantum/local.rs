//! Application of a small operator to chosen qubits (ADR-03).

use crate::linalg::{C64, Matrix, ZERO};

/// A validated operator placement on an `n`-qubit register.
pub(super) struct Local<'a> {
    op: &'a Matrix,
    /// Index offset of each local basis state.
    offsets: Vec<usize>,
}

impl<'a> Local<'a> {
    pub fn new(op: &'a Matrix, qubits: &[usize], register: usize) -> Self {
        assert_eq!(op.dim(), 1 << qubits.len(), "operator size mismatch");
        for (i, &q) in qubits.iter().enumerate() {
            assert!(q < register, "qubit {q} out of range");
            assert!(!qubits[..i].contains(&q), "repeated qubit {q}");
        }
        let offsets = (0..op.dim())
            .map(|local| {
                (qubits.iter().enumerate())
                    .filter(|(bit, _)| local >> bit & 1 == 1)
                    .map(|(_, &q)| 1 << q)
                    .sum()
            })
            .collect();
        Self { op, offsets }
    }

    /// `v ← op v`, where `v[i]` is `data[start + i * stride]` and `v` has `len` entries.
    pub fn apply(&self, data: &mut [C64], start: usize, stride: usize, len: usize) {
        let mask = self.offsets[self.offsets.len() - 1];
        let mut input = vec![ZERO; self.offsets.len()];
        for base in (0..len).filter(|i| i & mask == 0) {
            for (slot, off) in input.iter_mut().zip(&self.offsets) {
                *slot = data[start + (base | off) * stride];
            }
            for (r, off) in self.offsets.iter().enumerate() {
                data[start + (base | off) * stride] = (input.iter().enumerate())
                    .fold(ZERO, |acc, (c, &v)| acc + self.op.get(r, c) * v);
            }
        }
    }
}
