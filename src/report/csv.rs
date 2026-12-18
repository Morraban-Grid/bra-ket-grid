use std::fmt::Write;

use crate::engine::{Report, SweepPoint};
use crate::metrics::Metrics;

/// One row per step. Labels come from validated gates and need no escaping.
pub fn run_csv(report: &Report) -> String {
    let mut out = format!("step,op,{}\n", Metrics::NAMES.join(","));
    for (i, step) in report.steps.iter().enumerate() {
        let values = step.metrics.values().map(|v| v.to_string()).join(",");
        let _ = writeln!(out, "{i},{},{values}", step.label);
    }
    out
}

pub fn sweep_csv(points: &[SweepPoint]) -> String {
    let mut out = String::from("channel,p,fidelity,purity\n");
    for s in points {
        let name = s.channel.name();
        let _ = writeln!(out, "{name},{},{},{}", s.p, s.fidelity, s.purity);
    }
    out
}
