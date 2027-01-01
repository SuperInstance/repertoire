//! The sandbox the harness runs in, and a fake for it.

use repertoire_playbill::{Fuel, SandboxPolicy};

use crate::error::PropsError;

/// What one command did.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandOutcome {
    /// The exit code.
    pub exit_code: i32,
    /// The paths the command wrote.
    pub wrote: Vec<String>,
    /// The GPU milliseconds it burned.
    pub gpu_ms: u64,
    /// The milliseconds of wall clock it took.
    pub mind_ms: u64,
}

impl CommandOutcome {
    /// A command that did nothing and said nothing.
    pub fn clean() -> CommandOutcome {
        CommandOutcome {
            exit_code: 0,
            wrote: Vec::new(),
            gpu_ms: 0,
            mind_ms: 0,
        }
    }
}

/// The sandbox.
///
/// The contract:
///
/// * `run` runs one command under the policy and the fuel budget, and
///   reports what the command did: its exit code, the paths it wrote, and
///   what it burned.
/// * It must not run a command that the policy does not allow, and it must
///   report what the command actually wrote, not what it was asked to
///   write. The caller checks the report; the sandbox does not decide.
pub trait Sandbox {
    /// Run one command.
    fn run(
        &mut self,
        command: &str,
        budget: &Fuel,
        policy: &SandboxPolicy,
    ) -> Result<CommandOutcome, PropsError>;
}

/// One call the sandbox was given.
#[derive(Debug, Clone, PartialEq)]
pub struct SandboxCall {
    /// The command that was run.
    pub command: String,
    /// The GPU fuel it was allowed.
    pub fuel_gpu_ms: u64,
    /// The mind fuel it was allowed.
    pub fuel_mind_seconds: u64,
    /// The paths it was allowed to write.
    pub allow_write: Vec<String>,
    /// The paths it was never allowed to write.
    pub deny: Vec<String>,
}

/// A sandbox with scripted answers.
#[derive(Debug, Clone, Default)]
pub struct FakeSandbox {
    scripted: Vec<CommandOutcome>,
    calls: Vec<SandboxCall>,
}

impl FakeSandbox {
    /// A sandbox with the given answers, in order.
    pub fn with_outcomes(scripted: Vec<CommandOutcome>) -> FakeSandbox {
        FakeSandbox {
            scripted,
            calls: Vec::new(),
        }
    }

    /// The commands the sandbox was given, in order.
    pub fn seen(&self) -> Vec<String> {
        self.calls.iter().map(|c| c.command.clone()).collect()
    }

    /// Every call, with the budget and the policy it was handed.
    pub fn calls(&self) -> &[SandboxCall] {
        &self.calls
    }
}

impl Sandbox for FakeSandbox {
    fn run(
        &mut self,
        command: &str,
        budget: &Fuel,
        policy: &SandboxPolicy,
    ) -> Result<CommandOutcome, PropsError> {
        self.calls.push(SandboxCall {
            command: command.to_string(),
            fuel_gpu_ms: budget.gpu_ms,
            fuel_mind_seconds: budget.mind_seconds,
            allow_write: policy.allow_write.clone(),
            deny: policy.deny.clone(),
        });
        Ok(self
            .scripted
            .first()
            .cloned()
            .unwrap_or_else(CommandOutcome::clean))
    }
}
