//! Iranian fixed-line numbering plan validation and E.164 normalization.

use crate::normalization::{
    Format, canonicalize_with, into_e164, iranian_phone_nsn, require_canonical_phone,
};
use crate::validated::validated_type;
use crate::{ValidationError, ValidationErrorKind as Kind, ValidationPolicy};

// Iran CRA, published by the ITU on 1 October 2026.
// https://www.itu.int/dms_pub/itu-t/oth/02/02/T02020000660035PDFE.pdf
const FIXED_PREFIXES: &[&str] = &[
    "11", "13", "17", "21", "23", "24", "25", "26", "28", "31", "34", "35", "38", "41", "44", "45",
    "51", "54", "56", "58", "61", "66", "71", "74", "76", "77", "81", "83", "84", "86", "87",
    "940000", "940009", "9412", "94200", "942121", "94220", "94221", "94260", "942800", "942801",
    "942802", "942900", "942901", "942902", "942903", "942904", "9430130", "94440",
];

validated_type!(
    /// An Iranian landline in canonical E.164 form (`+98…`).
    ///
    /// Includes full fixed numbers in the CRA plan and the documented 2005
    /// expansion of seven-digit Tehran subscriber numbers.
    IranLandline
);

fn normalize(input: &str, policy: ValidationPolicy) -> Result<String, ValidationError> {
    let format = Format::Landline;
    let output = canonicalize_with(input, format, policy)?;
    let national = iranian_phone_nsn(&output, format, 9..=10)?;
    if national.len() == 9 {
        // ITU Operational Bulletin 841: repeat the first digit after area 21.
        if let Some(subscriber) = national.strip_prefix("21")
            && matches!(subscriber.as_bytes()[0], b'2'..=b'8')
        {
            require_canonical_phone(false, format, policy)?;
            return Ok(format!("+9821{}{subscriber}", &subscriber[..1]));
        }
        return Err(ValidationError::new(format, Kind::InvalidLength));
    }
    if !FIXED_PREFIXES
        .iter()
        .any(|prefix| national.starts_with(prefix))
    {
        return Err(ValidationError::new(format, Kind::InvalidPrefix));
    }
    require_canonical_phone(output.starts_with("+98"), format, policy)?;
    Ok(into_e164(output, 10))
}
