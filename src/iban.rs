//! Iranian IBAN (Sheba) validation.

use crate::digits::decimal_value;
use crate::normalization::{Format, canonicalize_with, require_length};
use crate::registry::bank_for_iban_code;
use crate::validated::validated_type;
use crate::{ValidationError, ValidationErrorKind as Kind, ValidationPolicy};

validated_type!(
    /// An uppercase Iranian IBAN with a valid MOD 97-10 checksum.
    IranIban
);

fn normalize(input: &str, policy: ValidationPolicy) -> Result<String, ValidationError> {
    let format = Format::Iban;
    let output = canonicalize_with(input, format, policy)?;
    require_length(&output, 26, format)?;
    if !output.starts_with("IR") {
        return Err(ValidationError::new(format, Kind::InvalidPrefix));
    }

    let bytes = output.as_bytes();
    let check = decimal_value(bytes[2]) * 10 + decimal_value(bytes[3]);
    // The check-digit range excludes aliases congruent modulo 97.
    if !(2..=98).contains(&check) {
        return Err(ValidationError::new(format, Kind::InvalidChecksum));
    }

    // After rotating the first four characters, IR becomes the digits 1827.
    let remainder = bytes[4..]
        .iter()
        .copied()
        .chain(*b"1827")
        .chain(bytes[2..4].iter().copied())
        .fold(0, |remainder, digit| {
            (remainder * 10 + decimal_value(digit)) % 97
        });
    if remainder != 1 {
        return Err(ValidationError::new(format, Kind::InvalidChecksum));
    }
    policy.check_reference(format, || bank_for_iban_code(&output[4..7]).is_some())?;
    Ok(output)
}
