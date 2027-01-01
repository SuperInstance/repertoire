//! `repertoire-digest` - the one hash the L1 core shares.
//!
//! The tape needs a commit id that depends on the bytes of the entry, and
//! the exocortex needs a seal that depends on the bytes of an artifact.
//! Both want the same thing: a deterministic digest that is not a
//! cryptographic one.
//!
//! This is FNV-1a, 64 bit. It is not SHA-256 and it does not pretend to
//! be. The exocortex's real seal is the weaver's sha256-plus-mtime seal,
//! and that seal is not checked here: the `Sealer` trait is where that
//! would be plugged in.
//!
//! # Example
//!
//! ```
//! use repertoire_digest::{fnv1a64, hex64};
//!
//! let digest = fnv1a64(b"a scene");
//! assert_eq!(digest, fnv1a64(b"a scene"));
//! assert_ne!(digest, fnv1a64(b"another scene"));
//! assert_eq!(hex64(digest).len(), 16);
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The 64 bit FNV-1a hash.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// The digest as sixteen lowercase hex digits.
pub fn hex64(value: u64) -> String {
    format!("{:016x}", value)
}
