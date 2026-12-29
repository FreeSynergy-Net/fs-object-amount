//! Pattern: Value kind of the object contract - the amount as a kind of object (`AmountKind`), with its value type [`Amount`] and its
//! refusal [`AmountProblem`].
//!
//! An amount is an exact decimal number: digits and a scale, checked once at the edge (at most 18 digits, at most 12 after the point), never a
//! binary float. `Display` writes the digits back as they were read (`1.50` stays `1.50`); equality and hash are those of the number
//! (`1.5` equals `1.50`). Money will reuse it. Not here: a unit (`fs-object-unit`), an amount in a unit (`fs-object-quantity`),
//! a currency. The crate depends on `fs-core-objects` only. The optional feature `serde` adds the text forms.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod amount;
mod kind;
mod problem;
#[cfg(feature = "serde")]
mod serde_text;

pub use amount::{AMOUNT_DIGITS_MAX, AMOUNT_SCALE_MAX, Amount};
pub use kind::AmountKind;
pub use problem::AmountProblem;
