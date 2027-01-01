//! Why a text is no amount.
//!
//! Pattern: Value Object - a closed list of faults with a stable kebab word each.

use std::fmt;

/// Why a text or a pair of digits is no amount.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AmountProblem {
    /// Nothing typed.
    Empty,
    /// More digits than an amount holds.
    TooLong,
    /// A character an amount does not hold (a sign other than `-`, a leading zero, a negative zero, a space, an exponent).
    Character,
    /// A scale over the most digits after the point.
    OutOfRange,
}

impl AmountProblem {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Empty => "amount-empty",
            Self::TooLong => "amount-too-long",
            Self::Character => "amount-character",
            Self::OutOfRange => "amount-out-of-range",
        }
    }
}

impl fmt::Display for AmountProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for AmountProblem {}
