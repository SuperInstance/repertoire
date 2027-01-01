//! Verification: did the harness do its job?

use crate::error::PropsError;
use crate::harness::Harness;
use crate::sandbox::Sandbox;

/// Why a scene failed verification.
#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    /// The command failed.
    ExitCode {
        /// The command.
        command: String,
        /// Its exit code.
        code: i32,
    },
    /// The command wrote a path the policy does not allow.
    SandboxViolation {
        /// The command.
        command: String,
        /// The path it wrote.
        path: String,
    },
    /// The command burned more GPU than the fuel allows.
    FuelExceeded {
        /// The command.
        command: String,
        /// What it burned.
        gpu_ms: u64,
    },
    /// The command took longer than the mind fuel allows.
    MindExceeded {
        /// The command.
        command: String,
        /// How long it took.
        mind_ms: u64,
    },
}

/// What one verification command did.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandReport {
    /// The command.
    pub command: String,
    /// Its exit code.
    pub exit_code: i32,
    /// The paths it wrote.
    pub wrote: Vec<String>,
    /// The GPU milliseconds it burned.
    pub gpu_ms: u64,
    /// The milliseconds it took.
    pub mind_ms: u64,
    /// Why it failed, if it did.
    pub failure: Option<Failure>,
}

/// The result of verifying a scene.
#[derive(Debug, Clone, PartialEq)]
pub struct VerificationReport {
    /// Every command that was run, in order.
    pub commands: Vec<CommandReport>,
    /// The first failure, if there was one.
    pub failure: Option<Failure>,
}

impl VerificationReport {
    /// Whether the scene passed.
    pub fn passed(&self) -> bool {
        self.failure.is_none()
    }
}

/// Verify a scene with the harness's own commands.
///
/// The checks, in order, for every command:
///
/// 1. the exit code must be zero;
/// 2. every path it wrote must be allowed by the sandbox policy;
/// 3. it must not burn more GPU fuel than the budget allows;
/// 4. it must not take longer than the mind fuel allows.
///
/// The first failure stops the run. A command that exits zero but wrote a
/// denied path has still failed: the exit code is not the whole truth.
pub fn verify(
    harness: &Harness,
    sandbox: &mut dyn Sandbox,
) -> Result<VerificationReport, PropsError> {
    harness.check()?;
    let mut commands: Vec<CommandReport> = Vec::new();
    for command in &harness.verification {
        let outcome = sandbox.run(command, &harness.fuel, &harness.sandbox)?;
        let mut failure: Option<Failure> = None;
        if outcome.exit_code != 0 {
            failure = Some(Failure::ExitCode {
                command: command.clone(),
                code: outcome.exit_code,
            });
        } else if let Some(path) = outcome
            .wrote
            .iter()
            .find(|path| !harness.sandbox.allows(path))
        {
            failure = Some(Failure::SandboxViolation {
                command: command.clone(),
                path: path.clone(),
            });
        } else if outcome.gpu_ms > harness.fuel.gpu_ms {
            failure = Some(Failure::FuelExceeded {
                command: command.clone(),
                gpu_ms: outcome.gpu_ms,
            });
        } else if outcome.mind_ms > harness.fuel.mind_seconds.saturating_mul(1000) {
            failure = Some(Failure::MindExceeded {
                command: command.clone(),
                mind_ms: outcome.mind_ms,
            });
        }
        commands.push(CommandReport {
            command: command.clone(),
            exit_code: outcome.exit_code,
            wrote: outcome.wrote.clone(),
            gpu_ms: outcome.gpu_ms,
            mind_ms: outcome.mind_ms,
            failure: failure.clone(),
        });
        if failure.is_some() {
            return Ok(VerificationReport { commands, failure });
        }
    }
    Ok(VerificationReport {
        commands,
        failure: None,
    })
}
