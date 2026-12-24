#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! Offline validation of Austrian VAT identification numbers.
//!
//! An Austrian VAT identification number is called a UID
//! (*Umsatzsteuer-Identifikationsnummer*). Its canonical form is `ATU`
//! followed by eight ASCII digits. The last digit is a check digit.
//!
//! This crate checks the syntax and the check digit without network access,
//! allocation, dependencies, or the standard library. A successful check does
//! not confirm that a tax authority issued the number or that its registration
//! is active. Use the European Commission's VIES service or Austria's
//! FinanzOnline service for a registration check.
//!
//! # Quick start
//!
//! ```
//! use at_uid_check::{is_valid, Uid};
//!
//! let uid = Uid::parse(" atu 102 230 06 ")?;
//! assert_eq!(uid.as_str(), "ATU10223006");
//! assert_eq!(uid.digits(), "10223006");
//! assert_eq!(uid.check_digit(), 6);
//!
//! assert!(is_valid("U10223006"));
//! assert!(!is_valid("ATU10223007"));
//! # Ok::<(), at_uid_check::Error>(())
//! ```
//!
//! # Accepted input
//!
//! Parsing accepts the full form `ATU10223006` and the national form
//! `U10223006`. ASCII lowercase `atu` and `u` are also accepted. Unicode
//! whitespace can occur before, after, or between the other characters. All
//! whitespace is removed before the length, prefix, digits, and checksum are
//! checked. Punctuation and non-ASCII digits are rejected.
//!
//! Use [`Uid::parse`] to retain a validated value, [`validate`] when only a
//! detailed success or error result is needed, and [`is_valid`] for a boolean
//! result.
//!
//! # Check-digit algorithm
//!
//! Only the seven digits before the final check digit are used. Count their
//! positions from one:
//!
//! 1. Add the digits at positions 1, 3, 5, and 7 without changing them.
//! 2. Multiply each digit at positions 2, 4, and 6 by two. For a two-digit
//!    product, add its decimal digits. For example, `2 × 7 = 14` contributes
//!    `1 + 4 = 5`.
//! 3. Add the three resulting values, the four unchanged digits, and the
//!    Austrian constant `4`.
//! 4. Calculate `(10 - (sum % 10)) % 10`. The result must equal the eighth and
//!    final digit.
//!
//! For the BMF example `ATU10223006`, the first seven digits are `1022300`.
//! Their weighted sum is `1 + 0 + 2 + 4 + 3 + 0 + 0 = 10`. Adding `4` gives
//! `14`, so the required check digit is `(10 - 4) % 10 = 6`.
//!
//! # Source
//!
//! The format and algorithm follow the Austrian Federal Ministry of Finance
//! document [*Information über die Konstruktionsregeln der
//! Umsatzsteuer-Identifikationsnummern (UID)*, November 2020][bmf].
//!
//! [bmf]: https://www.bmf.gv.at/dam/jcr:d6794f8f-d321-43df-9840-1a841f9bf5dc/BMF_UID_Konstruktionsregeln_Stand_November%202020.2025-01-16-13-53-47.pdf

use core::{fmt, str::FromStr};

/// The number of bytes in a canonical Austrian UID.
const CANONICAL_LENGTH: usize = 11;

/// A validated Austrian VAT identification number in canonical form.
///
/// The value always contains uppercase `ATU` followed by eight ASCII digits,
/// and its final digit has passed the checksum test. It is copyable and owns
/// its eleven bytes, so it does not borrow the input string.
///
/// ```
/// use at_uid_check::Uid;
///
/// let uid = Uid::parse("u10223006")?;
/// assert_eq!(uid.to_string(), "ATU10223006");
/// # Ok::<(), at_uid_check::Error>(())
/// ```
#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct Uid([u8; CANONICAL_LENGTH]);

impl Uid {
    /// The number of bytes in a canonical Austrian UID.
    pub const LENGTH: usize = CANONICAL_LENGTH;

