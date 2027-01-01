//! `Amount`: an exact decimal number of bounded size, as it is written. Never a binary float.
//!
//! Pattern: Value Object - digits and a scale, checked once at the edge. `Display` writes the digits and the scale back as
//! they were read (`1.50` stays `1.50`); equality and hash are those of the number (`1.5` equals `1.50`).

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::str::FromStr;

use crate::AmountProblem;

/// The most digits (before and after the point together) an amount holds.
pub const AMOUNT_DIGITS_MAX: usize = 18;
/// Ten to the power of [`AMOUNT_DIGITS_MAX`]: a mantissa is below it.
const MANTISSA_LIMIT: u64 = {
    let (mut limit, mut digit) = (1_u64, 0);
    while digit < AMOUNT_DIGITS_MAX {
        limit *= 10;
        digit += 1;
    }
    limit
};
/// The most digits after the point.
pub const AMOUNT_SCALE_MAX: u8 = 12;

/// An exact decimal: `mantissa` times ten to the minus `scale`.
#[derive(Clone, Copy, Debug)]
pub struct Amount {
    mantissa: i64,
    scale: u8,
}

impl Amount {
    /// The amount written as `text`: an optional `-`, digits without a leading zero (a single `0` before the point is fine), and
    /// at most [`AMOUNT_SCALE_MAX`] digits after a point; at most [`AMOUNT_DIGITS_MAX`] digits in all.
    ///
    /// # Errors
    /// `Empty` for no text, `TooLong` for more digits than [`AMOUNT_DIGITS_MAX`], `OutOfRange` for a scale over
    /// [`AMOUNT_SCALE_MAX`], `Character` for anything else (a sign other than `-`, a leading zero, a negative zero, no digit
    /// before or after the point, a space, an exponent).
    pub fn parse(text: &str) -> Result<Self, AmountProblem> {
        if text.is_empty() {
            return Err(AmountProblem::Empty);
        }
        // the longest text is a sign, all digits and a point: a longer text is refused before any scan
        if text.len() > AMOUNT_DIGITS_MAX + 2 {
            return Err(AmountProblem::TooLong);
        }
        let (negative, rest) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (whole, fraction) = match rest.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (rest, None),
        };
        let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
        if whole.is_empty()
            || !digits(whole)
            || fraction.is_some_and(|f| f.is_empty() || !digits(f))
        {
            return Err(AmountProblem::Character);
        }
        if whole.len() > 1 && whole.starts_with('0') {
            return Err(AmountProblem::Character);
        }
        let fraction = fraction.unwrap_or("");
        if whole.len() + fraction.len() > AMOUNT_DIGITS_MAX {
            return Err(AmountProblem::TooLong);
        }
        let scale = u8::try_from(fraction.len()).map_err(|_| AmountProblem::OutOfRange)?;
        if scale > AMOUNT_SCALE_MAX {
            return Err(AmountProblem::OutOfRange);
        }
        let all = format!("{whole}{fraction}");
        let magnitude: i64 = all.parse().map_err(|_| AmountProblem::TooLong)?;
        if negative && magnitude == 0 {
            return Err(AmountProblem::Character);
        }
        Ok(Self {
            mantissa: if negative { -magnitude } else { magnitude },
            scale,
        })
    }

    /// The amount `mantissa` times ten to the minus `scale`, for a reader that computed the digits (a converter): the same bounds as
    /// [`Amount::parse`], and a mantissa of 0 is written without a sign.
    ///
    /// # Errors
    /// `TooLong` for more than [`AMOUNT_DIGITS_MAX`] digits, `OutOfRange` for a scale over [`AMOUNT_SCALE_MAX`].
    pub fn from_parts(mantissa: i64, scale: u8) -> Result<Self, AmountProblem> {
        if scale > AMOUNT_SCALE_MAX {
            return Err(AmountProblem::OutOfRange);
        }
        if mantissa.unsigned_abs() >= MANTISSA_LIMIT {
            return Err(AmountProblem::TooLong);
        }
        Ok(Self { mantissa, scale })
    }

    /// The digits as one integer (`1.50` gives 150).
    #[must_use]
    pub const fn mantissa(&self) -> i64 {
        self.mantissa
    }

    /// The number of digits after the point as written.
    #[must_use]
    pub const fn scale(&self) -> u8 {
        self.scale
    }

    fn at_scale(self, scale: u8) -> i128 {
        i128::from(self.mantissa) * 10_i128.pow(u32::from(scale - self.scale))
    }

    /// The same number with the fewest digits after the point (`1.50` gives mantissa 15, scale 1).
    fn reduced(self) -> (i64, u8) {
        let (mut mantissa, mut scale) = (self.mantissa, self.scale);
        while scale > 0 && mantissa % 10 == 0 {
            mantissa /= 10;
            scale -= 1;
        }
        (mantissa, scale)
    }
}

impl PartialEq for Amount {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Amount {}

impl PartialOrd for Amount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Amount {
    fn cmp(&self, other: &Self) -> Ordering {
        let scale = self.scale.max(other.scale);
        self.at_scale(scale).cmp(&other.at_scale(scale))
    }
}

impl Hash for Amount {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.reduced().hash(state);
    }
}

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.mantissa < 0 { "-" } else { "" };
        let digits = self.mantissa.unsigned_abs().to_string();
        let scale = usize::from(self.scale);
        if scale == 0 {
            return write!(f, "{sign}{digits}");
        }
        let padded = format!("{digits:0>width$}", width = scale + 1);
        let (whole, fraction) = padded.split_at(padded.len() - scale);
        write!(f, "{sign}{whole}.{fraction}")
    }
}

impl FromStr for Amount {
    type Err = AmountProblem;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}
