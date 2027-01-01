//! Typed errors.

use std::fmt;

/// Every way the stage manager can refuse.
#[derive(Debug, Clone, PartialEq)]
pub enum StageError {
    /// The scene has no setup.
    EmptySetup,
    /// The scene has no cast.
    EmptyCast,
    /// A role is in the cast twice.
    DuplicateRole {
        /// The role that appears twice.
        role: String,
    },
    /// The commit that was asked for is not on the tape.
    UnknownCommit {
        /// The commit that was asked for.
        commit: String,
    },
    /// An entry names a parent that is not on the tape.
    DanglingParent {
        /// The parent that is not there.
        parent: String,
    },
    /// The tape has a cycle in it.
    Cycle {
        /// The commit the cycle was found at.
        commit: String,
    },
    /// The tape entry could not be read.
    MalformedEntry {
        /// What was wrong.
        message: String,
    },
    /// The backend refused.
    Backend {
        /// What the backend said.
        message: String,
    },
}

impl fmt::Display for StageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StageError::EmptySetup => write!(f, "the scene has no setup"),
            StageError::EmptyCast => write!(f, "the scene has no cast"),
            StageError::DuplicateRole { role } => write!(f, "the role {role} is in the cast twice"),
            StageError::UnknownCommit { commit } => {
                write!(f, "the commit {commit} is not on the tape")
            }
            StageError::DanglingParent { parent } => {
                write!(f, "the parent {parent} is not on the tape")
            }
            StageError::Cycle { commit } => write!(f, "the tape has a cycle at {commit}"),
            StageError::MalformedEntry { message } => write!(f, "malformed tape entry: {message}"),
            StageError::Backend { message } => write!(f, "the tape backend refused: {message}"),
        }
    }
}

impl std::error::Error for StageError {}
