//! The ExoJ index: the compiled scripts the house can play by itself.

use crate::deadband::Deadband;
use crate::error::ExoError;

/// One compiled script.
#[derive(Debug, Clone, PartialEq)]
pub struct ExoArtifact {
    /// The situation this script answers.
    pub situation_hash: String,
    /// The script to run.
    pub script: String,
    /// The band of the situation.
    pub band: f64,
    /// The yaw time of the situation.
    pub yaw_ms: u64,
    /// The rung of the ladder it sits on.
    pub rung: u8,
    /// The weave version that made it.
    pub weave_version: String,
    /// The seal.
    pub seal: String,
    /// How it was promoted.
    pub promoted_via: String,
}

/// Why the house woke up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WakeReason {
    /// The measurement left the band.
    BandBreach {
        /// How far it was from perfect.
        deviation: f64,
    },
    /// The yaw time ran out.
    YawExpired {
        /// How long it had been running.
        elapsed_ms: u64,
    },
}

/// What the house does with a situation.
#[derive(Debug, Clone, PartialEq)]
pub enum ExoDecision {
    /// Run the script: no tokens.
    Autoplay {
        /// The script to run.
        script: String,
        /// The band it was found under.
        band: f64,
        /// The yaw time it was found under.
        yaw_ms: u64,
    },
    /// Wake the cast.
    Wake {
        /// Why.
        reason: WakeReason,
    },
    /// There is no script for this situation.
    NoMatch,
}

/// The sealer.
///
/// The real seal is the weaver's sha256-plus-mtime seal, and it belongs to
/// the exoj crate. This trait is where that would be plugged in; the
/// sealer here is deterministic and is **not** cryptographic.
pub trait Sealer {
    /// The seal of an artifact.
    fn seal(&self, artifact: &ExoArtifact) -> String;
}

/// A deterministic stand-in for the weaver's seal.
///
/// It hashes the artifact's own fields. It is not sha256 and it does not
/// prove anything about a file on disk.
#[derive(Debug, Clone, Copy, Default)]
pub struct DeterministicSealer;

impl Sealer for DeterministicSealer {
    fn seal(&self, artifact: &ExoArtifact) -> String {
        let bytes = format!(
            "{}|{}|{}|{}|{}|{}|{}",
            artifact.situation_hash,
            artifact.script,
            artifact.band,
            artifact.yaw_ms,
            artifact.rung,
            artifact.weave_version,
            artifact.promoted_via
        );
        repertoire_digest::hex64(repertoire_digest::fnv1a64(bytes.as_bytes()))
    }
}

/// The index of compiled scripts.
#[derive(Debug, Clone, Default)]
pub struct ExoIndex {
    artifacts: Vec<ExoArtifact>,
}

impl ExoIndex {
    /// An empty index.
    pub fn new() -> ExoIndex {
        ExoIndex::default()
    }

    /// Put an artifact in the index.
    pub fn insert(&mut self, artifact: ExoArtifact) -> Result<(), ExoError> {
        if artifact.situation_hash.trim().is_empty() {
            return Err(ExoError::EmptyField {
                path: "situation_hash".to_string(),
            });
        }
        if self
            .artifacts
            .iter()
            .any(|a| a.situation_hash == artifact.situation_hash)
        {
            return Err(ExoError::DuplicateSituation {
                situation_hash: artifact.situation_hash,
            });
        }
        self.artifacts.push(artifact);
        Ok(())
    }

    /// Put an artifact in the index, but only if its seal holds.
    pub fn insert_sealed(
        &mut self,
        mut artifact: ExoArtifact,
        sealer: &dyn Sealer,
    ) -> Result<(), ExoError> {
        let computed = sealer.seal(&artifact);
        if artifact.seal != computed {
            return Err(ExoError::SealMismatch {
                claimed: artifact.seal.clone(),
                computed,
            });
        }
        artifact.seal = computed;
        self.insert(artifact)
    }

    /// The artifact for a situation.
    pub fn lookup(&self, situation_hash: &str) -> Option<&ExoArtifact> {
        self.artifacts
            .iter()
            .find(|a| a.situation_hash == situation_hash)
    }

    /// How many artifacts are in the index.
    pub fn len(&self) -> usize {
        self.artifacts.len()
    }

    /// Whether the index is empty.
    pub fn is_empty(&self) -> bool {
        self.artifacts.is_empty()
    }

    /// What the house does with a situation.
    pub fn decide(
        &self,
        situation_hash: &str,
        score: f64,
        elapsed_ms: u64,
    ) -> Result<ExoDecision, ExoError> {
        let artifact = match self.lookup(situation_hash) {
            Some(a) => a,
            None => return Ok(ExoDecision::NoMatch),
        };
        let deadband = Deadband::new(artifact.band, artifact.yaw_ms)?;
        let decision = deadband.evaluate(score, elapsed_ms)?;
        if decision.gate == crate::deadband::Gate::Autoplay {
            return Ok(ExoDecision::Autoplay {
                script: artifact.script.clone(),
                band: artifact.band,
                yaw_ms: artifact.yaw_ms,
            });
        }
        let reason = if decision.yaw_expired {
            WakeReason::YawExpired { elapsed_ms }
        } else {
            WakeReason::BandBreach {
                deviation: decision.deviation,
            }
        };
        Ok(ExoDecision::Wake { reason })
    }
}
