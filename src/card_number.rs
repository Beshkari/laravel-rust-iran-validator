//! Iranian-format bank card number validation.

use crate::digits::decimal_value;
use crate::normalization::{Format, canonicalize_with, require_length};
use crate::registry::bank_for_card_prefix;
use crate::validated::validated_type;
use crate::{ValidationError, ValidationErrorKind as Kind, ValidationPolicy};

validated_type!(
    /// A sixteen-digit bank card number with a valid Luhn check digit.
    ///
    /// This check does not establish the issuer's country or assignment.
    IranCardNumber
);

fn normalize(input: &str, policy: ValidationPolicy) -> Result<String, ValidationError> {
    let format = Format::CardNumber;
    let output = canonicalize_with(input, format, policy)?;
    require_length(&output, 16, format)?;
    if output.bytes().all(|digit| digit == b'0') {
        return Err(ValidationError::new(format, Kind::Placeholder));
    }

    let sum: u16 = output
        .bytes()
        .rev()
        .enumerate()
        .map(|(index, digit)| {
            let digit = decimal_value(digit);
            if index % 2 == 0 {
                digit
            } else {
                let doubled = digit * 2;
                if doubled > 9 { doubled - 9 } else { doubled }
            }
        })
        .sum();
    if !sum.is_multiple_of(10) {
        return Err(ValidationError::new(format, Kind::InvalidChecksum));
    }
    policy.check_reference(format, || bank_for_card_prefix(&output).is_some())?;
    Ok(output)
}
