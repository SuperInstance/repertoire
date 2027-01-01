//! `repertoire-stage-manager` - the tape of REPERTOIRE L1.
//!
//! The tape is the git repo: one commit per scene, the moment frozen. The
//! rules this crate keeps are the chain rules and the rewind rule.
//!
//! # The chain rules
//!
//! * The first entry has no parent.
//! * Every other entry's parent is on the tape. A parent that is not there
//!   is a dangling entry, and it is refused.
//! * A parent is always older than its child. That is what makes a cycle
//!   impossible, and the chain is checked for it anyway.
//! * The tape may fork. A rewind makes a sibling of the commit it rewinds,
//!   and both stay on the tape.
//!
//! # The rewind rule
//!
//! `rewind(commit, change)` writes a **new** commit whose parent is the
//! rewound commit's **parent**, not the commit itself. The old commit stays
//! on the tape, because the moment was recorded and recording it again does
//! not unrecord it. The scars of the rewound scene come along with it:
//! rewinding drops the round, never the scar.
//!
//! # The backend
//!
//! The git side is behind the `TapeBackend` trait. `MemoryTape` is the
//! backend here: it keeps the tape in memory and hands out deterministic
//! commit ids. Those ids are not git hashes and are not meant to be.
//!
//! # Example
//!
//! ```
//! use repertoire_stage_manager::{MemoryTape, SceneRecord, Tape};
//!
//! let mut tape = Tape::new(MemoryTape::new());
//! let staged = tape
//!     .stage(SceneRecord {
//!         setup: String::from("port the parser"),
//!         cast: vec![String::from("rust-surgeon")],
//!         context_refs: vec![],
//!         deadband: None,
//!         change: None,
//!         scars: vec![],
//!         recorded_at: String::from("2027-01-01T00:00:00Z"),
//!     })
//!     .expect("taped");
//!
//! let again = tape
//!     .rewind(&staged.commit, "use the other parser")
//!     .expect("rewound");
//! assert_eq!(again.entry.parent, staged.entry.parent);
//! assert_ne!(again.commit, staged.commit);
//! assert_eq!(tape.moments().len(), 2);
//! # Ok::<(), repertoire_stage_manager::StageError>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod backend;
pub mod error;
pub mod manager;
pub mod tape;

pub use backend::{MemoryTape, TapeBackend};
pub use error::StageError;
pub use manager::{Staged, Tape};
pub use tape::{Deadband, Scar, SceneRecord, TapeEntry};
