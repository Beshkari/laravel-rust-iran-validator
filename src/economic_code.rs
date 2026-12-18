//! Iranian economic identification codes for current and historical records.

use crate::normalization::{Format, canonicalize_with, require_length};
use crate::validated::validated_type;
use crate::{
    ValidationError, ValidationErrorKind as Kind, ValidationPolicy, legal_entity_id, national_id,
};

/// Taxpayer category or historical format to use when checking a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EconomicCodeKind {
    /// The eleven-digit legal entity national ID.
    LegalEntity,
    /// A ten-digit personal national ID followed by a four-digit case serial.
    Individual,
    /// The eleven-digit civil partnership identifier.
    CivilPartnership,
    /// A twelve-digit foreign national identifier followed by a two-digit case serial.
    ForeignNational,
    /// The obsolete twelve-digit economic number for historical records.
    Legacy,
}

validated_type!(
    /// A compact Iranian economic identification code.
    ///
    /// The default checks interpret eleven digits as a legal entity ID, twelve
    /// as a legacy code, and fourteen as an Iranian individual's code. Use
    /// [`Self::validate_as`] when the taxpayer category is known.
    IranEconomicCode
);

impl IranEconomicCode {
    /// Validates and canonicalizes a code for the specified category.
    ///
    /// # Errors
    ///
    /// Returns a structured error if the input fails the selected category's
    /// format or supported checksum.
    pub fn validate_as(input: &str, kind: EconomicCodeKind) -> Result<Self, ValidationError> {
        Self::validate_as_with(input, kind, ValidationPolicy::default())
    }

    /// Validates a specified taxpayer category under the selected input policy.
    ///
    /// # Errors
    ///
    /// Returns a structured error if the input fails the policy or the selected
    /// category's format or supported checksum.
    pub fn validate_as_with(
        input: &str,
        kind: EconomicCodeKind,
        policy: ValidationPolicy,
    ) -> Result<Self, ValidationError> {
        let output = canonicalize_with(input, Format::EconomicCode, policy)?;
        check_canonical(&output, kind)?;
        Ok(Self(output))
    }
}

fn normalize(input: &str, policy: ValidationPolicy) -> Result<String, ValidationError> {
    let output = canonicalize_with(input, Format::EconomicCode, policy)?;
    let kind = match output.len() {
        11 => EconomicCodeKind::LegalEntity,
        12 => EconomicCodeKind::Legacy,
        14 => EconomicCodeKind::Individual,
        _ => {
            return Err(ValidationError::new(
                Format::EconomicCode,
                Kind::InvalidLength,
            ));
        }
    };
    check_canonical(&output, kind)?;
    Ok(output)
}

fn check_canonical(input: &str, kind: EconomicCodeKind) -> Result<(), ValidationError> {
    let format = Format::EconomicCode;
    match kind {
        EconomicCodeKind::LegalEntity => legal_entity_id::check_canonical(input, format),
        EconomicCodeKind::Individual => {
            require_length(input, 14, format)?;
            let (id, serial) = input.split_at(10);
            national_id::check_canonical(id, format)?;
            reject_zero(serial)
        }
        EconomicCodeKind::CivilPartnership => {
            require_length(input, 11, format)?;
            reject_zero(input)
        }
        EconomicCodeKind::ForeignNational => {
            require_length(input, 14, format)?;
            let (id, serial) = input.split_at(12);
            reject_zero(id)?;
            reject_zero(serial)
        }
        EconomicCodeKind::Legacy => {
            require_length(input, 12, format)?;
            reject_zero(input)
        }
    }
}

fn reject_zero(input: &str) -> Result<(), ValidationError> {
    if input.bytes().all(|digit| digit == b'0') {
        return Err(ValidationError::new(
            Format::EconomicCode,
            Kind::Placeholder,
        ));
    }
    Ok(())
}
