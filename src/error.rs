use std::fmt;

#[derive(Debug)]
pub enum VigilError {
    Io(std::io::Error),
    Parse(String),
    ZeroDelta
}

impl fmt::Display for VigilError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            VigilError::Io(e) => write!(f, "IO error: {}", e),
            VigilError::Parse(msg) => write!(f, "parse error: {}", msg),
            VigilError::ZeroDelta => write!(f, "division by zero error"),
        }
    }
}

impl std::error::Error for VigilError {}

impl From<std::io::Error> for VigilError {
    fn from(e: std::io::Error) -> Self {
        VigilError::Io(e)
    }
}