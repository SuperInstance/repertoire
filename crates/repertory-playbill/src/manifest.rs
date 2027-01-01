//! The role manifest: the entangled unit of the playbill.
//!
//! The manifest is face, props, stage, governance. Everything the fleet
//! knows about a role is in one document, and the rules below are the law
//! on that document: a manifest that does not satisfy them is refused, not
//! patched.

use crate::error::PlaybillError;
use crate::glob;
use crate::yaml::{self, Yaml};

/// A role manifest.
#[derive(Debug, Clone, PartialEq)]
pub struct RoleManifest {
    /// The role's name. A slug.
    pub name: String,
    /// What the role looks like: the adapter and the style.
    pub face: Face,
    /// What the role can do: the harness, the sandbox, the fuel.
    pub props: RoleProps,
    /// How the role plays: the whisper, the quorum, the deadband.
    pub stage: Stage,
    /// Who the role answers to.
    pub governance: Governance,
}

/// The costume.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    /// Path to the LoRA adapter.
    pub lora: String,
    /// The style prompt handed to the model.
    pub style_prompt: String,
    /// Sampling temperature.
    pub temperature: f64,
    /// Path to the output schema the role's output must satisfy.
    pub output_schema: String,
}

/// The rigging.
#[derive(Debug, Clone, PartialEq)]
pub struct RoleProps {
    /// Path to the equipment harness.
    pub harness: String,
    /// What the role may write, and what it may never write.
    pub sandbox: SandboxPolicy,
    /// The commands that verify the role's work.
    pub verification: Vec<String>,
    /// The fuel the harness may burn.
    pub fuel: Fuel,
}

/// The sandbox rules.
#[derive(Debug, Clone, PartialEq)]
pub struct SandboxPolicy {
    /// Paths the role may write.
    pub allow_write: Vec<String>,
    /// Paths the role may never write.
    pub deny: Vec<String>,
}

/// The fuel budget.
#[derive(Debug, Clone, PartialEq)]
pub struct Fuel {
    /// Mind seconds the harness may take.
    pub mind_seconds: u64,
    /// GPU milliseconds the harness may take.
    pub gpu_ms: u64,
}

/// How the role plays.
#[derive(Debug, Clone, PartialEq)]
pub struct Stage {
    /// The whisper: the private W1 prompt.
    pub whisper_w1: String,
    /// How many voices the role needs before it moves.
    pub quorum: QuorumSettings,
    /// The band and the yaw time.
    pub deadband: DeadbandSpec,
}

/// The quorum settings.
#[derive(Debug, Clone, PartialEq)]
pub struct QuorumSettings {
    /// Voices needed before the role may act.
    pub min_votes: u32,
    /// How much doubt is tolerated past the balance.
    pub doubt_threshold: f64,
}

/// The deadband: a band and a yaw time, never a scalar.
#[derive(Debug, Clone, PartialEq)]
pub struct DeadbandSpec {
    /// The metric the band applies to.
    pub metric: String,
    /// The half-width of the band.
    pub band: f64,
    /// How long the whisper may run, in milliseconds.
    pub yaw_ms: u64,
}

/// Who the role answers to.
#[derive(Debug, Clone, PartialEq)]
pub struct Governance {
    /// The adoption-gate surface the role may change.
    pub params_surface: String,
    /// The invariants the role must not break.
    pub invariants: Vec<String>,
    /// The autonomy level, 1 to 5.
    pub autonomy: u8,
}

