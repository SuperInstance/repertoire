//! `repertoire-playbill` - the role manifests of the REPERTOIRE L1 core.
//!
//! The playbill is the entangled unit: face, props, stage and governance
//! in one document. This crate reads that document, checks it against the
//! law, and refuses it when it does not hold.
//!
//! # What this crate guarantees
//!
//! * A manifest that parses has every field the guide names, with the right
//!   kind of value, in range.
//! * A quoted scalar is never a number: `"0.2"` is a string and `0.2` is
//!   a number, and the manifest that writes the first one is refused.
//! * A field the playbill does not know is an error, not a shrug. A typo
//!   in `autonomy` must not become a silent default.
//! * An allow rule and a deny rule that cover the same path are refused.
//!
//! # What this crate is NOT
//!
//! * It does not load a LoRA, check that the adapter exists, or read the
//!   model. The paths in a manifest are paths; whether they hold anything is
//!   the runtime's business.
//! * It does not run the verification commands. That is the props crate.
//!
//! # Example
//!
//! ```
//! use repertoire_playbill::RoleManifest;
//!
//! let text = r#"
//! name: rust-surgeon
//! face:
//!   lora: /models/loras/rust-surgeon
//!   style_prompt: "Emit unified diffs only."
//!   temperature: 0.2
//!   output_schema: schemas/patch.schema.json
//! props:
//!   harness: equipment/rust_refactor.flux
//!   sandbox: { allow_write: ["src/**"], deny: ["Cargo.lock"] }
//!   verification: ["cargo check", "cargo test"]
//!   fuel: { mind_seconds: 30, gpu_ms: 5000 }
//! stage:
//!   whisper_w1: "never explain; patch only"
//!   quorum: { min_votes: 3, doubt_threshold: 0.15 }
//!   deadband: { metric: patch_applies_clean, band: 0.05, yaw_ms: 300000 }
//! governance:
//!   params_surface: VARIANT
//!   invariants: ["no unsafe w/o SAFETY:"]
//!   autonomy: 2
//! "#;
//!
//! let manifest = RoleManifest::parse(text).expect("the manifest holds");
//! assert_eq!(manifest.name, "rust-surgeon");
//! assert_eq!(manifest.stage.quorum.min_votes, 3);
//! assert_eq!(manifest.governance.autonomy, 2);
//! # Ok::<(), repertoire_playbill::PlaybillError>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod error;
pub mod glob;
pub mod manifest;
pub mod yaml;

pub use error::PlaybillError;
pub use glob::{glob_match, rules_conflict};
pub use manifest::{
    DeadbandSpec, Face, Fuel, Governance, QuorumSettings, RoleManifest, RoleProps, SandboxPolicy,
    Stage,
};
pub use yaml::{Yaml, YamlError};
