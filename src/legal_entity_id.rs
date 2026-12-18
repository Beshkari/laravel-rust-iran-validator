//! Iranian legal entity national ID validation.

use crate::digits::decimal_value;
use crate::normalization::{Format, canonicalize_with, require_length};
use crate::validated::validated_type;
use crate::{ValidationError, ValidationErrorKind as Kind, ValidationPolicy};

validated_type!(
    /// An eleven-digit Iranian legal entity national ID with a valid check digit.
    IranLegalEntityId
);

fn normalize(input: &str, policy: ValidationPolicy) -> Result<String, ValidationError> {
    let format = Format::LegalEntityId;
    let output = canonicalize_with(input, format, policy)?;
    check_canonical(&output, format)?;
    Ok(output)
}

pub(crate) fn check_canonical(input: &str, format: Format) -> Result<(), ValidationError> {
    require_length(input, 11, format)?;
    let digits = input.as_bytes();
    if digits.iter().all(|digit| *digit == digits[0]) {
        return Err(ValidationError::new(format, Kind::Placeholder));
    }

    let offset = decimal_value(digits[9]) + 2;
    let weights = [29, 27, 23, 19, 17];
    let sum: u16 = weights
        .into_iter()
        .cycle()
        .zip(&digits[..10])
        .map(|(weight, &digit)| (decimal_value(digit) + offset) * weight)
        .sum();
    let remainder = sum % 11;
    let check = if remainder == 10 { 0 } else { remainder };
    if check != decimal_value(digits[10]) {
        return Err(ValidationError::new(format, Kind::InvalidChecksum));
    }
    Ok(())
}
