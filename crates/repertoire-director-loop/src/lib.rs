//! `repertoire-director-loop` - the casting and the fan-out of REPERTOIRE L1.
//!
//! Two things happen here, and both are arithmetic that can be checked:
//!
//! * **Casting.** The guide's rule is `w_r` proportional to
//!   `exp(Q_r / T_explore)`. The caster takes the best quality out first,
//!   so the arithmetic holds for any quality and any temperature above
//!   zero, and a temperature of zero is refused rather than turned into a
//!   NaN.
//! * **Fan-out.** The shared prefix of a scene is stored once, and each
//!   role carries only its own whisper. The prefix is not copied into every
//!   request, because the point of the shared prefix is that it is shared.
//!
//! # The runtime
//!
//! The model server is behind the `InferenceRuntime` trait, and the auto
//! route behind `AutoRouter`. Both have fakes here, and both have a
//! contract that the fakes keep.
//!
//! # Example
//!
//! ```
//! use repertoire_director_loop::{BoltzmannCaster, SceneSpec};
//!
//! let caster = BoltzmannCaster::new(0.5).expect("a usable temperature");
//! let weights = caster
//!     .cast(&[
//!         (String::from("rust-surgeon"), 0.9),
//!         (String::from("doc-writer"), 0.4),
//!     ])
//!     .expect("cast");
//! assert!(weights[0].probability > weights[1].probability);
//!
//! let scene = SceneSpec {
//!     setup: String::from("port the parser"),
//!     context_refs: vec![],
//! };
//! let batch = repertoire_director_loop::plan(
//!     &scene,
//!     &[
//!         (String::from("rust-surgeon"), String::from("patch only")),
//!         (String::from("doc-writer"), String::from("explain only")),
//!     ],
//! )
//! .expect("planned");
//! assert_eq!(batch.requests.len(), 2);
//! # Ok::<(), repertoire_director_loop::DirectorError>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod casting;
pub mod error;
pub mod fanout;
pub mod runtime;

pub use casting::{BoltzmannCaster, CastWeight};
pub use error::DirectorError;
pub use fanout::{plan, Batch, RoleRequest, SceneSpec};
pub use runtime::{
    check_route, AutoRouter, FakeRuntime, FixedRouter, InferenceRuntime, RoleOutput,
};
