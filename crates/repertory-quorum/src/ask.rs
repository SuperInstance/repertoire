//! Asking voice by voice, and stopping when it is settled.

use crate::cell::{Cell, Timbre};
use crate::error::QuorumError;
use crate::vote::{tally, Vote};

/// One vote, asked voice by voice, that stops when it is settled.
///
/// The voices live in the caller's list, so an answer can come late, come
/// twice, or be corrected, and it counts once.
pub struct Ask<'a> {
    weights: &'a [Cell],
    voices: &'a mut [Timbre],
    vote: Vote,
    heavy: u8,
    at: usize,
}

impl<'a> Ask<'a> {
    /// An ask over the given weights.
    pub fn new(weights: &'a [Cell], voices: &'a mut [Timbre]) -> Result<Ask<'a>, QuorumError> {
        if weights.len() != voices.len() {
            return Err(QuorumError::LengthMismatch {
                weights: weights.len(),
                voices: voices.len(),
            });
        }
        if weights.is_empty() {
            return Err(QuorumError::EmptyWeights);
        }
        Ok(Ask {
            vote: tally(weights, voices),
            weights,
            voices,
            heavy: Cell::MOST,
            at: 0,
        })
    }

    /// The balance must rise above `bar` instead of above zero.
    pub fn with_bar(mut self, bar: i64) -> Ask<'a> {
        self.vote.net -= bar;
        self
    }

    /// Whom to ask next: the heaviest that has not spoken and was not
    /// named yet. `None` when the vote is settled.
    ///
    /// This is not an iterator: it asks one question at a time, and the
    /// caller decides when to hear the answer.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<usize> {
        if self.vote.verdict() != Timbre::Abstain {
            return None;
        }
        while self.heavy > 0 {
            let open = |i: &usize| {
                let w = self.weights[*i];
                w.amplitude() == self.heavy
                    && w.timbre() != Timbre::Ground
                    && self.voices[*i] == Timbre::Abstain
            };
            if let Some(i) = (self.at..self.weights.len()).find(open) {
                self.at = i + 1;
                return Some(i);
            }
            self.heavy -= 1;
            self.at = 0;
        }
        None
    }

    /// `who` has spoken. The latest answer counts, whatever was said
    /// before.
    pub fn hear(&mut self, who: usize, voice: Timbre) -> Result<(), QuorumError> {
        if who >= self.weights.len() {
            return Err(QuorumError::UnknownVoice { index: who });
        }
        let mut was = Vote::default();
        was.add(self.weights[who], self.voices[who]);
        self.vote.net -= was.net;
        self.vote.doubt -= was.doubt;
        self.vote.add(self.weights[who], voice);
        self.voices[who] = voice;
        Ok(())
    }

    /// Those who have not spoken and could matter.
    pub fn missing(&self) -> impl Iterator<Item = usize> + '_ {
        let counts = |w: Cell| w.amplitude() > 0 && w.timbre() != Timbre::Ground;
        (0..self.weights.len())
            .filter(move |&i| self.voices[i] == Timbre::Abstain && counts(self.weights[i]))
    }

    /// The vote as it stands. A bar is already taken off the balance.
    pub fn vote(&self) -> Vote {
        self.vote
    }
}