impl RoleManifest {
    /// Read a manifest out of its text.
    pub fn parse(text: &str) -> Result<RoleManifest, PlaybillError> {
        let document = yaml::parse(text).map_err(|e| PlaybillError::Syntax {
            line: e.line,
            message: e.message,
        })?;
        let manifest = RoleManifest::from_yaml(&document)?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Build a manifest out of an already-read document.
    pub fn from_yaml(document: &Yaml) -> Result<RoleManifest, PlaybillError> {
        let root = as_map(document, "manifest")?;
        reject_unknown(root, &["name", "face", "props", "stage", "governance"], "")?;

        let name = str_field(root, "name", "name")?;

        let face_map = as_map(field(root, "face", "face")?, "face")?;
        reject_unknown(
            face_map,
            &["lora", "style_prompt", "temperature", "output_schema"],
            "face",
        )?;
        let face = Face {
            lora: str_field(face_map, "lora", "face.lora")?,
            style_prompt: str_field(face_map, "style_prompt", "face.style_prompt")?,
            temperature: num_field(face_map, "temperature", "face.temperature")?,
            output_schema: str_field(face_map, "output_schema", "face.output_schema")?,
        };

        let props_map = as_map(field(root, "props", "props")?, "props")?;
        reject_unknown(
            props_map,
            &["harness", "sandbox", "verification", "fuel"],
            "props",
        )?;
        let sandbox_map = as_map(
            field(props_map, "sandbox", "props.sandbox")?,
            "props.sandbox",
        )?;
        reject_unknown(sandbox_map, &["allow_write", "deny"], "props.sandbox")?;
        let sandbox = SandboxPolicy {
            allow_write: str_list_field(sandbox_map, "allow_write", "props.sandbox.allow_write")?,
            deny: str_list_field(sandbox_map, "deny", "props.sandbox.deny")?,
        };
        let fuel_map = as_map(field(props_map, "fuel", "props.fuel")?, "props.fuel")?;
        reject_unknown(fuel_map, &["mind_seconds", "gpu_ms"], "props.fuel")?;
        let fuel = Fuel {
            mind_seconds: u64_field(fuel_map, "mind_seconds", "props.fuel.mind_seconds")?,
            gpu_ms: u64_field(fuel_map, "gpu_ms", "props.fuel.gpu_ms")?,
        };
        let props = RoleProps {
            harness: str_field(props_map, "harness", "props.harness")?,
            sandbox,
            verification: str_list_field(props_map, "verification", "props.verification")?,
            fuel,
        };

        let stage_map = as_map(field(root, "stage", "stage")?, "stage")?;
        reject_unknown(stage_map, &["whisper_w1", "quorum", "deadband"], "stage")?;
        let quorum_map = as_map(field(stage_map, "quorum", "stage.quorum")?, "stage.quorum")?;
        reject_unknown(
            quorum_map,
            &["min_votes", "doubt_threshold"],
            "stage.quorum",
        )?;
        let quorum = QuorumSettings {
            min_votes: u32_field(quorum_map, "min_votes", "stage.quorum.min_votes")?,
            doubt_threshold: num_field(
                quorum_map,
                "doubt_threshold",
                "stage.quorum.doubt_threshold",
            )?,
        };
        let deadband_map = as_map(
            field(stage_map, "deadband", "stage.deadband")?,
            "stage.deadband",
        )?;
        reject_unknown(
            deadband_map,
            &["metric", "band", "yaw_ms"],
            "stage.deadband",
        )?;
        let deadband = DeadbandSpec {
            metric: str_field(deadband_map, "metric", "stage.deadband.metric")?,
            band: num_field(deadband_map, "band", "stage.deadband.band")?,
            yaw_ms: u64_field(deadband_map, "yaw_ms", "stage.deadband.yaw_ms")?,
        };
        let stage = Stage {
            whisper_w1: str_field(stage_map, "whisper_w1", "stage.whisper_w1")?,
            quorum,
            deadband,
        };

        let governance_map = as_map(field(root, "governance", "governance")?, "governance")?;
        reject_unknown(
            governance_map,
            &["params_surface", "invariants", "autonomy"],
            "governance",
        )?;
        let governance = Governance {
            params_surface: str_field(
                governance_map,
                "params_surface",
                "governance.params_surface",
            )?,
            invariants: str_list_field(governance_map, "invariants", "governance.invariants")?,
            autonomy: u8_field(governance_map, "autonomy", "governance.autonomy")?,
        };

        Ok(RoleManifest {
            name,
            face,
            props,
            stage,
            governance,
        })
    }

    /// The law on a manifest.
    pub fn validate(&self) -> Result<(), PlaybillError> {
        if self.name.is_empty() {
            return Err(PlaybillError::Empty {
                path: "name".to_string(),
            });
        }
        if self.name.len() > 64 {
            return Err(PlaybillError::OutOfRange {
                path: "name".to_string(),
                value: self.name.clone(),
                rule: "a name is at most 64 characters",
            });
        }
        if !self
            .name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        {
            return Err(PlaybillError::OutOfRange {
                path: "name".to_string(),
                value: self.name.clone(),
                rule: "a name is a slug of lowercase letters, digits, dashes and underscores",
            });
        }
        if self.face.lora.trim().is_empty() {
            return Err(PlaybillError::Empty {
                path: "face.lora".to_string(),
            });
        }
        if self.face.style_prompt.trim().is_empty() {
            return Err(PlaybillError::Empty {
                path: "face.style_prompt".to_string(),
            });
        }
        if !(0.0..=2.0).contains(&self.face.temperature) {
            return Err(PlaybillError::OutOfRange {
                path: "face.temperature".to_string(),
                value: self.face.temperature.to_string(),
                rule: "a temperature is between 0 and 2",
            });
        }
        if self.face.output_schema.trim().is_empty() {
            return Err(PlaybillError::Empty {
                path: "face.output_schema".to_string(),
            });
        }
        if self.props.harness.trim().is_empty() {
            return Err(PlaybillError::Empty {
                path: "props.harness".to_string(),
            });
        }
        if self.props.verification.is_empty() {
            return Err(PlaybillError::Empty {
                path: "props.verification".to_string(),
            });
        }
        if self.props.fuel.mind_seconds == 0 {
            return Err(PlaybillError::OutOfRange {
                path: "props.fuel.mind_seconds".to_string(),
                value: "0".to_string(),
                rule: "the mind fuel must be above zero",
            });
        }
        if self.props.fuel.gpu_ms == 0 {
            return Err(PlaybillError::OutOfRange {
                path: "props.fuel.gpu_ms".to_string(),
                value: "0".to_string(),
                rule: "the gpu fuel must be above zero",
            });
        }
        self.props.sandbox.validate()?;
        if self.stage.whisper_w1.trim().is_empty() {
            return Err(PlaybillError::Empty {
                path: "stage.whisper_w1".to_string(),
            });
        }
        if self.stage.quorum.min_votes == 0 {
            return Err(PlaybillError::OutOfRange {
                path: "stage.quorum.min_votes".to_string(),
                value: "0".to_string(),
                rule: "a quorum needs at least one vote",
            });
        }
        if !(0.0..=1.0).contains(&self.stage.quorum.doubt_threshold) {
            return Err(PlaybillError::OutOfRange {
                path: "stage.quorum.doubt_threshold".to_string(),
                value: self.stage.quorum.doubt_threshold.to_string(),
                rule: "a doubt threshold is between 0 and 1",
            });
        }
        if self.stage.deadband.metric.trim().is_empty() {
            return Err(PlaybillError::Empty {
                path: "stage.deadband.metric".to_string(),
            });
        }
        if !(0.0..=1.0).contains(&self.stage.deadband.band) {
            return Err(PlaybillError::OutOfRange {
                path: "stage.deadband.band".to_string(),
                value: self.stage.deadband.band.to_string(),
                rule: "a band is between 0 and 1",
            });
        }
        if self.stage.deadband.yaw_ms == 0 {
            return Err(PlaybillError::OutOfRange {
                path: "stage.deadband.yaw_ms".to_string(),
                value: "0".to_string(),
                rule: "a yaw time is above zero milliseconds",
            });
        }
        if self.governance.params_surface.trim().is_empty() {
            return Err(PlaybillError::Empty {
                path: "governance.params_surface".to_string(),
            });
        }
        if self.governance.invariants.is_empty() {
            return Err(PlaybillError::Empty {
                path: "governance.invariants".to_string(),
            });
        }
        if !(1..=5).contains(&self.governance.autonomy) {
            return Err(PlaybillError::OutOfRange {
                path: "governance.autonomy".to_string(),
                value: self.governance.autonomy.to_string(),
                rule: "autonomy is a level from 1 to 5",
            });
        }
        Ok(())
    }
}

impl SandboxPolicy {
    /// The law on a sandbox policy.
    pub fn validate(&self) -> Result<(), PlaybillError> {
        if self.allow_write.is_empty() {
            return Err(PlaybillError::Empty {
                path: "props.sandbox.allow_write".to_string(),
            });
        }
        for allow in &self.allow_write {
            for deny in &self.deny {
                if glob::rules_conflict(allow, deny) {
                    return Err(PlaybillError::SandboxConflict {
                        allow: allow.clone(),
                        deny: deny.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    /// Does the policy let this path be written?
    ///
    /// A deny rule always wins. This is the manifest's answer, not the
    /// sandbox's: the runtime sandbox is the authority.
    pub fn allows(&self, path: &str) -> bool {
        if self.deny.iter().any(|rule| glob::glob_match(rule, path)) {
            return false;
        }
        self.allow_write
            .iter()
            .any(|rule| glob::glob_match(rule, path))
    }
}

fn child_path(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{}.{}", path, key)
    }
}

fn as_map<'a>(value: &'a Yaml, path: &str) -> Result<&'a [(String, Yaml)], PlaybillError> {
    value.as_map().ok_or_else(|| PlaybillError::TypeMismatch {
        path: path.to_string(),
        expected: "mapping",
        found: value.type_name(),
    })
}

fn field<'a>(map: &'a [(String, Yaml)], key: &str, path: &str) -> Result<&'a Yaml, PlaybillError> {
    map.iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .ok_or_else(|| PlaybillError::MissingField {
            path: path.to_string(),
        })
}

fn reject_unknown(
    map: &[(String, Yaml)],
    allowed: &[&str],
    path: &str,
) -> Result<(), PlaybillError> {
    for (key, _) in map {
        if !allowed.contains(&key.as_str()) {
            return Err(PlaybillError::UnknownField {
                path: child_path(path, key),
            });
        }
    }
    Ok(())
}

/// Remove the digit separators YAML allows, if they are placed legally.
///
/// The guide's own manifest writes `yaw_ms: 300_000`, so a playbill that
/// cannot read that is not reading the guide.
fn clean_number(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c == '_' {
            let prev = if i == 0 {
                None
            } else {
                chars.get(i - 1).copied()
            };
            let next = chars.get(i + 1).copied();
            match (prev, next) {
                (Some(p), Some(n)) if p.is_ascii_digit() && n.is_ascii_digit() => {}
                _ => return None,
            }
            continue;
        }
        out.push(c);
    }
    Some(out)
}

fn str_field(map: &[(String, Yaml)], key: &str, path: &str) -> Result<String, PlaybillError> {
    let value = field(map, key, path)?;
    let scalar = value
        .as_scalar()
        .ok_or_else(|| PlaybillError::TypeMismatch {
            path: path.to_string(),
            expected: "string",
            found: value.type_name(),
        })?;
    Ok(scalar.text.clone())
}

fn num_field(map: &[(String, Yaml)], key: &str, path: &str) -> Result<f64, PlaybillError> {
    let value = field(map, key, path)?;
    let scalar = value
        .as_scalar()
        .ok_or_else(|| PlaybillError::TypeMismatch {
            path: path.to_string(),
            expected: "number",
            found: value.type_name(),
        })?;
    if scalar.quoted {
        return Err(PlaybillError::TypeMismatch {
            path: path.to_string(),
            expected: "number",
            found: "string",
        });
    }
    let cleaned = clean_number(&scalar.text).ok_or_else(|| PlaybillError::TypeMismatch {
        path: path.to_string(),
        expected: "number",
        found: "scalar",
    })?;
    let parsed: f64 = cleaned.parse().map_err(|_| PlaybillError::TypeMismatch {
        path: path.to_string(),
        expected: "number",
        found: "scalar",
    })?;
    if !parsed.is_finite() {
        return Err(PlaybillError::OutOfRange {
            path: path.to_string(),
            value: scalar.text.clone(),
            rule: "a number must be finite",
        });
    }
    Ok(parsed)
}

fn u64_field(map: &[(String, Yaml)], key: &str, path: &str) -> Result<u64, PlaybillError> {
    let value = field(map, key, path)?;
    let scalar = value
        .as_scalar()
        .ok_or_else(|| PlaybillError::TypeMismatch {
            path: path.to_string(),
            expected: "whole number",
            found: value.type_name(),
        })?;
    if scalar.quoted {
        return Err(PlaybillError::TypeMismatch {
            path: path.to_string(),
            expected: "whole number",
            found: "string",
        });
    }
    let cleaned = clean_number(&scalar.text).ok_or_else(|| PlaybillError::TypeMismatch {
        path: path.to_string(),
        expected: "whole number",
        found: "scalar",
    })?;
    cleaned
        .parse::<u64>()
        .map_err(|_| PlaybillError::TypeMismatch {
            path: path.to_string(),
            expected: "whole number",
            found: "scalar",
        })
}

fn u32_field(map: &[(String, Yaml)], key: &str, path: &str) -> Result<u32, PlaybillError> {
    let value = u64_field(map, key, path)?;
    u32::try_from(value).map_err(|_| PlaybillError::OutOfRange {
        path: path.to_string(),
        value: value.to_string(),
        rule: "the number is too large",
    })
}

fn u8_field(map: &[(String, Yaml)], key: &str, path: &str) -> Result<u8, PlaybillError> {
    let value = u64_field(map, key, path)?;
    u8::try_from(value).map_err(|_| PlaybillError::OutOfRange {
        path: path.to_string(),
        value: value.to_string(),
        rule: "the number does not fit in one byte",
    })
}

fn str_list_field(
    map: &[(String, Yaml)],
    key: &str,
    path: &str,
) -> Result<Vec<String>, PlaybillError> {
    let value = field(map, key, path)?;
    let items = value.as_seq().ok_or_else(|| PlaybillError::TypeMismatch {
        path: path.to_string(),
        expected: "sequence of strings",
        found: value.type_name(),
    })?;
    let mut out: Vec<String> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let item_path = format!("{}[{}]", path, i);
        let scalar = item
            .as_scalar()
            .ok_or_else(|| PlaybillError::TypeMismatch {
                path: item_path.clone(),
                expected: "string",
                found: item.type_name(),
            })?;
        if scalar.text.trim().is_empty() {
            return Err(PlaybillError::Empty { path: item_path });
        }
        out.push(scalar.text.clone());
    }
    Ok(out)
}
