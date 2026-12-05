//! The exact decimal amount the words are written from.

use std::fmt;
use std::str::FromStr;

use laravel::numeric::Decimal;

use crate::error::Error;
use crate::words;

/// An exact decimal amount, ready to be written in Thai words.
///
/// It holds every digit it was given, so nothing is lost to binary floating point. Create one from
/// a [`Decimal`] (the framework's type for money columns), from any integer, or by parsing decimal
/// text such as `"1234.50"`:
///
/// ```
/// use baht_text::Amount;
/// use laravel::numeric::Decimal;
///
/// let from_text: Amount = "1234.50".parse()?;
/// let from_decimal = Amount::from("1234.5".parse::<Decimal>()?);
///
/// assert_eq!(from_text, from_decimal);
/// assert_eq!(from_text.baht_text(), "หนึ่งพันสองร้อยสามสิบสี่บาทห้าสิบสตางค์");
/// assert_eq!(Amount::from(-7_i64).to_string(), "-7");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// Trailing zeros after the decimal point carry no meaning here: `"1.50"` and `"1.5"` are the same
/// amount, and [`Display`](fmt::Display) writes `1.5`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Amount {
    negative: bool,
    /// Digits before the point, most significant first, without leading zeros. Empty for zero.
    integer: Vec<u8>,
    /// Digits after the point, without trailing zeros.
    fraction: Vec<u8>,
}

impl Amount {
    fn new(negative: bool, mut integer: Vec<u8>, mut fraction: Vec<u8>) -> Self {
        let leading_zeros = integer.iter().take_while(|digit| **digit == 0).count();
        integer.drain(..leading_zeros);
        while fraction.last() == Some(&0) {
            fraction.pop();
        }
        let negative = negative && !(integer.is_empty() && fraction.is_empty());
        Self {
            negative,
            integer,
            fraction,
        }
    }

    /// Reads the text a [`Decimal`] displays: an optional sign, digits with an optional point, and
    /// an optional exponent, which `Decimal` writes only for values too long to write in full.
    fn from_decimal_text(text: &str) -> Option<Self> {
        let (negative, unsigned) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text.strip_prefix('+').unwrap_or(text)),
        };
        let (mantissa, exponent) = match unsigned.split_once(['e', 'E']) {
            Some((mantissa, exponent)) => (mantissa, exponent.parse::<i64>().ok()?),
            None => (unsigned, 0),
        };
        let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        if (integer.is_empty() && fraction.is_empty())
            || !integer
                .bytes()
                .chain(fraction.bytes())
                .all(|byte| byte.is_ascii_digit())
        {
            return None;
        }

        let mut digits: Vec<u8> = integer
            .bytes()
            .chain(fraction.bytes())
            .map(|byte| byte - b'0')
            .collect();
        // Where the point falls in `digits`, counted from the left, once the exponent moves it.
        let mut point = i64::try_from(integer.len()).ok()?.checked_add(exponent)?;
        if point < 0 {
            let padding = usize::try_from(point.unsigned_abs()).ok()?;
            digits.splice(0..0, std::iter::repeat_n(0, padding));
            point = 0;
        }
        let point = usize::try_from(point).ok()?;
        if point > digits.len() {
            digits.resize(point, 0);
        }
        let fraction = digits.split_off(point);
        Some(Self::new(negative, digits, fraction))
    }

    /// Writes the amount as Excel's `BAHTTEXT` does: baht, then satang rounded to two places, half
    /// away from zero. See [`baht_text()`](crate::baht_text()).
    #[must_use]
    pub fn baht_text(&self) -> String {
        let (integer, satang) = self.rounded_to_satang();
        words::baht(self.negative, &integer, satang)
    }

    /// Writes the amount as a plain number with no unit, reading the digits after the point one by
    /// one. See [`number_text()`](crate::number_text()).
    #[must_use]
    pub fn number_text(&self) -> String {
        words::number(self.negative, &self.integer, &self.fraction)
    }

    /// The baht digits and the satang, rounded half away from zero to two places.
    fn rounded_to_satang(&self) -> (Vec<u8>, u8) {
        let digit = |index: usize| self.fraction.get(index).copied().unwrap_or(0);
        let mut integer = self.integer.clone();
        let mut satang = digit(0) * 10 + digit(1);

        if digit(2) >= 5 {
            satang += 1;
        }
        if satang == 100 {
            satang = 0;
            increment(&mut integer);
        }
        (integer, satang)
    }
}

