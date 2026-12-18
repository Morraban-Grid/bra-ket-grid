//! Physics behaviour and user stories, through the public library.

use std::f64::consts::FRAC_1_SQRT_2;

use bra_ket_grid::circuit::Circuit;
use bra_ket_grid::engine::{Config, run, sweep};
use bra_ket_grid::linalg::Matrix;
use bra_ket_grid::metrics;
use bra_ket_grid::quantum::{Channel, ChannelKind, DensityMatrix, StateVector, gates};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-10, "{a} != {b}");
}

fn circuit(source: &str) -> Circuit {
    source.parse().unwrap()
}

fn bell() -> Circuit {
    circuit("qubits 2\nh 0\ncx 0 1\n")
}

fn noisy(kind: ChannelKind, p: f64) -> Config {
    Config {
        noise: vec![Channel::new(kind, p).unwrap()],
        ..Config::default()
    }
}

#[test]
fn bell_state() {
    let mut psi = StateVector::zero(2);
    psi.apply(&gates::h(), &[0]);
    psi.apply(&gates::controlled(&gates::x(), 1), &[0, 1]);
    let a = psi.amplitudes();
    close(a[0].re, FRAC_1_SQRT_2);
    close(a[3].re, FRAC_1_SQRT_2);
    close(a[1].norm_sqr() + a[2].norm_sqr(), 0.0);
}

#[test]
fn cx_respects_control_and_target() {
    let report = run(&circuit("qubits 3\nx 2\ncx 2 0\n"), &Config::default()).unwrap();
    close(report.ideal_probabilities[0b101], 1.0);
}

#[test]
fn local_application_matches_kronecker_product() {
    let id = Matrix::identity(2);
    let mut start = StateVector::zero(3);
    for q in 0..3 {
        start.apply(&gates::h(), &[q]);
        start.apply(&gates::rz(0.4 + q as f64), &[q]);
    }
    for target in 0..3 {
        let factor = |q: usize| {
            if q == target {
                gates::ry(0.8)
            } else {
                id.clone()
            }
        };
        let full = factor(2).kron(&factor(1)).kron(&factor(0));

        let mut local = start.clone();
        local.apply(&gates::ry(0.8), &[target]);
        let mut global = start.clone();
        global.apply(&full, &[0, 1, 2]);
        for (a, b) in local.amplitudes().iter().zip(global.amplitudes()) {
            assert!((*a - *b).abs() < 1e-12);
        }

        let mut rho = DensityMatrix::from_pure(&start);
        rho.apply_unitary(&gates::ry(0.8), &[target]);
        let expected = full
            .mul(DensityMatrix::from_pure(&start).matrix())
            .mul(&full.dagger());
        assert!(rho.matrix().approx_eq(&expected, 1e-12));
    }
}

#[test]
fn noiseless_run_stays_ideal() {
    let report = run(&bell(), &Config::default()).unwrap();
    assert_eq!(report.steps.len(), 3);
    for step in &report.steps {
        let m = step.metrics;
        close(m.trace, 1.0);
        close(m.purity, 1.0);
        close(m.fidelity, 1.0);
        close(m.trace_distance, 0.0);
        assert!(m.entropy < 1e-8);
    }
}

#[test]
fn noise_degrades_but_preserves_trace() {
    let report = run(&bell(), &noisy(ChannelKind::Depolarizing, 0.1)).unwrap();
    let m = report.last();
    close(m.trace, 1.0);
    assert!(m.purity < 1.0 && m.fidelity < 1.0 && m.entropy > 0.0);
}

#[test]
fn trace_distance_respects_bounds() {
    // Fuchs–van de Graaf inequalities for a pure reference state.
    for kind in ChannelKind::ALL {
        let report = run(&bell(), &noisy(kind, 0.15)).unwrap();
        let m = report.last();
        assert!(m.trace_distance >= 1.0 - m.fidelity - 1e-10, "{kind:?}");
        assert!(m.trace_distance <= (1.0 - m.fidelity).sqrt() + 1e-10);
        assert!(m.tv_distance <= m.trace_distance + 1e-10);
    }
}

#[test]
fn full_depolarizing_gives_the_maximally_mixed_qubit() {
    let mut rho = DensityMatrix::zero(1);
    rho.apply_channel(&Channel::new(ChannelKind::Depolarizing, 1.0).unwrap(), 0);
    close(metrics::purity(&rho), 0.5);
    close(metrics::entropy(&rho), 1.0);
}

#[test]
fn channels_shrink_the_bloch_vector() {
    let after = |prepare: &[Matrix], kind, p| {
        let mut rho = DensityMatrix::zero(1);
        for gate in prepare {
            rho.apply_unitary(gate, &[0]);
        }
        rho.apply_channel(&Channel::new(kind, p).unwrap(), 0);
        metrics::bloch(&rho, 0)
    };
    let p = 0.3;
    let plus = [gates::h()];
    let one = [gates::x()];
    close(after(&plus, ChannelKind::PhaseFlip, p)[0], 1.0 - 2.0 * p);
    close(
        after(&plus, ChannelKind::PhaseDamping, p)[0],
        (1.0 - p).sqrt(),
    );
    close(after(&plus, ChannelKind::Depolarizing, p)[0], 1.0 - p);
    close(after(&one, ChannelKind::BitFlip, p)[2], 2.0 * p - 1.0);
    close(
        after(&one, ChannelKind::AmplitudeDamping, p)[2],
        2.0 * p - 1.0,
    );
    // S|+⟩ points along +Y.
    close(
        after(&[gates::h(), gates::s()], ChannelKind::BitFlip, 0.0)[1],
        1.0,
    );
}

#[test]
fn readout_error_only_affects_measurement() {
    let config = Config {
        readout: 0.1,
        ..Config::default()
    };
    let report = run(&bell(), &config).unwrap();
    close(report.last().fidelity, 1.0);
    close(report.noisy_probabilities[1], 0.09);
}

#[test]
fn same_seed_same_report() {
    let config = Config {
        seed: 9,
        shots: 500,
        ..noisy(ChannelKind::BitFlip, 0.1)
    };
    let first = run(&bell(), &config).unwrap();
    assert_eq!(first, run(&bell(), &config).unwrap());
    assert_eq!(first.counts.iter().sum::<u64>(), 500);
}

#[test]
fn sweep_starts_ideal_and_covers_every_channel() {
    let points = sweep(&bell(), &ChannelKind::ALL, 0.2, 3).unwrap();
    assert_eq!(points.len(), 15);
    for chunk in points.chunks(3) {
        close(chunk[0].fidelity, 1.0);
        assert!(chunk[2].purity < 1.0);
    }
}

#[test]
fn out_of_range_configuration_is_rejected() {
    let bad = |config: Config| assert!(run(&bell(), &config).is_err());
    bad(Config {
        readout: 1.5,
        ..Config::default()
    });
    bad(Config {
        shots: u64::MAX,
        ..Config::default()
    });
    assert!(run(&Circuit::new(9).unwrap(), &Config::default()).is_err());
    assert!(sweep(&bell(), &ChannelKind::ALL, 0.0, 3).is_err());
    assert!(sweep(&bell(), &ChannelKind::ALL, 0.1, 1).is_err());
}
