//! `repertoire-mcp-bridge` - the director tool surface of REPERTOIRE L1.
//!
//! The guide's rule for this surface is one line: *the big model directs
//! plays, never sockets*. So the surface is five tools, every argument is
//! checked before anything happens, and a refusal is a response in the
//! shape the director expects rather than a dropped connection.
//!
//! # The surface
//!
//! | Tool | What it does |
//! |---|---|
//! | `list_cast` | see the company |
//! | `stage_scene` | propose an act |
//! | `rewind` | replay a moment with one change |
//! | `moments` | list the taped scenes |
//! | `design_sheet` | spreadsheet mode, not in this phase |
//!
//! # The rules
//!
//! * The tool has to exist.
//! * The arguments have to be an object.
//! * A required argument has to be there.
//! * An argument that is there has to be the right kind of value.
//! * An argument the tool does not take is refused, not ignored. A typo in
//!   an argument name is a request the director did not mean to make.
//!
//! # Example
//!
//! ```
//! use repertoire_mcp_bridge::{Json, McpBridge, ToolRequest};
//! use repertoire_mcp_bridge::FakeDirector;
//!
//! let mut bridge = McpBridge::new(FakeDirector::new());
//! let response = bridge.call(&ToolRequest::new(
//!     "stage_scene",
//!     Json::object(vec![
//!         ("setup", Json::string("port the parser")),
//!         ("cast", Json::array(vec![Json::string("rust-surgeon")])),
//!     ]),
//! ));
//! assert!(!response.is_error);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod args;
pub mod bridge;
pub mod director;
pub mod error;
pub mod schema;

pub use args::{DeadbandArgs, DesignSheetArgs, MomentsArgs, RewindArgs, StageSceneArgs};
pub use bridge::{McpBridge, ToolRequest, ToolResponse};
pub use director::{
    CastResult, Director, FakeDirector, MomentSummary, RewindOutcome, RoleSummary, StageOutcome,
};
pub use error::McpError;
pub use schema::{tool, validate, ArgKind, ArgumentSpec, ToolSchema, TOOLS};

pub use repertoire_json::Json;
