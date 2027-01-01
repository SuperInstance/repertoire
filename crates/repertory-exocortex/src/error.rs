//! Typed errors.

use std::fmt;

/// Every way the exocortex can refuse.
#[derive(Debug, Clone, PartialEq)]
pub enum ExoError {
    /// The band is not a number between zero and one.
    InvalidBand {
        /// The band that was refused.
        band: f64,
    },
    /// The yaw time is zero.
    InvalidYaw {
        /// The yaw time that was refused.
        yaw_ms: u64,
    },
    /// The measurement is not a finite number.
    NonFiniteScore {
        /// The measurement that was refused.
        score: f64,
    },
    /// A field that must not be empty is empty.
    EmptyField {
        /// Where the field is.
        path: String,
    },
    /// The measurement of a judgment is outside zero and one.
    NoulOutOfRange {
        /// The measurement that was refused.
        noul: f64,
    },
    /// A flow is negative or not a number.
    BadFlow {
        /// Which flow it was.
        field: &'static str,
        /// The value that was refused.
        value: f64,
    },
    /// The record is already on the log.
    Duplicate {
        /// The scene the record belongs to.
        scene_commit: String,
        /// The role the record belongs to.
        role: String,
    },
    /// The seal does not match the artifact.
    SealMismatch {
        /// The seal the artifact claims.
        claimed: String,
        /// The seal that was computed.
        computed: String,
    },
    /// The situation is already in the index.
    DuplicateSituation {
        /// The situation that is already there.
        situation_hash: String,
    },
    /// The record could not be read.
    Malformed {
        /// What was wrong.
        message: String,
    },
}

impl fmt::Display for ExoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExoError::InvalidBand { band } => {
                write!(f, "the band must be between 0 and 1, got {band}")
            }
            ExoError::InvalidYaw { yaw_ms } => {
                write!(
                    f,
                    "the yaw time must be above zero milliseconds, got {yaw_ms}"
                )
            }
            ExoError::NonFiniteScore { score } => {
                write!(f, "the measurement must be a finite number, got {score}")
            }
            ExoError::EmptyField { path } => write!(f, "{path}: must not be empty"),
            ExoError::NoulOutOfRange { noul } => {
                write!(f, "a measurement must be between 0 and 1, got {noul}")
            }
            ExoError::BadFlow { field, value } => {
                write!(
                    f,
                    "the {field} flow must be a number that is not negative, got {value}"
                )
            }
            ExoError::Duplicate { scene_commit, role } => {
                write!(
                    f,
                    "the scene {scene_commit} already has a record for the role {role}"
                )
            }
            ExoError::SealMismatch { claimed, computed } => {
                write!(
                    f,
                    "the seal says {claimed} but the artifact hashes to {computed}"
                )
            }
            ExoError::DuplicateSituation { situation_hash } => {
                write!(f, "the situation {situation_hash} is already in the index")
            }
            ExoError::Malformed { message } => write!(f, "malformed record: {message}"),
        }
    }
}

impl std::error::Error for ExoError {}
