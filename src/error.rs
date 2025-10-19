use std::fmt;
use arrow::error::ArrowError;

#[derive(Debug)]
pub enum VelocityError {
    ArrowError(ArrowError),
    Internal(String),
    Plan(String),
    Execution(String),
    NotSupported(String),
}

impl fmt::Display for VelocityError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            VelocityError::ArrowError(e) => write!(f, "Arrow error: {}", e),
            VelocityError::Internal(msg) => write!(f, "Internal error: {}", msg),
            VelocityError::Plan(msg) => write!(f, "Plan error: {}", msg),
            VelocityError::Execution(msg) => write!(f, "Execution error: {}", msg),
            VelocityError::NotSupported(msg) => write!(f, "Not supported: {}", msg),
        }
    }
}

impl std::error::Error for VelocityError {}

impl From<ArrowError> for VelocityError {
    fn from(err: ArrowError) -> Self {
        VelocityError::ArrowError(err)
    }
}

pub type Result<T> = std::result::Result<T, VelocityError>;