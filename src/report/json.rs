//! JSON writer for the schema in `docs/07-specifications.md`.
//! Every string is a gate label or channel name, so none needs escaping.

use super::bitstring;
use crate::engine::{Config, Report};
use crate::metrics::Metrics;

fn number(x: f64) -> String {
    if x.is_finite() {
        x.to_string()
    } else {
        "null".into()
    }
}

fn join<T>(items: impl IntoIterator<Item = T>, f: impl FnMut(T) -> String) -> String {
    items.into_iter().map(f).collect::<Vec<_>>().join(",")
}

pub fn run_json(report: &Report, config: &Config) -> String {
    let n = report.qubits;
    let noise = join(&config.noise, |c| {
        let (name, p) = (c.kind().name(), number(c.probability()));
        format!(r#"{{"channel":"{name}","p":{p}}}"#)
    });
    let distribution = |p: &[f64]| {
        join(p.iter().enumerate(), |(i, &v)| {
            format!(r#""{}":{}"#, bitstring(i, n), number(v))
        })
    };
    let counts = join(
        report.counts.iter().enumerate().filter(|(_, c)| **c > 0),
        |(i, c)| format!(r#""{}":{c}"#, bitstring(i, n)),
    );
    let bloch = join(&report.bloch, |b| format!("[{}]", join(b, |&v| number(v))));
    let steps = join(report.steps.iter().enumerate(), |(i, s)| {
        let fields = join(Metrics::NAMES.iter().zip(s.metrics.values()), |(k, v)| {
            format!(r#""{k}":{}"#, number(v))
        });
        format!(r#"{{"step":{i},"op":"{}",{fields}}}"#, s.label)
    });
    format!(
        concat!(
            r#"{{"qubits":{},"noise":[{}],"readout_error":{},"shots":{},"seed":{},"#,
            r#""ideal_probabilities":{{{}}},"noisy_probabilities":{{{}}},"#,
            r#""counts":{{{}}},"bloch":[{}],"steps":[{}]}}"#,
            "\n"
        ),
        n,
        noise,
        number(config.readout),
        config.shots,
        config.seed,
        distribution(&report.ideal_probabilities),
        distribution(&report.noisy_probabilities),
        counts,
        bloch,
        steps,
    )
}
