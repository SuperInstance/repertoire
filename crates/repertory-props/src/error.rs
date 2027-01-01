//! Typed errors.

use std::fmt;

/// Every way the props can refuse.
#[derive(Debug, Clone, PartialEq)]
pub enum PropsError {
    /// The harness has no verification commands.
    NoVerification,
    /// A verification command is empty.
    EmptyCommand,
    /// The harness has no name.
    EmptyHarness,
    /// The sandbox refused.
    Sandbox {
        /// What the sandbox said.
        message: String,
    },
}

impl fmt::Display for PropsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PropsError::NoVerification => {
                write!(f, "the harness has no verification commands")
            }
            PropsError::EmptyCommand => write!(f, "a verification command is empty"),
            PropsError::EmptyHarness => write!(f, "the harness has no name"),
            PropsError::Sandbox { message } => write!(f, "the sandbox refused: {message}"),
        }
    }
}

impl std::error::Error for PropsError {}
