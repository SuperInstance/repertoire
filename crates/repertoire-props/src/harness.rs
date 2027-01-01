//! The equipment harness and the sandbox it runs in.

use repertoire_playbill::{Fuel, SandboxPolicy};

use crate::error::PropsError;

/// An equipment harness.
///
/// The harness carries the physics; the LoRA carries the style. What the
/// harness must have is a source, a list of verification commands, a fuel
/// budget, and the sandbox rules it runs under.
#[derive(Debug, Clone, PartialEq)]
pub struct Harness {
    /// The harness name.
    pub name: String,
    /// Where the harness source is.
    pub source: String,
    /// The commands that verify the work.
    pub verification: Vec<String>,
    /// The fuel the harness may burn.
    pub fuel: Fuel,
    /// The sandbox the harness runs in.
    pub sandbox: SandboxPolicy,
}

impl Harness {
    /// Check that the harness can be run at all.
    pub fn check(&self) -> Result<(), PropsError> {
        if self.name.trim().is_empty() {
            return Err(PropsError::EmptyHarness);
        }
        if self.verification.is_empty() {
            return Err(PropsError::NoVerification);
        }
        if self.verification.iter().any(|c| c.trim().is_empty()) {
            return Err(PropsError::EmptyCommand);
        }
        Ok(())
    }
}
