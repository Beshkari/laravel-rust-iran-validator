//! Structural validation of Iranian ordinary passport numbers.

use crate::normalization::{Format, canonicalize_with, require_length};
use crate::validated::validated_type;
use crate::{ValidationError, ValidationErrorKind as Kind, ValidationPolicy};

validated_type!(
    /// A compact passport number with an uppercase ASCII letter and decimal digits.
    ///
    /// Supports the current eight-digit serial and the documented legacy
    /// seven-digit D-series serial. The separate MRZ check digit is outside
    /// this type's input format.
    IranPassportNumber
);

fn normalize(input: &str, policy: ValidationPolicy) -> Result<String, ValidationError> {
    let format = Format::PassportNumber;
    let output = canonicalize_with(input, format, policy)?;
    if !output.as_bytes()[0].is_ascii_uppercase() {
        return Err(ValidationError::new(format, Kind::InvalidPrefix));
    }
    if output.len() != 8 || !output.starts_with('D') {
        require_length(&output, 9, format)?;
    }
    Ok(output)
}
