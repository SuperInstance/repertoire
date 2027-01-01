//! The EARNED record: append-only, receipted.

use repertoire_json::Json;

use crate::error::ExoError;

/// One judgment: what was judged, under which question, by which judge.
#[derive(Debug, Clone, PartialEq)]
pub struct Judgment {
    /// What was judged.
    pub subject: String,
    /// The question file it was judged under.
    pub question: String,
    /// The judge manifest.
    pub judge: String,
    /// The measurement.
    pub noul: f64,
}

/// The flows of the scene.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flows {
    /// The gradient part.
    pub gradient: f64,
    /// The curl part.
    pub curl: f64,
    /// The harmonic part. A clean scene has none.
    pub harmonic: f64,
}

/// The receipts.
#[derive(Debug, Clone, PartialEq)]
pub struct Receipts {
    /// The teacher call, if there was one.
    pub teacher: Option<String>,
    /// The GPU milliseconds the scene burned.
    pub gpu_ms: u64,
}

/// One EARNED record.
#[derive(Debug, Clone, PartialEq)]
pub struct EarnedRecord {
    /// The scene this is about.
    pub scene_commit: String,
    /// The role this is about.
    pub role: String,
    /// The judgments.
    pub judgments: Vec<Judgment>,
    /// The flows.
    pub flows: Flows,
    /// The tokens the scene took.
    pub tokens: u64,
    /// The receipts.
    pub receipts: Receipts,
    /// When the record was written.
    pub recorded_at: String,
}

impl EarnedRecord {
    /// Check the record against the law.
    pub fn check(&self) -> Result<(), ExoError> {
        if self.scene_commit.trim().is_empty() {
            return Err(ExoError::EmptyField {
                path: "scene_commit".to_string(),
            });
        }
        if self.role.trim().is_empty() {
            return Err(ExoError::EmptyField {
                path: "role".to_string(),
            });
        }
        if self.recorded_at.trim().is_empty() {
            return Err(ExoError::EmptyField {
                path: "recorded_at".to_string(),
            });
        }
        for (i, judgment) in self.judgments.iter().enumerate() {
            for (field, value) in [
                ("subject", &judgment.subject),
                ("question", &judgment.question),
                ("judge", &judgment.judge),
            ] {
                if value.trim().is_empty() {
                    return Err(ExoError::EmptyField {
                        path: format!("judgments[{i}].{field}"),
                    });
                }
            }
            if !judgment.noul.is_finite() || !(0.0..=1.0).contains(&judgment.noul) {
                return Err(ExoError::NoulOutOfRange {
                    noul: judgment.noul,
                });
            }
        }
        for (field, value) in [
            ("gradient", self.flows.gradient),
            ("curl", self.flows.curl),
            ("harmonic", self.flows.harmonic),
        ] {
            if !value.is_finite() || value < 0.0 {
                return Err(ExoError::BadFlow { field, value });
            }
        }
        Ok(())
    }

