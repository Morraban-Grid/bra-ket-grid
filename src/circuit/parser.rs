//! The text format of `docs/07-specifications.md`.

use std::f64::consts::PI;
use std::str::FromStr;

use super::Circuit;
use crate::error::{Error, Result};

impl FromStr for Circuit {
    type Err = Error;

    fn from_str(source: &str) -> Result<Self> {
        let mut circuit = None;
        for (index, line) in source.lines().enumerate() {
            let code = line.split('#').next().unwrap_or_default();
            let mut words = code.split_whitespace();
            let Some(name) = words.next() else { continue };
            let args: Vec<&str> = words.collect();
            statement(&mut circuit, &name.to_lowercase(), &args).map_err(|e| Error::Parse {
                line: index + 1,
                message: e.to_string(),
            })?;
        }
        circuit.ok_or_else(|| Error::Parse {
            line: 0,
            message: "missing 'qubits N' declaration".into(),
        })
    }
}

fn statement(circuit: &mut Option<Circuit>, name: &str, args: &[&str]) -> Result<()> {
    let invalid = |m: &str| Error::Invalid(m.into());
    let integer = |s: &str| {
        s.parse::<usize>()
            .map_err(|_| Error::Invalid(format!("invalid integer '{s}'")))
    };
    if name == "qubits" {
        if circuit.is_some() {
            return Err(invalid("'qubits' declared twice"));
        }
        let [n] = args else {
            return Err(invalid("usage: qubits N"));
        };
        *circuit = Some(Circuit::new(integer(n)?)?);
        return Ok(());
    }
    let circuit = circuit
        .as_mut()
        .ok_or_else(|| invalid("'qubits N' must come first"))?;
    let (theta, targets) = if matches!(name, "rx" | "ry" | "rz" | "p") {
        let (first, rest) = args.split_first().ok_or_else(|| invalid("missing angle"))?;
        (Some(angle(first)?), rest)
    } else {
        (None, args)
    };
    let targets = (targets.iter().map(|s| integer(s))).collect::<Result<Vec<_>>>()?;
    circuit.push(name, theta, &targets)
}

/// A float, `pi`, `-pi/2`, `3*pi/4`, …
fn angle(s: &str) -> Result<f64> {
    let error = || Error::Invalid(format!("invalid angle '{s}'"));
    let number = |t: &str| t.parse::<f64>().map_err(|_| error());
    let value = match s.split_once("pi") {
        None => number(s)?,
        Some((head, tail)) => {
            let factor = match head {
                "" => 1.0,
                "-" => -1.0,
                _ => number(head.strip_suffix('*').ok_or_else(error)?)?,
            };
            let divisor = match tail {
                "" => 1.0,
                _ => number(tail.strip_prefix('/').ok_or_else(error)?)?,
            };
            factor * PI / divisor
        }
    };
    if value.is_finite() {
        Ok(value)
    } else {
        Err(error())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_comments_case_and_angles() {
        let c: Circuit = "# demo\nqubits 2\n\nH 0 # up\ncx 0 1\nrz -pi/2 1\n"
            .parse()
            .unwrap();
        assert_eq!((c.qubits(), c.ops().len()), (2, 3));
        assert_eq!(c.ops()[1].label, "cx 0 1");
        assert!((angle("3*pi/4").unwrap() - 0.75 * PI).abs() < 1e-15);
        assert_eq!(angle("0.5").unwrap(), 0.5);
    }

    #[test]
    fn rejects_bad_input() {
        for bad in [
            "",
            "h 0",
            "qubits 0",
            "qubits 99",
            "qubits 2\nqubits 2",
            "qubits 2\nfoo 0",
            "qubits 2\nh 2",
            "qubits 2\ncx 0 0",
            "qubits 2\ncx 0",
            "qubits 2\nrx 0",
            "qubits 2\nrx pi/0 0",
            "qubits 2\nrx 2pi 0",
        ] {
            assert!(bad.parse::<Circuit>().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn errors_name_the_line() {
        let error = "qubits 1\n\nfoo 0".parse::<Circuit>().unwrap_err();
        assert_eq!(error.to_string(), "line 3: unknown gate 'foo'");
    }
}
