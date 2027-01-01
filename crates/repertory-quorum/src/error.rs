//! Typed errors.

use std::fmt;

/// Every way the quorum can refuse.
#[derive(Debug, Clone, PartialEq)]
pub enum QuorumError {
    /// There were no weights to tally.
    EmptyWeights,
    /// The weights and the voices are not the same length.
    LengthMismatch {
        /// How many weights there were.
        weights: usize,
        /// How many voices there were.
        voices: usize,
    },
    /// The weight is bigger than a cell holds.
    AmplitudeTooLarge {
        /// The weight that was refused.
        weight: i16,
    },
    /// The voice that was named is not one of the weights.
    UnknownVoice {
        /// The voice that was named.
        index: usize,
    },
    /// The doubt threshold is not a number between zero and one.
    InvalidThreshold {
        /// The threshold that was refused.
        value: f64,
    },
}

impl fmt::Display for QuorumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QuorumError::EmptyWeights => write!(f, "there are no weights to tally"),
            QuorumError::LengthMismatch { weights, voices } => {
                write!(f, "{weights} weights but {voices} voices")
            }
            QuorumError::AmplitudeTooLarge { weight } => {
                write!(f, "a cell holds -63 to 63, got {weight}")
            }
            QuorumError::UnknownVoice { index } => write!(f, "there is no voice {index}"),
            QuorumError::InvalidThreshold { value } => {
                write!(
                    f,
                    "the doubt threshold must be between 0 and 1, got {value}"
                )
            }
        }
    }
}

impl std::error::Error for QuorumError {}