    /// The record as JSON.
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("type", Json::string("earned")),
            ("scene_commit", Json::string(self.scene_commit.clone())),
            ("role", Json::string(self.role.clone())),
            (
                "judgments",
                Json::array(self.judgments.iter().map(|j| {
                    Json::object(vec![
                        ("subject", Json::string(j.subject.clone())),
                        ("question", Json::string(j.question.clone())),
                        ("judge", Json::string(j.judge.clone())),
                        ("noul", Json::Float(j.noul)),
                    ])
                })),
            ),
            (
                "flows",
                Json::object(vec![
                    ("gradient", Json::Float(self.flows.gradient)),
                    ("curl", Json::Float(self.flows.curl)),
                    ("harmonic", Json::Float(self.flows.harmonic)),
                ]),
            ),
            ("tokens", Json::Int(self.tokens as i64)),
            (
                "receipts",
                Json::object(vec![
                    (
                        "teacher",
                        match &self.receipts.teacher {
                            Some(t) => Json::string(t.clone()),
                            None => Json::Null,
                        },
                    ),
                    ("gpu_ms", Json::Int(self.receipts.gpu_ms as i64)),
                ]),
            ),
            ("recorded_at", Json::string(self.recorded_at.clone())),
        ])
    }

    /// Read a record out of JSON.
    pub fn from_json(value: &Json) -> Result<EarnedRecord, ExoError> {
        let malformed = |message: &str| ExoError::Malformed {
            message: message.to_string(),
        };
        let scene_commit = value
            .get("scene_commit")
            .and_then(Json::as_str)
            .ok_or_else(|| malformed("the record has no scene_commit"))?
            .to_string();
        let role = value
            .get("role")
            .and_then(Json::as_str)
            .ok_or_else(|| malformed("the record has no role"))?
            .to_string();
        let mut judgments: Vec<Judgment> = Vec::new();
        for item in value
            .get("judgments")
            .and_then(Json::as_array)
            .ok_or_else(|| malformed("the record has no judgments"))?
        {
            let subject = item
                .get("subject")
                .and_then(Json::as_str)
                .ok_or_else(|| malformed("a judgment has no subject"))?
                .to_string();
            let question = item
                .get("question")
                .and_then(Json::as_str)
                .ok_or_else(|| malformed("a judgment has no question"))?
                .to_string();
            let judge = item
                .get("judge")
                .and_then(Json::as_str)
                .ok_or_else(|| malformed("a judgment has no judge"))?
                .to_string();
            let noul = item
                .get("noul")
                .and_then(Json::as_f64)
                .ok_or_else(|| malformed("a judgment has no measurement"))?;
            judgments.push(Judgment {
                subject,
                question,
                judge,
                noul,
            });
        }
        let flows_value = value
            .get("flows")
            .ok_or_else(|| malformed("the record has no flows"))?;
        let flow = |key: &str| {
            flows_value
                .get(key)
                .and_then(Json::as_f64)
                .ok_or_else(|| malformed("a flow is missing"))
        };
        let flows = Flows {
            gradient: flow("gradient")?,
            curl: flow("curl")?,
            harmonic: flow("harmonic")?,
        };
        let tokens = value
            .get("tokens")
            .and_then(Json::as_i64)
            .ok_or_else(|| malformed("the record has no tokens"))?;
        let receipts_value = value
            .get("receipts")
            .ok_or_else(|| malformed("the record has no receipts"))?;
        let teacher = match receipts_value.get("teacher") {
            Some(Json::Str(t)) => Some(t.clone()),
            Some(Json::Null) | None => None,
            Some(_) => return Err(malformed("the teacher receipt is not a string or null")),
        };
        let gpu_ms = receipts_value
            .get("gpu_ms")
            .and_then(Json::as_i64)
            .ok_or_else(|| malformed("the record has no gpu receipt"))?;
        let recorded_at = value
            .get("recorded_at")
            .and_then(Json::as_str)
            .ok_or_else(|| malformed("the record has no recording time"))?
            .to_string();
        Ok(EarnedRecord {
            scene_commit,
            role,
            judgments,
            flows,
            tokens: tokens as u64,
            receipts: Receipts {
                teacher,
                gpu_ms: gpu_ms as u64,
            },
            recorded_at,
        })
    }
}

/// The EARNED log: append only.
///
/// There is no way to take a record off this log. The one thing it
/// refuses is a second record for the same scene and role, because two
/// records for one scene and role means one of them is wrong.
#[derive(Debug, Clone, Default)]
pub struct EarnedLog {
    records: Vec<EarnedRecord>,
}

impl EarnedLog {
    /// An empty log.
    pub fn new() -> EarnedLog {
        EarnedLog::default()
    }

    /// Append a record.
    pub fn append(&mut self, record: EarnedRecord) -> Result<(), ExoError> {
        record.check()?;
        if self
            .records
            .iter()
            .any(|r| r.scene_commit == record.scene_commit && r.role == record.role)
        {
            return Err(ExoError::Duplicate {
                scene_commit: record.scene_commit,
                role: record.role,
            });
        }
        self.records.push(record);
        Ok(())
    }

    /// Every record, in the order they were appended.
    pub fn records(&self) -> &[EarnedRecord] {
        &self.records
    }

    /// The records of one scene.
    pub fn for_scene(&self, scene_commit: &str) -> Vec<&EarnedRecord> {
        self.records
            .iter()
            .filter(|r| r.scene_commit == scene_commit)
            .collect()
    }
}
