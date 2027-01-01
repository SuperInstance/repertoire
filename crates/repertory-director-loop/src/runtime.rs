//! The model server, the auto route, and fakes for both.

use crate::error::DirectorError;
use crate::fanout::Batch;

/// What one role said.
#[derive(Debug, Clone, PartialEq)]
pub struct RoleOutput {
    /// The role that said it.
    pub role: String,
    /// What it said.
    pub text: String,
    /// How many tokens it took.
    pub tokens: u32,
}

/// The model server.
///
/// The contract:
///
/// * `dispatch` takes the batch and answers once per request, in the order
///   of the requests.
/// * It must fail, and answer nothing, when the batch cannot be served.
/// * It must not answer for a role that is not in the batch.
pub trait InferenceRuntime {
    /// Send the batch and get one answer per request.
    fn dispatch(&mut self, batch: &Batch) -> Result<Vec<RoleOutput>, DirectorError>;
}

/// A runtime with canned answers.
#[derive(Debug, Clone, Default)]
pub struct FakeRuntime {
    /// The answers, in order. When they run out the roles answer empty.
    pub responses: Vec<String>,
    /// The batches the runtime was given, in order.
    pub seen: Vec<Batch>,
}

impl FakeRuntime {
    /// A runtime with the given answers.
    pub fn with_responses(responses: Vec<String>) -> FakeRuntime {
        FakeRuntime {
            responses,
            seen: Vec::new(),
        }
    }
}

impl InferenceRuntime for FakeRuntime {
    fn dispatch(&mut self, batch: &Batch) -> Result<Vec<RoleOutput>, DirectorError> {
        self.seen.push(batch.clone());
        Ok(batch
            .requests
            .iter()
            .enumerate()
            .map(|(i, request)| RoleOutput {
                role: request.role.clone(),
                text: self.responses.get(i).cloned().unwrap_or_default(),
                tokens: self.responses.get(i).map(|t| t.len() as u32).unwrap_or(0),
            })
            .collect())
    }
}

/// The route that picks the cast when the director does not name one.
///
/// The contract: the route names one or two roles. Never none, never more.
pub trait AutoRouter {
    /// Name the roles for this setup.
    fn route(&self, setup: &str) -> Result<Vec<String>, DirectorError>;
}

/// A router that always names the same roles.
#[derive(Debug, Clone, Default)]
pub struct FixedRouter {
    /// The roles it names.
    pub roles: Vec<String>,
}

impl AutoRouter for FixedRouter {
    fn route(&self, _setup: &str) -> Result<Vec<String>, DirectorError> {
        check_route(&self.roles)?;
        Ok(self.roles.clone())
    }
}

/// The law on a route: one or two roles, named once each.
pub fn check_route(roles: &[String]) -> Result<(), DirectorError> {
    if roles.is_empty() {
        return Err(DirectorError::RouteEmpty);
    }
    if roles.len() > 2 {
        return Err(DirectorError::RouteTooLong { count: roles.len() });
    }
    let mut seen: Vec<&str> = Vec::new();
    for role in roles {
        if role.trim().is_empty() {
            return Err(DirectorError::RouteEmpty);
        }
        if seen.contains(&role.as_str()) {
            return Err(DirectorError::DuplicateRole { role: role.clone() });
        }
        seen.push(role.as_str());
    }
    Ok(())
}
