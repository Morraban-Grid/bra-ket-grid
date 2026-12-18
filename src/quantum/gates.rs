//! Gate matrices. The first listed qubit is the least significant index bit.

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4};

use crate::linalg::{C64, I, Matrix, ONE, ZERO};

fn m2(a: C64, b: C64, c: C64, d: C64) -> Matrix {
    Matrix::from_rows(&[a, b, c, d])
}

pub fn h() -> Matrix {
    let r = C64::real(FRAC_1_SQRT_2);
    m2(r, r, r, -r)
}

pub fn x() -> Matrix {
    m2(ZERO, ONE, ONE, ZERO)
}

pub fn y() -> Matrix {
    m2(ZERO, -I, I, ZERO)
}

pub fn z() -> Matrix {
    m2(ONE, ZERO, ZERO, -ONE)
}

pub fn phase(theta: f64) -> Matrix {
    m2(ONE, ZERO, ZERO, C64::cis(theta))
}

pub fn s() -> Matrix {
    phase(FRAC_PI_2)
}

pub fn sdg() -> Matrix {
    phase(-FRAC_PI_2)
}

pub fn t() -> Matrix {
    phase(FRAC_PI_4)
}

pub fn tdg() -> Matrix {
    phase(-FRAC_PI_4)
}

pub fn rx(theta: f64) -> Matrix {
    let c = C64::real((theta / 2.0).cos());
    let s = C64::new(0.0, -(theta / 2.0).sin());
    m2(c, s, s, c)
}

pub fn ry(theta: f64) -> Matrix {
    let c = C64::real((theta / 2.0).cos());
    let s = C64::real((theta / 2.0).sin());
    m2(c, -s, s, c)
}

pub fn rz(theta: f64) -> Matrix {
    m2(C64::cis(-theta / 2.0), ZERO, ZERO, C64::cis(theta / 2.0))
}

/// Adds `controls` control qubits, which take the low index bits.
pub fn controlled(u: &Matrix, controls: u32) -> Matrix {
    let mask = (1usize << controls) - 1;
    Matrix::from_fn(u.dim() << controls, |r, c| {
        if r & mask == mask && c & mask == mask {
            u.get(r >> controls, c >> controls)
        } else if r == c {
            ONE
        } else {
            ZERO
        }
    })
}

pub fn swap() -> Matrix {
    Matrix::from_fn(4, |r, c| if c == [0, 2, 1, 3][r] { ONE } else { ZERO })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_gates_are_unitary() {
        let all = [
            h(),
            x(),
            y(),
            z(),
            s(),
            sdg(),
            t(),
            tdg(),
            rx(0.3),
            ry(1.7),
            rz(-2.1),
            phase(0.9),
            controlled(&x(), 1),
            controlled(&z(), 1),
            controlled(&x(), 2),
            swap(),
        ];
        for gate in all {
            assert!(gate.is_unitary(1e-12), "{gate:?}");
        }
    }

    #[test]
    fn identities() {
        assert!(h().mul(&z()).mul(&h()).approx_eq(&x(), 1e-12));
        assert!(t().mul(&t()).approx_eq(&s(), 1e-12));
        assert!(s().mul(&s()).approx_eq(&z(), 1e-12));
        assert!(s().mul(&sdg()).approx_eq(&Matrix::identity(2), 1e-12));
    }
}
