//! Renderers. All are pure functions that return strings.

mod csv;
mod json;
mod svg;
mod terminal;

pub use csv::{run_csv, sweep_csv};
pub use json::run_json;
pub use svg::{metrics_svg, probabilities_svg, sweep_svg};
pub use terminal::{run_summary, sweep_summary};

/// Basis state label, highest qubit first.
pub fn bitstring(index: usize, qubits: usize) -> String {
    format!("{index:0qubits$b}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Config, run};

    #[test]
    fn exports_contain_every_step() {
        let circuit = "qubits 2\nh 0\ncx 0 1\n".parse().unwrap();
        let config = Config::default();
        let report = run(&circuit, &config).unwrap();
        assert_eq!(bitstring(1, 3), "001");
        assert_eq!(run_csv(&report).lines().count(), 4);
        let json = run_json(&report, &config);
        assert!(json.contains("\"op\":\"cx 0 1\"") && json.contains("\"qubits\":2"));
        for svg in [probabilities_svg(&report), metrics_svg(&report)] {
            assert!(svg.starts_with("<svg") && svg.ends_with("</svg>\n"));
        }
    }
}
