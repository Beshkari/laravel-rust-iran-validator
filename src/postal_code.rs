//! Iranian postal code format validation.

use crate::normalization::{Format, canonicalize_with, require_length};
use crate::validated::validated_type;
use crate::{ValidationError, ValidationPolicy};

validated_type!(
    /// A ten-digit Iranian postal code in compact form.
    IranPostalCode
);

fn normalize(input: &str, policy: ValidationPolicy) -> Result<String, ValidationError> {
    let format = Format::PostalCode;
    let output = canonicalize_with(input, format, policy)?;
    require_length(&output, 10, format)?;
    Ok(output)
}
