use std::fmt::Write;

use super::bitstring;
use crate::engine::{Config, Report, SweepPoint};

const BAR: usize = 30;
/// Longer tables are cut to keep the summary readable.
const MAX_ROWS: usize = 32;

fn bar(value: f64) -> String {
    let filled = (value.clamp(0.0, 1.0) * BAR as f64).round() as usize;
    format!("{}{}", "█".repeat(filled), "░".repeat(BAR - filled))
}

pub fn run_summary(report: &Report, config: &Config) -> String {
    let n = report.qubits;
    let noise: Vec<String> = (config.noise.iter())
        .map(|c| format!("{}:{}", c.kind().name(), c.probability()))
        .collect();
    let noise = if noise.is_empty() {
        "none".into()
    } else {
        noise.join(" ")
    };
    let mut out = format!(
        "qubits {n}  gates {}  shots {}  seed {}\nnoise: {noise}  readout: {}\n\n",
        report.steps.len() - 1,
        config.shots,
        config.seed,
        config.readout
    );
    let width = n.max(5);
    let _ = writeln!(
        out,
        "{:>width$}   ideal   noisy  {:<BAR$}  counts",
        "state", "noisy distribution"
    );
    let rows: Vec<usize> = (0..report.counts.len())
        .filter(|&i| report.ideal_probabilities[i] > 1e-9 || report.noisy_probabilities[i] > 1e-9)
        .collect();
    for &i in rows.iter().take(MAX_ROWS) {
        let (p, q) = (report.ideal_probabilities[i], report.noisy_probabilities[i]);
        let _ = writeln!(
            out,
            "{:>width$}  {p:6.4}  {q:6.4}  {}  {:>6}",
            bitstring(i, n),
            bar(q),
            report.counts[i]
        );
    }
    if rows.len() > MAX_ROWS {
        let _ = writeln!(out, "… {} more states (see --json)", rows.len() - MAX_ROWS);
    }
    let _ = writeln!(
        out,
        "\n{:>4}  {:<12} {:>8}  {:>7}  {:>7}",
        "step", "gate", "fidelity", "purity", "entropy"
    );
    for (i, s) in report.steps.iter().enumerate() {
        let m = &s.metrics;
        let _ = writeln!(
            out,
            "{i:>4}  {:<12} {:8.5}  {:7.5}  {:7.5}",
            s.label, m.fidelity, m.purity, m.entropy
        );
    }
    let _ = writeln!(
        out,
        "\ntrace distance {:.5}   total variation {:.5}",
        report.last().trace_distance,
        report.last().tv_distance
    );
    out
}

pub fn sweep_summary(points: &[SweepPoint]) -> String {
    let mut out = format!(
        "{:<18} {:>6}  {:>8}  {:>7}  {}\n",
        "channel", "p", "fidelity", "purity", "fidelity"
    );
    for s in points {
        let _ = writeln!(
            out,
            "{:<18} {:6.3}  {:8.5}  {:7.5}  {}",
            s.channel.name(),
            s.p,
            s.fidelity,
            s.purity,
            bar(s.fidelity)
        );
    }
    out
}
