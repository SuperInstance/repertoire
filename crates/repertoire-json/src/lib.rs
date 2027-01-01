//! `repertoire-json` - a strict, dependency-free JSON reader and writer.
//!
//! The REPERTOIRE L1 core has no runtime dependencies, so there is no `serde`
//! here. This crate is the JSON the rest of the workspace speaks: the MCP
//! bridge parses tool arguments with it, the stage manager writes tape
//! entries with it, and the exocortex writes EARNED records with it.
//!
//! It is deliberately strict:
//!
//! * duplicate object keys are refused, because a tape entry or a tool
//!   request with two values for one key has no single meaning;
//! * documents nested deeper than `MAX_DEPTH` are refused, so untrusted
//!   input cannot exhaust the stack;
//! * trailing characters after the document are refused.
//!
//! # Example
//!
//! ```
//! use repertoire_json::{parse, Json};
//!
//! let v = parse(r#"{"band":0.05,"yaw_ms":300000}"#).unwrap();
//! assert_eq!(v.get("band").and_then(Json::as_f64), Some(0.05));
//! assert_eq!(v.get("yaw_ms").and_then(Json::as_i64), Some(300_000));
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod error;
mod parse;
mod value;
mod write;

pub use error::JsonError;
pub use parse::{parse, MAX_DEPTH};
pub use value::Json;
