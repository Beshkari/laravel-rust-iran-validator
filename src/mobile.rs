//! Iranian mobile numbering plan validation and E.164 normalization.

use crate::normalization::{
    Format, canonicalize_with, into_e164, iranian_phone_nsn, require_canonical_phone,
};
use crate::registry::{mobile_plan_prefix, original_assignment};
use crate::validated::validated_type;
use crate::{ValidationError, ValidationErrorKind as Kind, ValidationPolicy};

validated_type!(
    /// An Iranian mobile number in canonical E.164 form (`+98…`).
    IranMobile
);

fn normalize(input: &str, policy: ValidationPolicy) -> Result<String, ValidationError> {
    let format = Format::Mobile;
    let output = canonicalize_with(input, format, policy)?;
    let national = iranian_phone_nsn(&output, format, 10..=10)?;
    require_canonical_phone(output.starts_with("+98"), format, policy)?;
    if mobile_plan_prefix(national).is_none() {
        return Err(ValidationError::new(format, Kind::InvalidPrefix));
    }
    policy.check_reference(format, || original_assignment(national).is_some())?;
    Ok(into_e164(output, 10))
}
