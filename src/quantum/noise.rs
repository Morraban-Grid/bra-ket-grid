//! Kraus channels and classical readout error. See `docs/06-design.md`.

use std::str::FromStr;

use super::gates;
use crate::error::{Error, Result};
use crate::linalg::{C64, Matrix, ZERO};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelKind {
    BitFlip,
    PhaseFlip,
    Depolarizing,
    AmplitudeDamping,
    PhaseDamping,
}

impl ChannelKind {
    pub const ALL: [Self; 5] = [
        Self::BitFlip,
        Self::PhaseFlip,
        Self::Depolarizing,
        Self::AmplitudeDamping,
        Self::PhaseDamping,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::BitFlip => "bit_flip",
            Self::PhaseFlip => "phase_flip",
            Self::Depolarizing => "depolarizing",
            Self::AmplitudeDamping => "amplitude_damping",
            Self::PhaseDamping => "phase_damping",
        }
    }
}

impl FromStr for ChannelKind {
    type Err = Error;

    fn from_str(name: &str) -> Result<Self> {
        (Self::ALL.into_iter())
            .find(|k| k.name() == name)
            .ok_or_else(|| Error::Invalid(format!("unknown noise channel '{name}'")))
    }
}

/// A single-qubit noise channel with strength `p` in `[0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Channel {
    kind: ChannelKind,
    p: f64,
}

impl Channel {
    pub fn new(kind: ChannelKind, p: f64) -> Result<Self> {
        if (0.0..=1.0).contains(&p) {
            Ok(Self { kind, p })
        } else {
            Err(Error::Invalid(format!(
                "probability must be in [0, 1], got {p}"
            )))
        }
    }

    pub fn kind(&self) -> ChannelKind {
        self.kind
    }

    pub fn probability(&self) -> f64 {
        self.p
    }

    pub fn kraus(&self) -> Vec<Matrix> {
        let p = self.p;
        let diag = |a: f64, b: f64| Matrix::from_rows(&[C64::real(a), ZERO, ZERO, C64::real(b)]);
        let keep = |weight: f64| Matrix::identity(2).scale(weight.sqrt());
        match self.kind {
            ChannelKind::BitFlip => vec![keep(1.0 - p), gates::x().scale(p.sqrt())],
            ChannelKind::PhaseFlip => vec![keep(1.0 - p), gates::z().scale(p.sqrt())],
            ChannelKind::Depolarizing => {
                let w = (p / 4.0).sqrt();
                vec![
                    keep(1.0 - 0.75 * p),
                    gates::x().scale(w),
                    gates::y().scale(w),
                    gates::z().scale(w),
                ]
            }
            ChannelKind::AmplitudeDamping => {
                let decay = Matrix::from_rows(&[ZERO, C64::real(p.sqrt()), ZERO, ZERO]);
                vec![diag(1.0, (1.0 - p).sqrt()), decay]
            }
            ChannelKind::PhaseDamping => {
                vec![diag(1.0, (1.0 - p).sqrt()), diag(0.0, p.sqrt())]
            }
        }
    }
}

impl FromStr for Channel {
    type Err = Error;

    /// `name:probability`, e.g. `depolarizing:0.01`.
    fn from_str(s: &str) -> Result<Self> {
        let (name, p) = s
            .split_once(':')
            .ok_or_else(|| Error::Invalid(format!("expected NAME:P, got '{s}'")))?;
        let p = p
            .parse()
            .map_err(|_| Error::Invalid(format!("invalid probability '{p}'")))?;
        Self::new(name.parse()?, p)
    }
}

/// Flips each measured bit independently with probability `p`.
pub fn readout_error(probabilities: &[f64], p: f64) -> Vec<f64> {
    let mut out = probabilities.to_vec();
    let mut bit = 1;
    while bit < out.len() {
        for i in (0..out.len()).filter(|i| i & bit == 0) {
            let (a, b) = (out[i], out[i | bit]);
            out[i] = (1.0 - p) * a + p * b;
            out[i | bit] = p * a + (1.0 - p) * b;
        }
        bit <<= 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kraus_operators_preserve_trace() {
        for kind in ChannelKind::ALL {
            for p in [0.0, 0.2, 1.0] {
                let sum = (Channel::new(kind, p).unwrap().kraus().iter())
                    .fold(Matrix::zeros(2), |acc, k| acc.add(&k.dagger().mul(k)));
                assert!(sum.approx_eq(&Matrix::identity(2), 1e-12), "{kind:?} {p}");
            }
        }
    }

    #[test]
    fn parsing() {
        let c: Channel = "bit_flip:0.25".parse().unwrap();
        assert_eq!((c.kind(), c.probability()), (ChannelKind::BitFlip, 0.25));
        for bad in [
            "bit_flip",
            "no:0.1",
            "bit_flip:2",
            "bit_flip:x",
            "bit_flip:NaN",
        ] {
            assert!(bad.parse::<Channel>().is_err(), "{bad}");
        }
    }

    #[test]
    fn readout_mixes_each_bit() {
        let out = readout_error(&[1.0, 0.0, 0.0, 0.0], 0.1);
        for (got, want) in out.iter().zip([0.81, 0.09, 0.09, 0.01]) {
            assert!((got - want).abs() < 1e-12);
        }
    }
}
