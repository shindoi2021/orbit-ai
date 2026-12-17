// Modified by Orbit AI from smly/RiichiEnv 0.4.8 (Apache-2.0). Standalone Rust subset.
#[derive(Debug, thiserror::Error)]
pub enum RiichiError {
    /// Parse error for tile strings or hand strings
    #[error("Parse error on '{input}': {message}")]
    Parse { input: String, message: String },
    /// Validation error for action construction or encoding
    #[error("Invalid action: {message}")]
    InvalidAction { message: String },
    /// Game state inconsistency (e.g. replay desync)
    #[error("Invalid state: {message}")]
    InvalidState { message: String },
    /// Serialization or deserialization failure
    #[error("Serialization error: {message}")]
    Serialization { message: String },
}

pub type RiichiResult<T> = Result<T, RiichiError>;
