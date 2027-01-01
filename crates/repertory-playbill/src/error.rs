//! Typed errors.

use std::fmt;

/// Every way a role manifest can be refused.
#[derive(Debug, Clone, PartialEq)]
pub enum PlaybillError {
    /// The document is not the YAML subset the playbill reads.
    Syntax {
        /// 1-based line of the problem, or 0 when the whole document failed.
        line: usize,
        /// What was wrong.
        message: String,
    },
    /// A required field is not there.
    MissingField {
        /// Where the field should have been.
        path: String,
    },
    /// A field is there but holds the wrong kind of value.
    TypeMismatch {
        /// Where the field is.
        path: String,
        /// What was wanted.
        expected: &'static str,
        /// What was found.
        found: &'static str,
    },
    /// A field holds a value outside its allowed range.
    OutOfRange {
        /// Where the field is.
        path: String,
        /// The value that was refused.
        value: String,
        /// The rule it broke.
        rule: &'static str,
    },
    /// A field is there but empty.
    Empty {
        /// Where the field is.
        path: String,
    },
    /// The document holds a field the playbill does not know.
    UnknownField {
        /// Where the field is.
        path: String,
    },
    /// A key appears twice in the same mapping.
    DuplicateField {
        /// Where the key is.
        path: String,
    },
    /// An allow rule and a deny rule can both match the same path.
    SandboxConflict {
        /// The allow rule.
        allow: String,
        /// The deny rule.
        deny: String,
    },
}

impl fmt::Display for PlaybillError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlaybillError::Syntax { line, message } => {
                write!(f, "line {line}: {message}")
            }
            PlaybillError::MissingField { path } => write!(f, "{path}: required field is missing"),
            PlaybillError::TypeMismatch {
                path,
                expected,
                found,
            } => write!(f, "{path}: wanted {expected}, found {found}"),
            PlaybillError::OutOfRange { path, value, rule } => {
                write!(f, "{path}: {value} breaks the rule {rule}")
            }
            PlaybillError::Empty { path } => write!(f, "{path}: must not be empty"),
            PlaybillError::UnknownField { path } => write!(f, "{path}: unknown field"),
            PlaybillError::DuplicateField { path } => write!(f, "{path}: the key appears twice"),
            PlaybillError::SandboxConflict { allow, deny } => {
                write!(
                    f,
                    "sandbox: the allow rule '{allow}' and the deny rule '{deny}' overlap"
                )
            }
        }
    }
}

impl std::error::Error for PlaybillError {}
