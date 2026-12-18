//! Personal national ID (Code Melli) validation.

use crate::digits::decimal_value;
use crate::normalization::{Format, canonicalize_with, require_length};
use crate::validated::validated_type;
use crate::{ValidationError, ValidationErrorKind as Kind, ValidationPolicy};

validated_type!(
    /// A ten-digit personal national ID with a valid modulo-11 check digit.
    IranNationalId
);

fn normalize(input: &str, policy: ValidationPolicy) -> Result<String, ValidationError> {
    let format = Format::NationalId;
    let output = canonicalize_with(input, format, policy)?;
    check_canonical(&output, format)?;
    Ok(output)
}

pub(crate) fn check_canonical(input: &str, format: Format) -> Result<(), ValidationError> {
    require_length(input, 10, format)?;
    let digits = input.as_bytes();
    if digits.iter().all(|digit| *digit == digits[0]) {
        return Err(ValidationError::new(format, Kind::Placeholder));
    }

    let sum: u16 = (2..=10)
        .rev()
        .zip(&digits[..9])
        .map(|(weight, &digit)| weight * decimal_value(digit))
        .sum();
    let remainder = sum % 11;
    let check = if remainder < 2 {
        remainder
    } else {
        11 - remainder
    };
    if check != decimal_value(digits[9]) {
        return Err(ValidationError::new(format, Kind::InvalidChecksum));
    }
    Ok(())
}
