//! The arguments of each tool, read out of the request.

use repertoire_json::Json;

use crate::error::McpError;

/// The band and the yaw time of a staged scene.
#[derive(Debug, Clone, PartialEq)]
pub struct DeadbandArgs {
    /// The half-width of the band.
    pub band: f64,
    /// How long the whisper may run, in milliseconds.
    pub yaw_ms: u64,
}

/// The arguments of `stage_scene`.
#[derive(Debug, Clone, PartialEq)]
pub struct StageSceneArgs {
    /// The setup.
    pub setup: String,
    /// The context the scene refers to.
    pub context_refs: Vec<String>,
    /// The cast.
    pub cast: Vec<String>,
    /// The deadband, if the director gave one.
    pub deadband: Option<DeadbandArgs>,
}

/// The arguments of `rewind`.
#[derive(Debug, Clone, PartialEq)]
pub struct RewindArgs {
    /// The commit to rewind.
    pub commit: String,
}

/// The arguments of `moments`.
#[derive(Debug, Clone, PartialEq)]
pub struct MomentsArgs {
    /// Where to start listing from.
    pub cursor: Option<u64>,
}

/// The arguments of `design_sheet`.
#[derive(Debug, Clone, PartialEq)]
pub struct DesignSheetArgs {
    /// What the sheet is for.
    pub prompt: String,
}

/// Read the arguments of `stage_scene`.
pub fn stage_scene(arguments: &Json) -> Result<StageSceneArgs, McpError> {
    let tool = "stage_scene";
    let setup = string_arg(arguments, "setup", tool)?;
    if setup.trim().is_empty() {
        return Err(McpError::EmptyArgument {
            tool: tool.to_string(),
            argument: "setup".to_string(),
        });
    }
    let cast = string_list_arg(arguments, "cast", tool, true)?;
    if cast.is_empty() {
        return Err(McpError::EmptyArgument {
            tool: tool.to_string(),
            argument: "cast".to_string(),
        });
    }
    let context_refs = string_list_arg(arguments, "context_refs", tool, false)?;
    let deadband =
        match arguments.get("deadband") {
            Some(value) if !value.is_null() => {
                let band = value.get("band").and_then(Json::as_f64).ok_or_else(|| {
                    McpError::WrongType {
                        tool: tool.to_string(),
                        argument: "deadband.band".to_string(),
                        expected: "number",
                        found: value.get("band").map(Json::type_name).unwrap_or("nothing"),
                    }
                })?;
                if !(0.0..=1.0).contains(&band) {
                    return Err(McpError::OutOfRange {
                        tool: tool.to_string(),
                        argument: "deadband.band".to_string(),
                        value: band.to_string(),
                        rule: "a band is between 0 and 1",
                    });
                }
                let yaw_ms = value.get("yaw_ms").and_then(Json::as_i64).ok_or_else(|| {
                    McpError::WrongType {
                        tool: tool.to_string(),
                        argument: "deadband.yaw_ms".to_string(),
                        expected: "whole number",
                        found: value
                            .get("yaw_ms")
                            .map(Json::type_name)
                            .unwrap_or("nothing"),
                    }
                })?;
                if yaw_ms <= 0 {
                    return Err(McpError::OutOfRange {
                        tool: tool.to_string(),
                        argument: "deadband.yaw_ms".to_string(),
                        value: yaw_ms.to_string(),
                        rule: "a yaw time is above zero milliseconds",
                    });
                }
                Some(DeadbandArgs {
                    band,
                    yaw_ms: yaw_ms as u64,
                })
            }
            _ => None,
        };
    Ok(StageSceneArgs {
        setup,
        context_refs,
        cast,
        deadband,
    })
}

/// Read the arguments of `rewind`.
pub fn rewind(arguments: &Json) -> Result<RewindArgs, McpError> {
    let tool = "rewind";
    let commit = string_arg(arguments, "commit", tool)?;
    if commit.trim().is_empty() {
        return Err(McpError::EmptyArgument {
            tool: tool.to_string(),
            argument: "commit".to_string(),
        });
    }
    Ok(RewindArgs { commit })
}

/// Read the arguments of `moments`.
pub fn moments(arguments: &Json) -> Result<MomentsArgs, McpError> {
    let tool = "moments";
    let cursor = match arguments.get("cursor") {
        Some(value) if !value.is_null() => {
            let cursor = value.as_i64().ok_or_else(|| McpError::WrongType {
                tool: tool.to_string(),
                argument: "cursor".to_string(),
                expected: "whole number",
                found: value.type_name(),
            })?;
            if cursor < 0 {
                return Err(McpError::OutOfRange {
                    tool: tool.to_string(),
                    argument: "cursor".to_string(),
                    value: cursor.to_string(),
                    rule: "a cursor is not negative",
                });
            }
            Some(cursor as u64)
        }
        _ => None,
    };
    Ok(MomentsArgs { cursor })
}

/// Read the arguments of `design_sheet`.
pub fn design_sheet(arguments: &Json) -> Result<DesignSheetArgs, McpError> {
    let tool = "design_sheet";
    let prompt = string_arg(arguments, "prompt", tool)?;
    if prompt.trim().is_empty() {
        return Err(McpError::EmptyArgument {
            tool: tool.to_string(),
            argument: "prompt".to_string(),
        });
    }
    Ok(DesignSheetArgs { prompt })
}

fn string_arg(arguments: &Json, name: &str, tool: &str) -> Result<String, McpError> {
    arguments
        .get(name)
        .and_then(Json::as_str)
        .map(|s| s.to_string())
        .ok_or_else(|| McpError::WrongType {
            tool: tool.to_string(),
            argument: name.to_string(),
            expected: "string",
            found: arguments
                .get(name)
                .map(Json::type_name)
                .unwrap_or("nothing"),
        })
}

/// Read a list of strings. An optional list that is not there is an
/// empty list; a required one that is not there is a refusal.
fn string_list_arg(
    arguments: &Json,
    name: &str,
    tool: &str,
    required: bool,
) -> Result<Vec<String>, McpError> {
    let items = match arguments.get(name) {
        Some(value) => value.as_array().ok_or_else(|| McpError::WrongType {
            tool: tool.to_string(),
            argument: name.to_string(),
            expected: "list of strings",
            found: value.type_name(),
        })?,
        None => {
            if required {
                return Err(McpError::MissingArgument {
                    tool: tool.to_string(),
                    argument: name.to_string(),
                });
            }
            return Ok(Vec::new());
        }
    };
    let mut out: Vec<String> = Vec::new();
    for item in items {
        let text = item.as_str().ok_or_else(|| McpError::WrongType {
            tool: tool.to_string(),
            argument: name.to_string(),
            expected: "list of strings",
            found: item.type_name(),
        })?;
        out.push(text.to_string());
    }
    Ok(out)
}
