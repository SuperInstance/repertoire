//! Boltzmann casting: who plays, and how hard.

use crate::error::DirectorError;

/// One role's chance of being cast.
#[derive(Debug, Clone, PartialEq)]
pub struct CastWeight {
    /// The role.
    pub role: String,
    /// Its chance, from 0 to 1.
    pub probability: f64,
}

/// The caster.
///
/// The guide gives the rule: `w_r` is proportional to `exp(Q_r / T_explore)`,
/// where `Q_r` is the role's quality and `T_explore` is the exploration
/// temperature. A low temperature means the best role takes the scene; a
/// high temperature means the casting is close to a draw.
///
/// The arithmetic is done with the largest quality taken out first, so a
/// quality of a thousand does not overflow into a NaN.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoltzmannCaster {
    temperature: f64,
}

impl BoltzmannCaster {
    /// A caster at the given exploration temperature.
    pub fn new(temperature: f64) -> Result<BoltzmannCaster, DirectorError> {
        if !temperature.is_finite() || temperature <= 0.0 {
            return Err(DirectorError::InvalidTemperature { temperature });
        }
        Ok(BoltzmannCaster { temperature })
    }

    /// The exploration temperature.
    pub fn temperature(&self) -> f64 {
        self.temperature
    }

    /// Cast the scene: the chance of every role.
    pub fn cast(&self, qualities: &[(String, f64)]) -> Result<Vec<CastWeight>, DirectorError> {
        if qualities.is_empty() {
            return Err(DirectorError::EmptyCast);
        }
        for (role, quality) in qualities {
            if !quality.is_finite() {
                return Err(DirectorError::NonFiniteQuality {
                    role: role.clone(),
                    value: *quality,
                });
            }
        }
        let mut seen: Vec<&str> = Vec::new();
        for (role, _) in qualities {
            if seen.contains(&role.as_str()) {
                return Err(DirectorError::DuplicateRole { role: role.clone() });
            }
            seen.push(role.as_str());
        }

        let best = qualities
            .iter()
            .map(|(_, q)| *q)
            .fold(f64::NEG_INFINITY, f64::max);
        let weights: Vec<f64> = qualities
            .iter()
            .map(|(_, q)| ((q - best) / self.temperature).exp())
            .collect();
        let total: f64 = weights.iter().sum();
        if !total.is_finite() || total <= 0.0 {
            return Err(DirectorError::Runtime {
                message: "the casting weights did not add up".to_string(),
            });
        }
        Ok(qualities
            .iter()
            .zip(weights.iter())
            .map(|((role, _), w)| CastWeight {
                role: role.clone(),
                probability: w / total,
            })
            .collect())
    }

    /// The cast in playing order: the likeliest first, and the name breaks
    /// a tie so the order never depends on the input order.
    pub fn order(weights: &[CastWeight]) -> Vec<String> {
        let mut sorted: Vec<&CastWeight> = weights.iter().collect();
        sorted.sort_by(|a, b| {
            b.probability
                .partial_cmp(&a.probability)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.role.cmp(&b.role))
        });
        sorted.into_iter().map(|w| w.role.clone()).collect()
    }
}
