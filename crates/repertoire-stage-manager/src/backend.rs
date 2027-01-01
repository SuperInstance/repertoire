//! The tape backend, and the one that keeps the tape in memory.

use crate::error::StageError;
use crate::tape::TapeEntry;

/// Where the tape is kept.
///
/// The contract:
///
/// * `write` takes an entry that has no commit yet, gives it one, and
///   keeps it. The commit must be unique in the tape.
/// * `get` returns the entry for a commit, or nothing.
/// * `list` returns every entry, oldest first.
pub trait TapeBackend {
    /// Write an entry and return its commit.
    fn write(&mut self, entry: TapeEntry) -> Result<String, StageError>;
    /// The entry for a commit.
    fn get(&self, commit: &str) -> Option<TapeEntry>;
    /// Every entry, oldest first.
    fn list(&self) -> Vec<TapeEntry>;
}

/// A tape that lives in memory.
///
/// The commits it hands out are not git hashes. They are a counter and a
/// hash of the entry's own bytes, which makes them deterministic and
/// unique inside one tape, and nothing else. A git backend would give the
/// same rules a real sha.
#[derive(Debug, Clone, Default)]
pub struct MemoryTape {
    entries: Vec<TapeEntry>,
    counter: u64,
}

impl MemoryTape {
    /// A tape with nothing on it.
    pub fn new() -> MemoryTape {
        MemoryTape::default()
    }

    /// How many entries are on the tape.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the tape is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl TapeBackend for MemoryTape {
    fn write(&mut self, mut entry: TapeEntry) -> Result<String, StageError> {
        if self.entries.iter().any(|e| e.commit == entry.commit) {
            return Err(StageError::Backend {
                message: format!("the commit {} is already on the tape", entry.commit),
            });
        }
        self.counter += 1;
        let digest = repertoire_digest::fnv1a64(entry.to_json().to_compact_string().as_bytes());
        let commit = format!("c{:04x}{}", self.counter, repertoire_digest::hex64(digest));
        entry.commit = commit.clone();
        self.entries.push(entry);
        Ok(commit)
    }

    fn get(&self, commit: &str) -> Option<TapeEntry> {
        self.entries.iter().find(|e| e.commit == commit).cloned()
    }

    fn list(&self) -> Vec<TapeEntry> {
        self.entries.clone()
    }
}
