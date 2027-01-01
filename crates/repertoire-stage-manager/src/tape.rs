//! The tape entry: the moment, frozen.

use repertoire_json::Json;

use crate::error::StageError;

/// A deadband on the tape: the band and the yaw time.
#[derive(Debug, Clone, PartialEq)]
pub struct Deadband {
    /// The half-width of the band.
    pub band: f64,
    /// How long the whisper may run, in milliseconds.
    pub yaw_ms: u64,
}

/// A scar: a failure that persists.
#[derive(Debug, Clone, PartialEq)]
pub struct Scar {
    /// What kind of failure it was.
    pub kind: String,
    /// What happened.
    pub detail: String,
}

/// A scene as it was handed to the stage manager.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneRecord {
    /// The setup.
    pub setup: String,
    /// The cast.
    pub cast: Vec<String>,
    /// The context the scene refers to.
    pub context_refs: Vec<String>,
    /// The deadband, if the scene had one.
    pub deadband: Option<Deadband>,
    /// The one change, when this is a rewind.
    pub change: Option<String>,
    /// The scars this scene carries.
    pub scars: Vec<Scar>,
    /// When the scene was recorded.
    pub recorded_at: String,
}

/// One entry on the tape.
#[derive(Debug, Clone, PartialEq)]
pub struct TapeEntry {
    /// The commit that holds this entry.
    pub commit: String,
    /// The commit this entry came from.
    pub parent: Option<String>,
    /// The setup.
    pub setup: String,
    /// The cast.
    pub cast: Vec<String>,
    /// The context the scene referred to.
    pub context_refs: Vec<String>,
    /// The deadband, if the scene had one.
    pub deadband: Option<Deadband>,
    /// The one change, when this is a rewind.
    pub change: Option<String>,
    /// The scars this entry carries.
    pub scars: Vec<Scar>,
    /// When the scene was recorded.
    pub recorded_at: String,
}

impl TapeEntry {
    /// The entry as JSON.
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("commit", Json::string(self.commit.clone())),
            (
                "parent",
                match &self.parent {
                    Some(p) => Json::string(p.clone()),
                    None => Json::Null,
                },
            ),
            ("setup", Json::string(self.setup.clone())),
            (
                "cast",
                Json::array(self.cast.iter().map(|c| Json::string(c.clone()))),
            ),
            (
                "context_refs",
                Json::array(self.context_refs.iter().map(|c| Json::string(c.clone()))),
            ),
            (
                "deadband",
                match &self.deadband {
                    Some(d) => Json::object(vec![
                        ("band", Json::Float(d.band)),
                        ("yaw_ms", Json::Int(d.yaw_ms as i64)),
                    ]),
                    None => Json::Null,
                },
            ),
            (
                "change",
                match &self.change {
                    Some(c) => Json::string(c.clone()),
                    None => Json::Null,
                },
            ),
            (
                "scars",
                Json::array(self.scars.iter().map(|s| {
                    Json::object(vec![
                        ("kind", Json::string(s.kind.clone())),
                        ("detail", Json::string(s.detail.clone())),
                    ])
                })),
            ),
            ("recorded_at", Json::string(self.recorded_at.clone())),
        ])
    }

    /// Read an entry out of JSON.
    pub fn from_json(value: &Json) -> Result<TapeEntry, StageError> {
        let malformed = |message: &str| StageError::MalformedEntry {
            message: message.to_string(),
        };
        let commit = value
            .get("commit")
            .and_then(Json::as_str)
            .ok_or_else(|| malformed("the entry has no commit"))?
            .to_string();
        let parent = match value.get("parent") {
            Some(Json::Str(p)) => Some(p.clone()),
            Some(Json::Null) | None => None,
            Some(_) => return Err(malformed("the parent is not a string or null")),
        };
        let setup = value
            .get("setup")
            .and_then(Json::as_str)
            .ok_or_else(|| malformed("the entry has no setup"))?
            .to_string();
        let cast = string_list(value, "cast")?;
        let context_refs = string_list(value, "context_refs")?;
        let deadband = match value.get("deadband") {
            Some(Json::Null) | None => None,
            Some(d) => {
                let band = d
                    .get("band")
                    .and_then(Json::as_f64)
                    .ok_or_else(|| malformed("the deadband has no band"))?;
                let yaw_ms = d
                    .get("yaw_ms")
                    .and_then(Json::as_i64)
                    .ok_or_else(|| malformed("the deadband has no yaw time"))?;
                Some(Deadband {
                    band,
                    yaw_ms: yaw_ms as u64,
                })
            }
        };
        let change = match value.get("change") {
            Some(Json::Str(c)) => Some(c.clone()),
            Some(Json::Null) | None => None,
            Some(_) => return Err(malformed("the change is not a string or null")),
        };
        let mut scars: Vec<Scar> = Vec::new();
        if let Some(items) = value.get("scars").and_then(Json::as_array) {
            for item in items {
                let kind = item
                    .get("kind")
                    .and_then(Json::as_str)
                    .ok_or_else(|| malformed("a scar has no kind"))?
                    .to_string();
                let detail = item
                    .get("detail")
                    .and_then(Json::as_str)
                    .ok_or_else(|| malformed("a scar has no detail"))?
                    .to_string();
                scars.push(Scar { kind, detail });
            }
        }
        let recorded_at = value
            .get("recorded_at")
            .and_then(Json::as_str)
            .ok_or_else(|| malformed("the entry has no recording time"))?
            .to_string();
        Ok(TapeEntry {
            commit,
            parent,
            setup,
            cast,
            context_refs,
            deadband,
            change,
            scars,
            recorded_at,
        })
    }
}

fn string_list(value: &Json, key: &str) -> Result<Vec<String>, StageError> {
    let items =
        value
            .get(key)
            .and_then(Json::as_array)
            .ok_or_else(|| StageError::MalformedEntry {
                message: format!("the entry has no {key} list"),
            })?;
    let mut out: Vec<String> = Vec::new();
    for item in items {
        let text = item.as_str().ok_or_else(|| StageError::MalformedEntry {
            message: format!("a {key} entry is not a string"),
        })?;
        out.push(text.to_string());
    }
    Ok(out)
}
