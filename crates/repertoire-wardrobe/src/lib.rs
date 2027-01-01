//! `repertoire-wardrobe` - the costume rack of the REPERTOIRE L1 core.
//!
//! The wardrobe holds LoRA adapters and knows where each one is: on the
//! GPU (warm), in the CPU cache (cooling), or only in the seed bank (cold).
//! When the wardrobe is full, one costume goes out, and the rule for which
//! one is the point of the crate.
//!
//! # The eviction rule
//!
//! The guide says: *LRU evict at --max-loras with residency-heat priority,
//! not age*. So the order is:
//!
//! 1. the coldest residency first: cold before cooling before warm;
//! 2. within one residency, the least recently worn first;
//! 3. ties broken by the role name, so the order never depends on
//!    bookkeeping.
//!
//! A costume that is warm but old is evicted *after* a costume that is cold
//! and new. That is the difference between a heat priority and an age
//! priority, and it is what the crate tests.
//!
//! # The runtime
//!
//! The GPU is behind the `LoraRuntime` trait. The trait is small on
//! purpose: load, unload, list. `FakeRuntime` implements it, records
//! every call in order, and can be told to fail a load so that the failure
//! path can be tested.
//!
//! # Example
//!
//! ```
//! use repertoire_wardrobe::{DressOutcome, FakeRuntime, Wardrobe};
//!
//! let mut runtime = FakeRuntime::new();
//! let mut wardrobe = Wardrobe::new(2).expect("two costumes fit");
//!
//! wardrobe.dress("rust-surgeon", "/loras/rust", &mut runtime).expect("dressed");
//! wardrobe.dress("doc-writer", "/loras/doc", &mut runtime).expect("dressed");
//!
//! // The cold costume goes out, even though the warm one is older.
//! wardrobe.cold("doc-writer").expect("cooled");
//! let outcome = wardrobe.dress("librarian", "/loras/lib", &mut runtime).expect("dressed");
//! assert_eq!(outcome, DressOutcome::Dressed { evicted: Some(String::from("doc-writer")) });
//! # Ok::<(), repertoire_wardrobe::WardrobeError>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod error;
pub mod residency;
pub mod runtime;
pub mod wardrobe;

pub use error::WardrobeError;
pub use residency::Residency;
pub use runtime::{FakeRuntime, LoraRuntime};
pub use wardrobe::{DressOutcome, Wardrobe, WardrobeEntry};
