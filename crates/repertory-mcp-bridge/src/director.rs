//! The director behind the bridge, and a fake for it.
//!
//! The bridge is the surface. What is behind it is the runtime's business:
//! the playbill, the wardrobe, the tape, the model server. The bridge only
//! needs to be able to ask for things and be told the answers, so it asks
//! through this trait and the fake keeps the tests honest.

use crate::args::{DesignSheetArgs, MomentsArgs, RewindArgs, StageSceneArgs};
use crate::error::McpError;

/// One role of the company.
#[derive(Debug, Clone, PartialEq)]
pub struct RoleSummary {
    /// The role's name.
    pub name: String,
    /// Its style prompt.
    pub style_prompt: String,
    /// The commands that verify its work.
    pub verification: Vec<String>,
    /// Its autonomy level.
    pub autonomy: u8,
}

/// One role's result in a staged scene.
#[derive(Debug, Clone, PartialEq)]
pub struct CastResult {
    /// The role.
    pub role: String,
    /// What it said.
    pub text: String,
    /// How many tokens it took.
    pub tokens: u32,
}

/// What staging a scene gave back.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StageOutcome {
    /// The commit that holds the scene.
    pub tape_commit: String,
    /// What each role said.
    pub cast: Vec<CastResult>,
}

/// What rewinding gave back.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RewindOutcome {
    /// The commit that holds the new scene.
    pub tape_commit: String,
    /// The commit that was rewound.
    pub rewound: String,
}

/// One taped moment.
#[derive(Debug, Clone, PartialEq)]
pub struct MomentSummary {
    /// Its commit.
    pub commit: String,
    /// Its setup.
    pub setup: String,
    /// Its cast.
    pub cast: Vec<String>,
    /// When it was recorded.
    pub recorded_at: String,
}

/// The director.
///
/// The contract: every method refuses with an `McpError` rather than
/// panicking, and none of them may return an answer that does not match
/// what was asked for.
pub trait Director {
    /// The company.
    fn list_cast(&self) -> Vec<RoleSummary>;
    /// Stage a scene.
    fn stage_scene(&mut self, args: &StageSceneArgs) -> Result<StageOutcome, McpError>;
    /// Rewind a moment.
    fn rewind(&mut self, args: &RewindArgs) -> Result<RewindOutcome, McpError>;
    /// The taped moments.
    fn moments(&self, args: &MomentsArgs) -> Vec<MomentSummary>;
    /// The design sheet.
    fn design_sheet(&mut self, args: &DesignSheetArgs) -> Result<Vec<String>, McpError>;
}

/// A director with canned answers.
#[derive(Debug, Clone, Default)]
pub struct FakeDirector {
    /// The company.
    pub roles: Vec<RoleSummary>,
    /// What staging gives back.
    pub staged: StageOutcome,
    /// What rewinding gives back.
    pub rewound: RewindOutcome,
    /// The moments.
    pub moments: Vec<MomentSummary>,
    /// The stages that were asked for, in order.
    pub seen_stages: Vec<StageSceneArgs>,
}

impl FakeDirector {
    /// A director with nothing in it.
    pub fn new() -> FakeDirector {
        FakeDirector::default()
    }
}

impl Director for FakeDirector {
    fn list_cast(&self) -> Vec<RoleSummary> {
        self.roles.clone()
    }

    fn stage_scene(&mut self, args: &StageSceneArgs) -> Result<StageOutcome, McpError> {
        self.seen_stages.push(args.clone());
        Ok(self.staged.clone())
    }

    fn rewind(&mut self, _args: &RewindArgs) -> Result<RewindOutcome, McpError> {
        Ok(self.rewound.clone())
    }

    fn moments(&self, args: &MomentsArgs) -> Vec<MomentSummary> {
        let from = args.cursor.unwrap_or(0) as usize;
        self.moments.iter().skip(from).cloned().collect()
    }

    fn design_sheet(&mut self, _args: &DesignSheetArgs) -> Result<Vec<String>, McpError> {
        Err(McpError::OutOfPhase {
            tool: "design_sheet".to_string(),
        })
    }
}
