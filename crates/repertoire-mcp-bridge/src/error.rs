//! Typed errors.

use std::fmt;

/// Every way the bridge can refuse a request.
#[derive(Debug, Clone, PartialEq)]
pub enum McpError {
    /// The tool is not on the surface.
    UnknownTool {
        /// The tool that was asked for.
        name: String,
    },
    /// The arguments are not an object.
    NotAnObject,
    /// A required argument is not there.
    MissingArgument {
        /// The tool.
        tool: String,
        /// The argument.
        argument: String,
    },
    /// An argument is there that the tool does not take.
    UnknownArgument {
        /// The tool.
        tool: String,
        /// The argument.
        argument: String,
    },
    /// An argument holds the wrong kind of value.
    WrongType {
        /// The tool.
        tool: String,
        /// The argument.
        argument: String,
        /// What was wanted.
        expected: &'static str,
        /// What was found.
        found: &'static str,
    },
    /// An argument holds a value outside its allowed range.
    OutOfRange {
        /// The tool.
        tool: String,
        /// The argument.
        argument: String,
        /// The value that was refused.
        value: String,
        /// The rule it broke.
        rule: &'static str,
    },
    /// An argument is there but empty.
    EmptyArgument {
        /// The tool.
        tool: String,
        /// The argument.
        argument: String,
    },
    /// The tool is not in this phase.
    OutOfPhase {
        /// The tool.
        tool: String,
    },
}

impl fmt::Display for McpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            McpError::UnknownTool { name } => write!(f, "there is no tool called {name}"),
            McpError::NotAnObject => write!(f, "the arguments must be an object"),
            McpError::MissingArgument { tool, argument } => {
                write!(f, "{tool}: the argument {argument} is required")
            }
            McpError::UnknownArgument { tool, argument } => {
                write!(f, "{tool}: there is no argument called {argument}")
            }
            McpError::WrongType {
                tool,
                argument,
                expected,
                found,
            } => write!(
                f,
                "{tool}: the argument {argument} wanted {expected}, found {found}"
            ),
            McpError::OutOfRange {
                tool,
                argument,
                value,
                rule,
            } => write!(
                f,
                "{tool}: the argument {argument} is {value}, which breaks the rule {rule}"
            ),
            McpError::EmptyArgument { tool, argument } => {
                write!(f, "{tool}: the argument {argument} must not be empty")
            }
            McpError::OutOfPhase { tool } => write!(f, "{tool} is not in this phase"),
        }
    }
}

impl std::error::Error for McpError {}
