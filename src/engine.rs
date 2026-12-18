//! Lockstep ideal and noisy simulation (ADR-04), and noise sweeps.

use crate::circuit::Circuit;
use crate::error::{Error, Result};
use crate::metrics::{self, Metrics};
use crate::quantum::{
    Channel, ChannelKind, DensityMatrix, MAX_DENSITY_QUBITS, StateVector, readout_error,
};
use crate::sampling::SplitMix64;

pub const MAX_SHOTS: u64 = 10_000_000;
pub const MAX_SWEEP_POINTS: usize = 101;

#[derive(Clone, Debug)]
pub struct Config {
    /// Applied in order, after each gate, to every qubit the gate touched.
    pub noise: Vec<Channel>,
    /// Probability of misreading each measured bit.
    pub readout: f64,
    pub shots: u64,
    pub seed: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            noise: Vec::new(),
            readout: 0.0,
            shots: 1024,
            seed: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub label: String,
    pub metrics: Metrics,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub qubits: usize,
    /// The initial state, then one entry per gate.
    pub steps: Vec<Step>,
    pub ideal_probabilities: Vec<f64>,
    /// Includes gate noise and readout error.
    pub noisy_probabilities: Vec<f64>,
    pub bloch: Vec<[f64; 3]>,
    pub counts: Vec<u64>,
}

impl Report {
    pub fn last(&self) -> &Metrics {
        &self.steps[self.steps.len() - 1].metrics
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SweepPoint {
    pub channel: ChannelKind,
    pub p: f64,
    pub fidelity: f64,
    pub purity: f64,
}

fn check_size(circuit: &Circuit) -> Result<()> {
    if circuit.qubits() > MAX_DENSITY_QUBITS {
        return Err(Error::Invalid(format!(
            "noisy simulation supports up to {MAX_DENSITY_QUBITS} qubits, circuit has {}",
            circuit.qubits()
        )));
    }
    Ok(())
}

/// Evolves both states, calling `observe` initially and after each gate.
fn evolve(
    circuit: &Circuit,
    noise: &[Channel],
    mut observe: impl FnMut(&str, &DensityMatrix, &StateVector),
) -> (DensityMatrix, StateVector) {
    let mut ideal = StateVector::zero(circuit.qubits());
    let mut rho = DensityMatrix::zero(circuit.qubits());
    observe("init", &rho, &ideal);
    for op in circuit.ops() {
        ideal.apply(&op.matrix, &op.qubits);
        rho.apply_unitary(&op.matrix, &op.qubits);
        for &q in &op.qubits {
            for channel in noise {
                rho.apply_channel(channel, q);
            }
        }
        observe(&op.label, &rho, &ideal);
    }
    (rho, ideal)
}

pub fn run(circuit: &Circuit, config: &Config) -> Result<Report> {
    check_size(circuit)?;
    if !(0.0..=1.0).contains(&config.readout) {
        return Err(Error::Invalid("readout error must be in [0, 1]".into()));
    }
    if config.shots > MAX_SHOTS {
        return Err(Error::Invalid(format!("at most {MAX_SHOTS} shots")));
    }
    let mut steps = Vec::new();
    let (rho, ideal) = evolve(circuit, &config.noise, |label, rho, ideal| {
        steps.push(Step {
            label: label.to_string(),
            metrics: Metrics::compute(rho, ideal),
        });
    });
    let noisy = readout_error(&rho.probabilities(), config.readout);
    Ok(Report {
        qubits: circuit.qubits(),
        steps,
        ideal_probabilities: ideal.probabilities(),
        counts: SplitMix64::new(config.seed).sample(&noisy, config.shots),
        noisy_probabilities: noisy,
        bloch: (0..circuit.qubits())
            .map(|q| metrics::bloch(&rho, q))
            .collect(),
    })
}

/// Final fidelity and purity for `points` strengths in `[0, max]` per channel.
pub fn sweep(
    circuit: &Circuit,
    channels: &[ChannelKind],
    max: f64,
    points: usize,
) -> Result<Vec<SweepPoint>> {
    check_size(circuit)?;
    if !(max > 0.0 && max <= 1.0) {
        return Err(Error::Invalid("sweep maximum must be in (0, 1]".into()));
    }
    if !(2..=MAX_SWEEP_POINTS).contains(&points) {
        return Err(Error::Invalid(format!(
            "points must be in 2..={MAX_SWEEP_POINTS}"
        )));
    }
    let mut out = Vec::new();
    for &kind in channels {
        for i in 0..points {
            let p = max * i as f64 / (points - 1) as f64;
            let (rho, ideal) = evolve(circuit, &[Channel::new(kind, p)?], |_, _, _| {});
            out.push(SweepPoint {
                channel: kind,
                p,
                fidelity: metrics::fidelity(&rho, &ideal),
                purity: metrics::purity(&rho),
            });
        }
    }
    Ok(out)
}