    /// Parses and validates an Austrian UID.
    ///
    /// The accepted full and national forms, letter case, and whitespace rules
    /// are described in the [crate-level documentation](crate#accepted-input).
    /// The returned value always uses the canonical `ATU` form.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Empty`] for input that contains only whitespace,
    /// [`Error::InvalidLength`] for an incorrect number of non-whitespace
    /// characters, [`Error::InvalidPrefix`] for an incorrect `ATU` or `U`
    /// prefix, [`Error::InvalidDigit`] for a non-ASCII digit in the numeric
    /// part, and [`Error::InvalidChecksum`] when the final digit is wrong.
    ///
    /// # Examples
    ///
    /// ```
    /// use at_uid_check::{Error, Uid};
    ///
    /// assert_eq!(Uid::parse("ATU10223006")?.as_str(), "ATU10223006");
    /// assert_eq!(Uid::parse("U 102 230 06")?.as_str(), "ATU10223006");
    /// assert_eq!(
    ///     Uid::parse("ATU10223007"),
    ///     Err(Error::InvalidChecksum { expected: 6, actual: 7 }),
    /// );
    /// # Ok::<(), Error>(())
    /// ```
    pub fn parse(input: &str) -> Result<Self, Error> {
        let length = input
            .chars()
            .filter(|character| !character.is_whitespace())
            .count();

        if length == 0 {
            return Err(Error::Empty);
        }
        if length != 9 && length != CANONICAL_LENGTH {
            return Err(Error::InvalidLength { actual: length });
        }

        let has_country_code = length == CANONICAL_LENGTH;
        let prefix = if has_country_code { "ATU" } else { "U" };
        let mut canonical = *b"ATU00000000";

        for (position, (byte_index, character)) in input
            .char_indices()
            .filter(|(_, character)| !character.is_whitespace())
            .enumerate()
        {
            if let Some(expected) = prefix.chars().nth(position) {
                if !character.eq_ignore_ascii_case(&expected) {
                    return Err(Error::InvalidPrefix {
                        index: byte_index,
                        character,
                    });
                }
                continue;
            }

            if !character.is_ascii_digit() {
                return Err(Error::InvalidDigit {
                    index: byte_index,
                    character,
                });
            }

            let output_index = if has_country_code {
                position
            } else {
                position + 2
            };
            canonical[output_index] = character as u8;
        }

        let expected = calculate_check_digit(&canonical);
        let actual = canonical[CANONICAL_LENGTH - 1] - b'0';
        if actual != expected {
            return Err(Error::InvalidChecksum { expected, actual });
        }

        Ok(Self(canonical))
    }

    /// Returns the canonical `ATU` representation.
    ///
    /// ```
    /// # use at_uid_check::Uid;
    /// let uid = Uid::parse("U10223006")?;
    /// assert_eq!(uid.as_str(), "ATU10223006");
    /// # Ok::<(), at_uid_check::Error>(())
    /// ```
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.0).expect("a validated UID contains only ASCII")
    }

    /// Returns the canonical representation as eleven ASCII bytes.
    ///
    /// The returned array is borrowed from the validated value.
    pub fn as_bytes(&self) -> &[u8; CANONICAL_LENGTH] {
        &self.0
    }

    /// Returns all eight digits, including the final check digit.
    ///
    /// Leading zeroes are preserved.
    pub fn digits(&self) -> &str {
        &self.as_str()[3..]
    }

    /// Returns the validated final digit as a number from `0` through `9`.
    pub fn check_digit(&self) -> u8 {
        self.0[CANONICAL_LENGTH - 1] - b'0'
    }
}

impl AsRef<str> for Uid {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Debug for Uid {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Uid").field(&self.as_str()).finish()
    }
}

impl fmt::Display for Uid {
    /// Writes the canonical `ATU` representation.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Uid {
    type Err = Error;

    /// Parses a UID with the same rules as [`Uid::parse`].
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input)
    }
}

impl TryFrom<&str> for Uid {
    type Error = Error;

    /// Converts text into a validated UID with the same rules as
    /// [`Uid::parse`].
    fn try_from(input: &str) -> Result<Self, Self::Error> {
        Self::parse(input)
    }
}

