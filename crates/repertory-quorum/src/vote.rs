//! The tally: the balance, and the doubt kept apart.

use crate::cell::{Cell, Timbre};

/// A weighted vote.
///
/// The balance is `net`. The doubt is the weight that has not spoken
/// yet, kept apart because it is not a zero. Whatever the missing voices
/// turn out to say, the final balance lies between `net - doubt` and
/// `net + doubt`, and both ends can happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Vote {
    /// For less against, among those who have spoken.
    pub net: i64,
    /// How much weight has not spoken.
    pub doubt: i64,
}

impl Vote {
    /// Add one weight that heard `voice`.
    pub fn add(&mut self, weight: Cell, voice: Timbre) {
        let much = i64::from(weight.amplitude());
        match weight.timbre().times(voice) {
            Timbre::Ground => {}
            Timbre::Attract => self.net += much,
            Timbre::Repel => self.net -= much,
            Timbre::Abstain => self.doubt += much,
        }
    }

    /// Put two parts of one vote together.
    pub fn join(self, other: Vote) -> Vote {
        Vote {
            net: self.net + other.net,
            doubt: self.doubt + other.doubt,
        }
    }

    /// The outcome, if the missing voices cannot change it.
    pub fn verdict(&self) -> Timbre {
        if self.net > self.doubt {
            Timbre::Attract
        } else if self.net < -self.doubt {
            Timbre::Repel
        } else if self.doubt == 0 {
            Timbre::Ground
        } else {
            Timbre::Abstain
        }
    }
}

/// Every weight with its own voice, added up.
///
/// Weights with no voice beside them count as not known, and voices with
/// no weight count for nothing.
pub fn tally(weights: &[Cell], voices: &[Timbre]) -> Vote {
    let heard = weights.len().min(voices.len());
    let mut vote = Vote::default();
    for (weight, voice) in weights.iter().take(heard).zip(voices.iter().take(heard)) {
        vote.add(*weight, *voice);
    }
    for weight in weights.iter().skip(heard) {
        vote.add(*weight, Timbre::Abstain);
    }
    vote
}
