//! The tool surface: five tools, and what each one takes.

use crate::error::McpError;

/// The kinds of value an argument can hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgKind {
    /// A string.
    String,
    /// A list of strings.
    StringList,
    /// A number.
    Number,
    /// A whole number.
    Integer,
    /// An object.
    Object,
}

impl ArgKind {
    /// The name of the kind, for error messages.
    pub fn name(&self) -> &'static str {
        match self {
            ArgKind::String => "string",
            ArgKind::StringList => "list of strings",
            ArgKind::Number => "number",
            ArgKind::Integer => "whole number",
            ArgKind::Object => "object",
        }
    }
}

/// One argument of a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArgumentSpec {
    /// The name of the argument.
    pub name: &'static str,
    /// The kind of value it holds.
    pub kind: ArgKind,
    /// Whether it has to be there.
    pub required: bool,
}

/// One tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolSchema {
    /// The name the director calls.
    pub name: &'static str,
    /// What the tool does, in one line.
    pub description: &'static str,
    /// The arguments it takes.
    pub arguments: &'static [ArgumentSpec],
}

const LIST_CAST: ToolSchema = ToolSchema {
    name: "list_cast",
    description: "See the company: roles, styles, verification, autonomy levels",
    arguments: &[],
};

const STAGE_SCENE: ToolSchema = ToolSchema {
    name: "stage_scene",
    description: "Propose an act; returns the tape commit, the cast results, and the tokens",
    arguments: &[
        ArgumentSpec {
            name: "setup",
            kind: ArgKind::String,
            required: true,
        },
        ArgumentSpec {
            name: "context_refs",
            kind: ArgKind::StringList,
            required: false,
        },
        ArgumentSpec {
            name: "cast",
            kind: ArgKind::StringList,
            required: true,
        },
        ArgumentSpec {
            name: "deadband",
            kind: ArgKind::Object,
            required: false,
        },
    ],
};

const REWIND: ToolSchema = ToolSchema {
    name: "rewind",
    description: "Replay a moment with one change; the scars persist",
    arguments: &[ArgumentSpec {
        name: "commit",
        kind: ArgKind::String,
        required: true,
    }],
};

const MOMENTS: ToolSchema = ToolSchema {
    name: "moments",
    description: "List the taped scenes that can be referenced as context",
    arguments: &[ArgumentSpec {
        name: "cursor",
        kind: ArgKind::Integer,
        required: false,
    }],
};

const DESIGN_SHEET: ToolSchema = ToolSchema {
    name: "design_sheet",
    description: "Spreadsheet mode: shadow driven cast growth",
    arguments: &[ArgumentSpec {
        name: "prompt",
        kind: ArgKind::String,
        required: true,
    }],
};

/// The whole tool surface.
pub const TOOLS: &[ToolSchema] = &[LIST_CAST, STAGE_SCENE, REWIND, MOMENTS, DESIGN_SHEET];

/// The schema of one tool.
pub fn tool(name: &str) -> Option<&'static ToolSchema> {
    TOOLS.iter().find(|t| t.name == name)
}

/// Check a request against the schema of its tool.
///
/// The rules: the tool has to exist, the arguments have to be an object,
/// every required argument has to be there, every argument that is there
/// has to be the right kind of value, and an argument the tool does not
/// take is refused rather than ignored.
pub fn validate(tool: &ToolSchema, arguments: &repertoire_json::Json) -> Result<(), McpError> {
    let entries = arguments.as_object().ok_or(McpError::NotAnObject)?;
    for (key, _) in entries {
        if !tool.arguments.iter().any(|a| a.name == key) {
            return Err(McpError::UnknownArgument {
                tool: tool.name.to_string(),
                argument: key.clone(),
            });
        }
    }
    for spec in tool.arguments {
        let value = match arguments.get(spec.name) {
            Some(v) => v,
            None => {
                if spec.required {
                    return Err(McpError::MissingArgument {
                        tool: tool.name.to_string(),
                        argument: spec.name.to_string(),
                    });
                }
                continue;
            }
        };
        let ok = match spec.kind {
            ArgKind::String => value.as_str().is_some(),
            ArgKind::StringList => value
                .as_array()
                .map(|items| items.iter().all(|i| i.as_str().is_some()))
                .unwrap_or(false),
            ArgKind::Number => value.as_f64().is_some(),
            ArgKind::Integer => value.as_i64().is_some(),
            ArgKind::Object => value.as_object().is_some(),
        };
        if !ok {
            return Err(McpError::WrongType {
                tool: tool.name.to_string(),
                argument: spec.name.to_string(),
                expected: spec.kind.name(),
                found: value.type_name(),
            });
        }
    }
    Ok(())
}
