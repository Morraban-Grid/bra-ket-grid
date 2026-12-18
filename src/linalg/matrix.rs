use super::{C64, ONE, ZERO};

/// Dense square complex matrix, row-major.
#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    dim: usize,
    data: Vec<C64>,
}

impl Matrix {
    pub fn zeros(dim: usize) -> Self {
        Self {
            dim,
            data: vec![ZERO; dim * dim],
        }
    }

    pub fn identity(dim: usize) -> Self {
        Self::from_fn(dim, |r, c| if r == c { ONE } else { ZERO })
    }

    pub fn from_fn(dim: usize, f: impl Fn(usize, usize) -> C64) -> Self {
        let data = (0..dim * dim).map(|i| f(i / dim, i % dim)).collect();
        Self { dim, data }
    }

    /// Row-major entries. Panics if the length is not a perfect square.
    pub fn from_rows(entries: &[C64]) -> Self {
        let dim = entries.len().isqrt();
        assert_eq!(dim * dim, entries.len(), "matrix must be square");
        Self {
            dim,
            data: entries.to_vec(),
        }
    }

    pub fn dim(&self) -> usize {
        self.dim
    }

    pub fn get(&self, r: usize, c: usize) -> C64 {
        self.data[r * self.dim + c]
    }

    pub fn set(&mut self, r: usize, c: usize, value: C64) {
        self.data[r * self.dim + c] = value;
    }

    /// Row-major storage.
    pub fn entries(&self) -> &[C64] {
        &self.data
    }

    pub(crate) fn entries_mut(&mut self) -> &mut [C64] {
        &mut self.data
    }

    pub fn add(&self, o: &Self) -> Self {
        assert_eq!(self.dim, o.dim, "dimension mismatch");
        Self::from_fn(self.dim, |r, c| self.get(r, c) + o.get(r, c))
    }

    pub fn sub(&self, o: &Self) -> Self {
        self.add(&o.scale(-1.0))
    }

    pub fn scale(&self, k: f64) -> Self {
        Self::from_fn(self.dim, |r, c| self.get(r, c).scale(k))
    }

    pub fn mul(&self, o: &Self) -> Self {
        assert_eq!(self.dim, o.dim, "dimension mismatch");
        Self::from_fn(self.dim, |r, c| {
            (0..self.dim).fold(ZERO, |acc, k| acc + self.get(r, k) * o.get(k, c))
        })
    }

    pub fn conj(&self) -> Self {
        Self::from_fn(self.dim, |r, c| self.get(r, c).conj())
    }

    /// Conjugate transpose.
    pub fn dagger(&self) -> Self {
        Self::from_fn(self.dim, |r, c| self.get(c, r).conj())
    }

    /// `self ⊗ o`; `o` takes the least significant index bits.
    pub fn kron(&self, o: &Self) -> Self {
        let m = o.dim;
        Self::from_fn(self.dim * m, |r, c| {
            self.get(r / m, c / m) * o.get(r % m, c % m)
        })
    }

    pub fn trace(&self) -> C64 {
        (0..self.dim).fold(ZERO, |acc, i| acc + self.get(i, i))
    }

    pub fn approx_eq(&self, o: &Self, tolerance: f64) -> bool {
        self.dim == o.dim
            && (self.data.iter().zip(&o.data)).all(|(&a, &b)| (a - b).abs() <= tolerance)
    }

    pub fn is_unitary(&self, tolerance: f64) -> bool {
        self.dagger()
            .mul(self)
            .approx_eq(&Self::identity(self.dim), tolerance)
    }

    pub fn is_hermitian(&self, tolerance: f64) -> bool {
        self.approx_eq(&self.dagger(), tolerance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kron_puts_right_factor_in_low_bit() {
        let x = Matrix::from_rows(&[ZERO, ONE, ONE, ZERO]);
        let ix = Matrix::identity(2).kron(&x);
        assert_eq!(ix.get(0, 1), ONE);
        assert_eq!(ix.get(2, 3), ONE);
        assert_eq!(ix.get(0, 2), ZERO);
        assert!(ix.mul(&ix).approx_eq(&Matrix::identity(4), 0.0));
    }
}
