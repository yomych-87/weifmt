//! Decimal formatting for wei amounts using integer arithmetic only.
//!
//! Every value is carried as a `u128`, so the largest representable amount is
//! about 3.4e20 ether. No floating point conversion happens anywhere in this
//! crate.

use std::fmt;

/// Number of wei in a single ether.
pub const WEI_PER_ETHER: u128 = 1_000_000_000_000_000_000;

/// Fractional digits carried by one ether.
pub const DECIMALS: u32 = 18;

/// Errors produced while parsing a wei amount.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatError {
    /// Input was empty after trimming surrounding whitespace.
    Empty,
    /// A character outside `0-9` was found at the given byte offset.
    InvalidDigit { index: usize, ch: char },
    /// The parsed value does not fit into a `u128`.
    Overflow,
    /// A minus sign was supplied, which wei amounts never carry.
    Negative,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormatError::Empty => write!(f, "input is empty"),
            FormatError::InvalidDigit { index, ch } => {
                write!(f, "invalid digit {ch:?} at byte {index}")
            }
            FormatError::Overflow => write!(f, "value exceeds the u128 range"),
            FormatError::Negative => write!(f, "wei amounts are unsigned"),
        }
    }
}

impl std::error::Error for FormatError {}

/// Parse a base-10 wei amount, tolerating surrounding whitespace and an
/// optional leading plus sign.
pub fn parse_wei(input: &str) -> Result<u128, FormatError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(FormatError::Empty);
    }
    if trimmed.starts_with('-') {
        return Err(FormatError::Negative);
    }

    let digits = trimmed.strip_prefix('+').unwrap_or(trimmed);
    if digits.is_empty() {
        return Err(FormatError::Empty);
    }

    let mut total: u128 = 0;
    for (index, ch) in digits.char_indices() {
        let digit = ch
            .to_digit(10)
            .ok_or(FormatError::InvalidDigit { index, ch })?;
        total = total
            .checked_mul(10)
            .and_then(|value| value.checked_add(u128::from(digit)))
            .ok_or(FormatError::Overflow)?;
    }

    Ok(total)
}

/// Render a wei amount as an ether string with up to 18 fractional digits.
pub fn format_ether(wei: u128) -> String {
    format_with_decimals(wei, DECIMALS)
}

/// Render a wei amount as an ether string capped at `decimals` fractional
/// digits. Extra digits are truncated rather than rounded, and trailing zeros
/// are removed from the fractional part.
pub fn format_with_decimals(wei: u128, decimals: u32) -> String {
    let decimals = decimals.min(DECIMALS) as usize;
    let whole = wei / WEI_PER_ETHER;
    let fraction = wei % WEI_PER_ETHER;

    if decimals == 0 || fraction == 0 {
        return whole.to_string();
    }

    let mut digits = format!("{fraction:018}");
    digits.truncate(decimals);
    let trimmed = digits.trim_end_matches('0');
    if trimmed.is_empty() {
        return whole.to_string();
    }

    format!("{whole}.{trimmed}")
}