/// Adds one to a number written as decimal digits, most significant first.
fn increment(digits: &mut Vec<u8>) {
    for digit in digits.iter_mut().rev() {
        if *digit == 9 {
            *digit = 0;
        } else {
            *digit += 1;
            return;
        }
    }
    digits.insert(0, 1);
}

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = String::with_capacity(self.integer.len() + self.fraction.len() + 2);
        if self.negative {
            text.push('-');
        }
        if self.integer.is_empty() {
            text.push('0');
        }
        text.extend(self.integer.iter().map(|digit| char::from(b'0' + digit)));
        if !self.fraction.is_empty() {
            text.push('.');
            text.extend(self.fraction.iter().map(|digit| char::from(b'0' + digit)));
        }
        f.pad(&text)
    }
}

impl FromStr for Amount {
    type Err = Error;

    /// Reads decimal text the way [`Decimal`] does: an optional sign, ASCII digits with at most one
    /// point, and an optional exponent, such as `1234.50`, `-0.25` or `1e6`. Thousands separators,
    /// spaces and Thai digits are errors.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let decimal: Decimal = text
            .parse()
            .map_err(|error| Error::unreadable(text, error))?;
        Ok(Self::from(&decimal))
    }
}

impl TryFrom<&str> for Amount {
    type Error = Error;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl TryFrom<&String> for Amount {
    type Error = Error;

    fn try_from(text: &String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl TryFrom<f64> for Amount {
    type Error = Error;

    /// Converts a float through its decimal text, never through float arithmetic.
    ///
    /// Rust writes a float as the shortest decimal that reads back as the same float, so `0.1`
    /// becomes the amount `0.1`, not the `0.1000000000000000055…` the float holds. A sum that has
    /// already drifted keeps its drift (`0.1 + 0.2` is `0.30000000000000004`), which the satang
    /// rounding usually hides. Prefer a [`Decimal`] for money.
    ///
    /// # Errors
    ///
    /// Returns an error for `NaN` and the infinities.
    fn try_from(value: f64) -> Result<Self, Self::Error> {
        if !value.is_finite() {
            return Err(Error::not_finite(value));
        }
        let text = value.to_string();
        Self::from_decimal_text(&text).ok_or_else(|| Error::unreadable(&text, "invalid decimal"))
    }
}

impl From<&Decimal> for Amount {
    fn from(decimal: &Decimal) -> Self {
        if decimal.is_zero() {
            return Self::default();
        }
        let text = decimal.to_string();
        Self::from_decimal_text(&text)
            .unwrap_or_else(|| unreachable!("a Decimal displays as decimal text, not `{text}`"))
    }
}

impl From<Decimal> for Amount {
    fn from(decimal: Decimal) -> Self {
        Self::from(&decimal)
    }
}

impl From<&Self> for Amount {
    fn from(amount: &Self) -> Self {
        amount.clone()
    }
}

fn digits_of(mut value: u128) -> Vec<u8> {
    let mut digits = Vec::with_capacity(39);
    while value > 0 {
        digits.push(u8::try_from(value % 10).unwrap_or_default());
        value /= 10;
    }
    digits.reverse();
    digits
}

macro_rules! from_unsigned {
    ($($kind:ty),+ $(,)?) => {
        $(
            impl From<$kind> for Amount {
                fn from(value: $kind) -> Self {
                    Self::new(false, digits_of(value as u128), Vec::new())
                }
            }
        )+
    };
}

macro_rules! from_signed {
    ($($kind:ty),+ $(,)?) => {
        $(
            impl From<$kind> for Amount {
                fn from(value: $kind) -> Self {
                    Self::new(value < 0, digits_of(value.unsigned_abs() as u128), Vec::new())
                }
            }
        )+
    };
}

from_unsigned!(u8, u16, u32, u64, u128, usize);
from_signed!(i8, i16, i32, i64, i128, isize);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_text_a_decimal_displays() {
        for (text, expected) in [
            ("0", "0"),
            ("-0.00", "0"),
            ("+12.340", "12.34"),
            ("007", "7"),
            (".5", "0.5"),
            ("5.", "5"),
            ("1E+3", "1000"),
            ("1.5e2", "150"),
            ("12E-4", "0.0012"),
            ("-1.25E1", "-12.5"),
        ] {
            assert_eq!(
                Amount::from_decimal_text(text).unwrap().to_string(),
                expected,
                "{text}"
            );
        }
        for text in ["", "-", ".", "1.2.3", "1,000", "1e", "๑"] {
            assert_eq!(Amount::from_decimal_text(text), None, "{text}");
        }
    }

    #[test]
    fn rounds_to_satang_half_away_from_zero() {
        for (text, integer, satang) in [
            ("0.004", "", 0),
            ("0.005", "", 1),
            ("0.994", "", 99),
            ("0.995", "1", 0),
            ("9.999", "10", 0),
            ("99.995", "100", 0),
        ] {
            let amount: Amount = text.parse().unwrap();
            let (digits, rounded) = amount.rounded_to_satang();
            let digits: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
            assert_eq!((digits.as_str(), rounded), (integer, satang), "{text}");
        }
    }
}
