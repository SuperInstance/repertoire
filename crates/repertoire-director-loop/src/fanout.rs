//! The fan-out: one shared prefix, one request per role.

use crate::error::DirectorError;

/// What the scene is.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneSpec {
    /// The setup: what the play is about.
    pub setup: String,
    /// The context the scene refers to.
    pub context_refs: Vec<String>,
}

/// One role's part of the batch.
#[derive(Debug, Clone, PartialEq)]
pub struct RoleRequest {
    /// The role.
    pub role: String,
    /// What this role adds to the shared prefix.
    pub suffix: String,
}

/// The batch that goes to the model server.
///
/// The shared prefix is stored once. Every role's request holds only what
/// is its own, so the prefix is computed once and not once per role.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    /// The shared prefix: the setup and the context refs.
    pub prefix: String,
    /// One request per role, in cast order.
    pub requests: Vec<RoleRequest>,
}

impl Batch {
    /// The whole prompt for one role: the prefix and the role's own part.
    pub fn prompt_for(&self, role: &str) -> Option<String> {
        self.requests
            .iter()
            .find(|r| r.role == role)
            .map(|r| format!("{}\n\n{}", self.prefix, r.suffix))
    }
}

/// Plan the fan-out.
///
/// The cast is a list of (role, whisper) pairs, in the order the director
/// chose them.
pub fn plan(scene: &SceneSpec, cast: &[(String, String)]) -> Result<Batch, DirectorError> {
    if scene.setup.trim().is_empty() {
        return Err(DirectorError::EmptySetup);
    }
    if cast.is_empty() {
        return Err(DirectorError::EmptyCast);
    }
    let mut prefix = scene.setup.clone();
    for reference in &scene.context_refs {
        if reference.trim().is_empty() {
            continue;
        }
        prefix.push_str("\n\n");
        prefix.push_str(reference);
    }
    let mut requests: Vec<RoleRequest> = Vec::new();
    for (role, whisper) in cast {
        if role.trim().is_empty() {
            return Err(DirectorError::EmptyRole { role: role.clone() });
        }
        if requests.iter().any(|r| r.role == *role) {
            return Err(DirectorError::DuplicateRole { role: role.clone() });
        }
        requests.push(RoleRequest {
            role: role.clone(),
            suffix: whisper.clone(),
        });
    }
    Ok(Batch { prefix, requests })
}
