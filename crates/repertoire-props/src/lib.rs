//! `repertoire-props` - the equipment harnesses of REPERTOIRE L1.
//!
//! The props are the equipment a role uses and the checks that say the
//! equipment did its job. The harness carries the physics; the LoRA
//! carries the style; this crate is the fuel gauge and the referee.
//!
//! # What verification checks
//!
//! For every verification command, in order:
//!
//! 1. the exit code must be zero;
//! 2. every path the command wrote must be allowed by the sandbox policy;
//! 3. the command must not burn more GPU fuel than the budget allows;
//! 4. the command must not take longer than the mind fuel allows.
//!
//! The first failure stops the run.
//!
//! Check two is the one that matters. A command that exits zero but wrote
//! `Cargo.lock` has still broken the sandbox, and a verification that only
//! looks at the exit code would call that scene good.
//!
//! # The sandbox
//!
//! The sandbox is behind the `Sandbox` trait. The contract says that the
//! sandbox reports what a command **actually** wrote, not what it was asked
//! to write, and that the caller decides. `FakeSandbox` scripts the
//! answers.
//!
//! # Example
//!
//! ```
//! use repertoire_props::{verify, CommandOutcome, FakeSandbox, Harness};
//! use repertoire_playbill::{Fuel, SandboxPolicy};
//!
//! let harness = Harness {
//!     name: String::from("rust_refactor"),
//!     source: String::from("equipment/rust_refactor.flux"),
//!     verification: vec![String::from("cargo test")],
//!     fuel: Fuel { mind_seconds: 30, gpu_ms: 5000 },
//!     sandbox: SandboxPolicy {
//!         allow_write: vec![String::from("src/**")],
//!         deny: vec![String::from("Cargo.lock")],
//!     },
//! };
//!
//! let mut sandbox = FakeSandbox::with_outcomes(vec![CommandOutcome {
//!     exit_code: 0,
//!     wrote: vec![String::from("Cargo.lock")],
//!     gpu_ms: 10,
//!     mind_ms: 10,
//! }]);
//!
//! let report = verify(&harness, &mut sandbox).expect("ran");
//! assert!(!report.passed());
//! # Ok::<(), repertoire_props::PropsError>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod error;
pub mod harness;
pub mod sandbox;
pub mod verify;

pub use error::PropsError;
pub use harness::Harness;
pub use sandbox::{CommandOutcome, FakeSandbox, Sandbox};
pub use verify::{verify, CommandReport, Failure, VerificationReport};
