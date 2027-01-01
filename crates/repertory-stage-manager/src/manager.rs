//! The tape: staging a moment, and rewinding one.

use crate::backend::TapeBackend;
use crate::error::StageError;
use crate::tape::{SceneRecord, TapeEntry};

/// A scene that has been taped.
#[derive(Debug, Clone, PartialEq)]
pub struct Staged {
    /// The commit that holds it.
    pub commit: String,
    /// The entry itself.
    pub entry: TapeEntry,
}

/// The tape.
#[derive(Debug, Clone)]
pub struct Tape<B: TapeBackend> {
    backend: B,
}

impl<B: TapeBackend> Tape<B> {
    /// A tape over a backend.
    pub fn new(backend: B) -> Tape<B> {
        Tape { backend }
    }

    /// The backend, for the things that need it.
    pub fn backend(&self) -> &B {
        &self.backend
    }

    /// Stage a scene: a new commit, parented on the head.
    pub fn stage(&mut self, scene: SceneRecord) -> Result<Staged, StageError> {
        check_scene(&scene)?;
        let parent = self.head().map(|e| e.commit);
        let entry = TapeEntry {
            commit: String::new(),
            parent,
            setup: scene.setup,
            cast: scene.cast,
            context_refs: scene.context_refs,
            deadband: scene.deadband,
            change: scene.change,
            scars: scene.scars,
            recorded_at: scene.recorded_at,
        };
        self.commit_entry(entry)
    }

    /// Rewind a moment and play it again with one change.
    ///
    /// The new commit is a sibling of the commit that was rewound: its
    /// parent is that commit's parent, not the commit itself. The old
    /// commit stays on the tape; the moment was recorded, and recording it
    /// again does not unrecord it.
    ///
    /// The scars come along. `rewind()` drops the round, never the scar.
    pub fn rewind(&mut self, commit: &str, change: &str) -> Result<Staged, StageError> {
        let target = self
            .backend
            .get(commit)
            .ok_or_else(|| StageError::UnknownCommit {
                commit: commit.to_string(),
            })?;
        if change.trim().is_empty() {
            return Err(StageError::EmptySetup);
        }
        let entry = TapeEntry {
            commit: String::new(),
            parent: target.parent.clone(),
            setup: target.setup.clone(),
            cast: target.cast.clone(),
            context_refs: target.context_refs.clone(),
            deadband: target.deadband.clone(),
            change: Some(change.to_string()),
            scars: target.scars.clone(),
            recorded_at: target.recorded_at.clone(),
        };
        self.commit_entry(entry)
    }

    /// Every moment on the tape, oldest first.
    pub fn moments(&self) -> Vec<TapeEntry> {
        self.backend.list()
    }

    /// The last moment taped.
    pub fn head(&self) -> Option<TapeEntry> {
        self.backend.list().pop()
    }

    /// One moment.
    pub fn get(&self, commit: &str) -> Option<TapeEntry> {
        self.backend.get(commit)
    }

    /// Check the chain: every parent is on the tape, and every parent is
    /// older than its child.
    pub fn validate_chain(&self) -> Result<(), StageError> {
        let entries = self.backend.list();
        for (index, entry) in entries.iter().enumerate() {
            let parent = match &entry.parent {
                Some(p) => p,
                None => continue,
            };
            match entries.iter().position(|e| &e.commit == parent) {
                None => {
                    return Err(StageError::DanglingParent {
                        parent: parent.clone(),
                    })
                }
                Some(parent_index) => {
                    if parent_index >= index {
                        return Err(StageError::Cycle {
                            commit: entry.commit.clone(),
                        });
                    }
                }
            }
        }
        Ok(())
    }

    fn commit_entry(&mut self, entry: TapeEntry) -> Result<Staged, StageError> {
        if let Some(parent) = &entry.parent {
            if self.backend.get(parent).is_none() {
                return Err(StageError::DanglingParent {
                    parent: parent.clone(),
                });
            }
        }
        let commit = self.backend.write(entry)?;
        let entry = self
            .backend
            .get(&commit)
            .ok_or_else(|| StageError::Backend {
                message: "the backend wrote an entry it will not give back".to_string(),
            })?;
        Ok(Staged { commit, entry })
    }
}

fn check_scene(scene: &SceneRecord) -> Result<(), StageError> {
    if scene.setup.trim().is_empty() {
        return Err(StageError::EmptySetup);
    }
    if scene.cast.is_empty() {
        return Err(StageError::EmptyCast);
    }
    let mut seen: Vec<&str> = Vec::new();
    for role in &scene.cast {
        if role.trim().is_empty() {
            return Err(StageError::EmptyCast);
        }
        if seen.contains(&role.as_str()) {
            return Err(StageError::DuplicateRole { role: role.clone() });
        }
        seen.push(role.as_str());
    }
    Ok(())
}
