//! Typed errors.

use std::fmt;

/// Every way the director loop can refuse.
#[derive(Debug, Clone, PartialEq)]
pub enum DirectorError {
    /// The exploration temperature is not a usable number.
    InvalidTemperature {
        /// The temperature that was refused.
        temperature: f64,
    },
    /// The cast is empty.
    EmptyCast,
    /// A role name is empty.
    EmptyRole {
        /// The role that was nameless.
        role: String,
    },
    /// The scene has no setup to play from.
    EmptySetup,
    /// A role's quality is not a finite number.
    NonFiniteQuality {
        /// The role whose quality was refused.
        role: String,
        /// The value that was refused.
        value: f64,
    },
    /// The same role is in the cast twice.
    DuplicateRole {
        /// The role that appears twice.
        role: String,
    },
    /// The auto route named more roles than the route allows.
    RouteTooLong {
        /// How many roles the route named.
        count: usize,
    },
    /// The auto route named no roles.
    RouteEmpty,
    /// The runtime refused, or answered badly.
    Runtime {
        /// What the runtime said.
        message: String,
    },
}

impl fmt::Display for DirectorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DirectorError::InvalidTemperature { temperature } => {
                write!(
                    f,
                    "the exploration temperature must be finite and above zero, got {temperature}"
                )
            }
            DirectorError::EmptyCast => write!(f, "the cast is empty"),
            DirectorError::EmptyRole { role } => write!(f, "the role name {role} is empty"),
            DirectorError::EmptySetup => write!(f, "the scene has no setup"),
            DirectorError::NonFiniteQuality { role, value } => {
                write!(f, "the quality of {role} is not finite: {value}")
            }
            DirectorError::DuplicateRole { role } => {
                write!(f, "the role {role} is in the cast twice")
            }
            DirectorError::RouteTooLong { count } => {
                write!(
                    f,
                    "the auto route named {count} roles; it may name at most two"
                )
            }
            DirectorError::RouteEmpty => write!(f, "the auto route named no roles"),
            DirectorError::Runtime { message } => write!(f, "the runtime refused: {message}"),
        }
    }
}

impl std::error::Error for DirectorError {}
