//! `repertoire-quorum` - the quorum cells of REPERTOIRE L1.
//!
//! A weight is one cell: how much, and which way. Beside the three known
//! directions there is a fourth state, **abstain**: not known yet. It is
//! not a zero. A vote with abstentions carries two numbers, the balance
//! and the doubt, and it is settled when the balance is the larger.
//!
//! The guide puts the cells in `quorum.rs` and calls them the *qthe*
//! cells. The fleet's `qthe` crate is 2.0.0 on crates.io. This crate
//! carries the same rules in its own code, because the L1 core has no
//! runtime dependencies, and the test suite checks the two against each
//! other: `qthe` is a **dev-dependency and an oracle only**, and the
//! oracle test walks a set of generated votes and asks both
//! implementations for the same numbers.
//!
//! # What this crate guarantees
//!
//! * An abstention is doubt, not a zero. The balance and the doubt are
//!   kept apart, and the verdict only settles when the balance beats the
//!   doubt.
//! * `Ask` asks the heaviest first, so each question takes away the most
//!   doubt.
//! * A cell holds -63 to 63, and a weight outside that is refused rather
//!   than truncated.
//! * The rule needs both the minimum number of voices and the balance past
//!   the doubt and the threshold.
//!
//! # Example
//!
//! ```
//! use repertoire_quorum::{tally, Cell, Timbre};
//!
//! let weights = [Cell::signed(40).expect("fits"), Cell::signed(-25).expect("fits"), Cell::signed(10).expect("fits")];
//!
//! // The third voice is missing: 40 against 25 leaves 15, and 10 cannot
//! // turn that.
//! let vote = tally(&weights, &[Timbre::Attract, Timbre::Attract, Timbre::Abstain]);
//! assert_eq!((vote.net, vote.doubt), (15, 10));
//! assert_eq!(vote.verdict(), Timbre::Attract);
//! # Ok::<(), repertoire_quorum::QuorumError>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod ask;
pub mod cell;
pub mod error;
pub mod policy;
pub mod vote;

pub use ask::Ask;
pub use cell::{Cell, Timbre};
pub use error::QuorumError;
pub use policy::{QuorumOutcome, QuorumRule};
pub use vote::{tally, Vote};
