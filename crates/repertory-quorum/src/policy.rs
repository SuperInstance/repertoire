//! The quorum's law: how many voices, and how much doubt.

use crate::cell::Timbre;
use crate::error::QuorumError;
use crate::vote::Vote;

/// The rule a role's manifest carries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuorumRule {
    /// How many voices must have spoken.
    pub min_votes: u32,
    /// How much doubt is tolerated past the balance.
    pub doubt_threshold: f64,
}

impl QuorumRule {
    /// The rule, checked.
    pub fn new(min_votes: u32, doubt_threshold: f64) -> Result<QuorumRule, QuorumError> {
        if !(0.0..=1.0).contains(&doubt_threshold) {
            return Err(QuorumError::InvalidThreshold {
                value: doubt_threshold,
            });
        }
        Ok(QuorumRule {
            min_votes,
            doubt_threshold,
        })
    }

    /// Is the vote settled?
    ///
    /// Two things have to hold. Enough voices must have spoken, and the
    /// balance must beat the bar.
    ///
    /// The bar is the doubt raised by the threshold: `doubt * (1 +
    /// threshold)`. The threshold is a **fraction of the doubt**, not an
    /// absolute amount, and the guide's wording ("balance > doubt +
    /// threshold") does not say which it is. The fraction reading is the
    /// one that does something: the balance and the doubt are whole
    /// numbers, so adding 0.15 to a doubt of ten changes nothing at all,
    /// while raising the bar by fifteen percent of the doubt makes the
    /// rule bite. A manifest that means an absolute bar can say so by
    /// writing a threshold of one or more.
    pub fn settled(&self, vote: &Vote, voices_cast: u32) -> bool {
        if voices_cast < self.min_votes {
            return false;
        }
        let bar = vote.doubt as f64 * (1.0 + self.doubt_threshold);
        let net = vote.net as f64;
        net > bar || net < -bar
    }

    /// The outcome, with the reason it is or is not settled.
    pub fn outcome(&self, vote: &Vote, voices_cast: u32) -> QuorumOutcome {
        QuorumOutcome {
            verdict: vote.verdict(),
            settled: self.settled(vote, voices_cast),
            net: vote.net,
            doubt: vote.doubt,
            voices_cast,
            min_votes: self.min_votes,
        }
    }
}

/// What the quorum made of a vote.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuorumOutcome {
    /// The vote's own verdict.
    pub verdict: Timbre,
    /// Whether the rule says the vote is settled.
    pub settled: bool,
    /// The balance.
    pub net: i64,
    /// The doubt.
    pub doubt: i64,
    /// How many voices spoke.
    pub voices_cast: u32,
    /// How many voices the rule needs.
    pub min_votes: u32,
}
