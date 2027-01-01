//! The cell: how much, and which way.

use crate::error::QuorumError;

/// Which way a vote pulls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Timbre {
    /// Known to be nothing.
    Ground,
    /// For.
    Attract,
    /// Against.
    Repel,
    /// Not known yet.
    Abstain,
}

impl Timbre {
    /// All four, by number.
    pub const ALL: [Timbre; 4] = [
        Timbre::Ground,
        Timbre::Attract,
        Timbre::Repel,
        Timbre::Abstain,
    ];

    /// One pull through another.
    ///
    /// Nothing times anything is nothing, and not-known times anything is
    /// not-known. Against an against is for.
    pub const fn times(self, other: Timbre) -> Timbre {
        match (self, other) {
            (Timbre::Ground, _) | (_, Timbre::Ground) => Timbre::Ground,
            (Timbre::Abstain, _) | (_, Timbre::Abstain) => Timbre::Abstain,
            (Timbre::Attract, t) | (t, Timbre::Attract) => t,
            (Timbre::Repel, Timbre::Repel) => Timbre::Attract,
        }
    }

    /// Could this still turn out to be `known`?
    pub const fn could_be(self, known: Timbre) -> bool {
        matches!(self, Timbre::Abstain) || (self as u8) == (known as u8)
    }
}

/// One weight: a timbre and how much of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cell {
    timbre: Timbre,
    amplitude: u8,
}

impl Cell {
    /// The largest amplitude a cell holds.
    pub const MOST: u8 = 63;

    /// A cell of a timbre and an amplitude, or nothing when the amplitude
    /// is too large.
    pub fn new(timbre: Timbre, amplitude: u8) -> Option<Cell> {
        if amplitude > Cell::MOST {
            None
        } else {
            Some(Cell { timbre, amplitude })
        }
    }

    /// A cell from a signed weight, or nothing when the weight does not
    /// fit.
    pub fn signed(weight: i16) -> Result<Cell, QuorumError> {
        let timbre = match weight {
            0 => Timbre::Ground,
            1.. => Timbre::Attract,
            _ => Timbre::Repel,
        };
        let amplitude = weight.unsigned_abs();
        if amplitude > u16::from(Cell::MOST) {
            return Err(QuorumError::AmplitudeTooLarge { weight });
        }
        Ok(Cell {
            timbre,
            amplitude: amplitude as u8,
        })
    }

    /// Which way.
    pub fn timbre(&self) -> Timbre {
        self.timbre
    }

    /// How much.
    pub fn amplitude(&self) -> u8 {
        self.amplitude
    }
}
