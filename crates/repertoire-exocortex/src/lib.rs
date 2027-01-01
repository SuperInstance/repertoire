//! `repertoire-exocortex` - the house of REPERTOIRE L1.
//!
//! Three things live here, and all three are deterministic:
//!
//! * **The deadband and the yaw time.** The band is a band around a
//!   measurement, and the yaw time is a wall clock. Both have to hold
//!   before the house plays a scene by itself, at no tokens. The two
//!   failure modes are kept apart: a breach is a wrong scene, an expired
//!   yaw is an old scene.
//! * **The EARNED record.** Append-only, receipted, and refused when a
//!   scene and role already have a record.
//! * **The ExoJ index.** The compiled scripts, looked up by situation, and
//!   the decision to play one or wake the cast.
//!
//! # What this crate is NOT
//!
//! * It does not run a script, and it does not check a seal the way the
//!   weaver does. The seal here is a deterministic stand-in behind the
//!   `Sealer` trait, and the real seal belongs to the exoj crate.
//!
//! # Example
//!
//! ```
//! use repertoire_exocortex::{Deadband, Gate};
//!
//! let deadband = Deadband::new(0.05, 300_000).expect("a usable deadband");
//! let decision = deadband.evaluate(0.97, 1000).expect("judged");
//! assert_eq!(decision.gate, Gate::Autoplay);
//!
//! // The yaw time ran out, so the cast wakes even though the band held.
//! let decision = deadband.evaluate(0.97, 300_001).expect("judged");
//! assert_eq!(decision.gate, Gate::Wake);
//! # Ok::<(), repertoire_exocortex::ExoError>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod deadband;
pub mod earned;
pub mod error;
pub mod exoj;

pub use deadband::{Deadband, Gate, GateDecision, BAND_TOLERANCE};
pub use earned::{EarnedLog, EarnedRecord, Flows, Judgment, Receipts};
pub use error::ExoError;
pub use exoj::{DeterministicSealer, ExoArtifact, ExoDecision, ExoIndex, Sealer, WakeReason};
