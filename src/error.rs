use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// Wrong command line.
    Usage(String),
    /// Invalid circuit file.
    Parse {
        line: usize,
        message: String,
    },
    /// Well-formed input with unacceptable values.
    Invalid(String),
    Io(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Usage(_) => 2,
            _ => 1,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(m) => write!(f, "{m}\nrun 'bra-ket-grid help' for usage"),
            Self::Parse { line: 0, message } => write!(f, "{message}"),
            Self::Parse { line, message } => write!(f, "line {line}: {message}"),
            Self::Invalid(m) | Self::Io(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for Error {}