/// An error returned when text is not a structurally valid Austrian UID.
///
/// Every variant identifies one validation failure. Checksum errors include
/// both the required and supplied digits so callers can produce their own
/// diagnostics. Character positions are zero-based byte offsets in the
/// original input, including any whitespace before the character.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum Error {
    /// The input is empty or contains only whitespace.
    Empty,

    /// The input does not contain exactly nine or eleven non-whitespace
    /// characters.
    InvalidLength {
        /// The number of non-whitespace characters found in the input.
        actual: usize,
    },

    /// The input has an incorrect `ATU` or `U` prefix.
    InvalidPrefix {
        /// The zero-based byte offset of the unexpected character in the
        /// original input.
        index: usize,
        /// The unexpected character found at `index`.
        character: char,
    },

    /// The numeric part contains a character other than an ASCII digit.
    InvalidDigit {
        /// The zero-based byte offset of the unexpected character in the
        /// original input.
        index: usize,
        /// The unexpected character found at `index`.
        character: char,
    },

    /// The final digit does not match the calculated check digit.
    InvalidChecksum {
        /// The check digit required by the first seven digits.
        expected: u8,
        /// The check digit supplied in the input.
        actual: u8,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("the UID is empty or contains only whitespace"),
            Self::InvalidLength { actual } => write!(
                formatter,
                "invalid UID length: expected 9 or 11 non-whitespace characters, found {actual}"
            ),
            Self::InvalidPrefix { index, character } => write!(
                formatter,
                "invalid UID prefix at byte {index}: expected `ATU` or `U`, found {character:?}"
            ),
            Self::InvalidDigit { index, character } => write!(
                formatter,
                "invalid UID digit at byte {index}: expected an ASCII digit, found {character:?}"
            ),
            Self::InvalidChecksum { expected, actual } => write!(
                formatter,
                "invalid UID checksum: expected check digit {expected}, found {actual}"
            ),
        }
    }
}

impl core::error::Error for Error {}

/// Checks an Austrian UID and returns a detailed error on failure.
///
/// This function applies the same input rules as [`Uid::parse`]. Use that
/// method instead when the validated canonical value is needed.
///
/// # Errors
///
/// Returns the first [`Error`] found during whitespace removal, length,
/// prefix, digit, or checksum validation.
///
/// ```
/// use at_uid_check::{validate, Error};
///
/// assert_eq!(validate("ATU10223006"), Ok(()));
/// assert_eq!(validate(" \t\n"), Err(Error::Empty));
/// ```
pub fn validate(input: &str) -> Result<(), Error> {
    Uid::parse(input).map(|_| ())
}

/// Returns `true` when `input` is a structurally valid Austrian UID.
///
/// This is a convenience wrapper around [`validate`]. Use [`Uid::parse`] or
/// [`validate`] when the caller needs an error reason.
///
/// ```
/// assert!(at_uid_check::is_valid("atu 102 230 06"));
/// assert!(!at_uid_check::is_valid("DEU10223006"));
/// ```
#[must_use]
pub fn is_valid(input: &str) -> bool {
    validate(input).is_ok()
}

fn calculate_check_digit(canonical: &[u8; CANONICAL_LENGTH]) -> u8 {
    let sum = canonical[3..10]
        .iter()
        .enumerate()
        .map(|(position, digit)| {
            let value = digit - b'0';
            if position % 2 == 0 {
                value
            } else {
                let doubled = value * 2;
                (doubled / 10) + (doubled % 10)
            }
        })
        .sum::<u8>();

    (10 - ((sum + 4) % 10)) % 10
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bmf_worked_example_has_check_digit_six() {
        let canonical = *b"ATU10223006";
        assert_eq!(calculate_check_digit(&canonical), 6);
    }

    #[test]
    fn doubling_reduces_two_digit_products_to_their_digit_sum() {
        let canonical = *b"ATU09090900";
        let sum_of_even_positions = 9 + 9 + 9;
        let sum_of_odd_positions = 0;
        let expected = (10 - ((sum_of_even_positions + sum_of_odd_positions + 4) % 10)) % 10;
        assert_eq!(calculate_check_digit(&canonical), expected);
    }

    #[test]
    fn zero_body_has_check_digit_six() {
        assert_eq!(calculate_check_digit(b"ATU00000000"), 6);
    }
}
