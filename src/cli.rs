//! Command line. The only module that touches the file system.

use std::fs;
use std::path::Path;
use std::str::FromStr;

use crate::circuit::Circuit;
use crate::engine::{self, Config};
use crate::error::{Error, Result};
use crate::quantum::ChannelKind;
use crate::report;

pub const USAGE: &str = "\
bra-ket-grid: few-qubit quantum simulator and noise engine

Usage:
  bra-ket-grid run   <file> [--noise NAME:P]... [--readout P] [--shots N] [--seed N]
                            [--json PATH] [--csv PATH] [--svg DIR]
  bra-ket-grid sweep <file> [--channel NAME]... [--max P] [--points N]
                            [--csv PATH] [--svg PATH]
  bra-ket-grid help

Channels: bit_flip, phase_flip, depolarizing, amplitude_damping, phase_damping
";

/// Command-line arguments split into one positional and `--option value` pairs.
struct Args {
    file: String,
    options: Vec<(String, String)>,
}

impl Args {
    fn parse(mut raw: impl Iterator<Item = String>, allowed: &[&str]) -> Result<Self> {
        let mut file = None;
        let mut options = Vec::new();
        while let Some(arg) = raw.next() {
            if arg.starts_with('-') {
                if !allowed.contains(&arg.as_str()) {
                    return Err(Error::Usage(format!("unknown option '{arg}'")));
                }
                let value = raw
                    .next()
                    .ok_or_else(|| Error::Usage(format!("{arg} needs a value")))?;
                options.push((arg, value));
            } else if file.is_none() {
                file = Some(arg);
            } else {
                return Err(Error::Usage(format!("unexpected argument '{arg}'")));
            }
        }
        Ok(Self {
            file: file.ok_or_else(|| Error::Usage("missing circuit file".into()))?,
            options,
        })
    }

    /// Every value given for `name`, parsed.
    fn all<T: FromStr>(&self, name: &str) -> Result<Vec<T>> {
        (self.options.iter())
            .filter(|(n, _)| n == name)
            .map(|(_, v)| {
                v.parse()
                    .map_err(|_| Error::Usage(format!("invalid value '{v}' for {name}")))
            })
            .collect()
    }

    /// The last value given for `name`.
    fn last<T: FromStr>(&self, name: &str) -> Result<Option<T>> {
        Ok(self.all(name)?.pop())
    }

    fn circuit(&self) -> Result<Circuit> {
        fs::read_to_string(&self.file)
            .map_err(|e| Error::Io(format!("cannot read {}: {e}", self.file)))?
            .parse()
    }
}

fn write(path: impl AsRef<Path>, content: &str) -> Result<()> {
    let path = path.as_ref();
    fs::write(path, content).map_err(|e| Error::Io(format!("cannot write {}: {e}", path.display())))
}

/// Executes a command and returns what to print.
pub fn run(mut raw: impl Iterator<Item = String>) -> Result<String> {
    match raw.next().as_deref() {
        Some("run") => simulate(raw),
        Some("sweep") => sweep(raw),
        Some("help" | "--help" | "-h") => Ok(USAGE.into()),
        Some(other) => Err(Error::Usage(format!("unknown command '{other}'"))),
        None => Err(Error::Usage("missing command".into())),
    }
}

fn simulate(raw: impl Iterator<Item = String>) -> Result<String> {
    let args = Args::parse(
        raw,
        &[
            "--noise",
            "--readout",
            "--shots",
            "--seed",
            "--json",
            "--csv",
            "--svg",
        ],
    )?;
    let defaults = Config::default();
    let config = Config {
        noise: args.all("--noise")?,
        readout: args.last("--readout")?.unwrap_or(defaults.readout),
        shots: args.last("--shots")?.unwrap_or(defaults.shots),
        seed: args.last("--seed")?.unwrap_or(defaults.seed),
    };
    let result = engine::run(&args.circuit()?, &config)?;
    if let Some(path) = args.last::<String>("--json")? {
        write(path, &report::run_json(&result, &config))?;
    }
    if let Some(path) = args.last::<String>("--csv")? {
        write(path, &report::run_csv(&result))?;
    }
    if let Some(dir) = args.last::<String>("--svg")? {
        fs::create_dir_all(&dir).map_err(|e| Error::Io(format!("cannot create {dir}: {e}")))?;
        let dir = Path::new(&dir);
        write(
            dir.join("probabilities.svg"),
            &report::probabilities_svg(&result),
        )?;
        write(dir.join("metrics.svg"), &report::metrics_svg(&result))?;
    }
    Ok(report::run_summary(&result, &config))
}

fn sweep(raw: impl Iterator<Item = String>) -> Result<String> {
    let args = Args::parse(raw, &["--channel", "--max", "--points", "--csv", "--svg"])?;
    let mut channels: Vec<ChannelKind> = args.all("--channel")?;
    if channels.is_empty() {
        channels = ChannelKind::ALL.to_vec();
    }
    let points = engine::sweep(
        &args.circuit()?,
        &channels,
        args.last("--max")?.unwrap_or(0.2),
        args.last("--points")?.unwrap_or(11),
    )?;
    if let Some(path) = args.last::<String>("--csv")? {
        write(path, &report::sweep_csv(&points))?;
    }
    if let Some(path) = args.last::<String>("--svg")? {
        write(path, &report::sweep_svg(&points))?;
    }
    Ok(report::sweep_summary(&points))
}
