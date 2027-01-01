//! The deadband and the yaw time.
//!
//! The beam-quilt spec says the deadband is a pair: a band and a yaw
//! time, never a scalar. This crate keeps both and keeps them apart.

use crate::error::ExoError;

/// The tolerance on the edge of the band.
///
/// Small enough that it cannot swallow a real breach, large enough that
/// the arithmetic's last bit cannot decide a scene.
pub const BAND_TOLERANCE: f64 = 1e-9;

/// The band and the yaw time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deadband {
    /// The half-width of the band.
    pub band: f64,
    /// How long the whisper may run, in milliseconds.
    pub yaw_ms: u64,
}

/// What the house does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    /// Run the script: no tokens, the scene plays itself.
    Autoplay,
    /// Wake the cast: the scene runs at full thought.
    Wake,
}

/// The decision, and the numbers behind it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateDecision {
    /// Whether the measurement is inside the band.
    pub in_band: bool,
    /// Whether the yaw time has run out.
    pub yaw_expired: bool,
    /// How far the measurement was from perfect.
    pub deviation: f64,
    /// What the house does.
    pub gate: Gate,
}

impl Deadband {
    /// A deadband, checked.
    pub fn new(band: f64, yaw_ms: u64) -> Result<Deadband, ExoError> {
        if !(0.0..=1.0).contains(&band) {
            return Err(ExoError::InvalidBand { band });
        }
        if yaw_ms == 0 {
            return Err(ExoError::InvalidYaw { yaw_ms });
        }
        Ok(Deadband { band, yaw_ms })
    }

    /// Judge a measurement.
    ///
    /// The measurement is a score between zero and one, where one is
    /// perfect. The band is the distance from perfect that still counts as
    /// inside: a deviation of exactly the band is inside.
    ///
    /// The yaw time is a wall clock. The whisper lives exactly its yaw
    /// time: at `yaw_ms` elapsed it is still running, and one millisecond
    /// later it has expired.
    ///
    /// The band is judged first and the yaw second, and both are reported,
    /// because the two failure modes are different: a breach is a wrong
    /// scene, and an expired yaw is an old scene.
    ///
    /// The edge of the band is decided with a tolerance. In binary
    /// floating point `1.0 - 0.95` is not exactly `0.05`, so without the
    /// tolerance a measurement exactly on the edge would fall outside it,
    /// and which side of the edge a scene landed on would depend on the
    /// last bit of the arithmetic.
    pub fn evaluate(&self, score: f64, elapsed_ms: u64) -> Result<GateDecision, ExoError> {
        if !score.is_finite() {
            return Err(ExoError::NonFiniteScore { score });
        }
        let deviation = (1.0 - score).abs();
        let in_band = deviation <= self.band + BAND_TOLERANCE;
        let yaw_expired = elapsed_ms > self.yaw_ms;
        let gate = if in_band && !yaw_expired {
            Gate::Autoplay
        } else {
            Gate::Wake
        };
        Ok(GateDecision {
            in_band,
            yaw_expired,
            deviation,
            gate,
        })
    }
}
