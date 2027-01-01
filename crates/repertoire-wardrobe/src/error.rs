//! Typed errors.

use std::fmt;

/// Every way the wardrobe can refuse.
#[derive(Debug, Clone, PartialEq)]
pub enum WardrobeError {
    /// The wardrobe was given no room at all.
    NoCapacity,
    /// A role name was empty.
    EmptyRole,
    /// The role is already dressed, and with a different costume.
    AlreadyDressed {
        /// The role that is already dressed.
        role: String,
    },
    /// The role is not in the wardrobe.
    UnknownRole {
        /// The role that was asked for.
        role: String,
    },
    /// The runtime refused.
    Runtime {
        /// What the runtime was asked to do.
        action: &'static str,
        /// The adapter it was asked about.
        lora: String,
        /// What the runtime said.
        message: String,
    },
}

impl fmt::Display for WardrobeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WardrobeError::NoCapacity => write!(f, "the wardrobe has no room"),
            WardrobeError::EmptyRole => write!(f, "a role name must not be empty"),
            WardrobeError::AlreadyDressed { role } => {
                write!(f, "the role {role} is already dressed")
            }
            WardrobeError::UnknownRole { role } => {
                write!(f, "the role {role} is not in the wardrobe")
            }
            WardrobeError::Runtime {
                action,
                lora,
                message,
            } => write!(f, "the runtime refused to {action} {lora}: {message}"),
        }
    }
}

impl std::error::Error for WardrobeError {}
