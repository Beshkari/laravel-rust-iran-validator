//! Structured errors that contain no submitted values.

use crate::Locale;
use std::{error::Error, fmt};

/// The kind of identifier being validated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Identifier {
    /// Iranian personal national ID.
    NationalId,
    /// Iranian mobile number.
    Mobile,
    /// Iranian bank card number.
    CardNumber,
    /// Iranian IBAN (Sheba).
    Iban,
    /// Iranian postal code.
    PostalCode,
    /// Iranian legal entity national ID.
    LegalEntityId,
    /// Iranian economic identification code.
    EconomicCode,
    /// Iranian landline number.
    Landline,
    /// Iranian passport number.
    PassportNumber,
}

/// The reason structural validation failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ValidationErrorKind {
    /// No identifier was supplied.
    Empty,
    /// A character is outside the format's accepted alphabet.
    InvalidCharacter,
    /// A separator appeared in an unsupported position or combination.
    InvalidSeparator,
    /// The normalized input has an unsupported length.
    InvalidLength,
    /// The country code, numbering range, or identifier prefix is unsupported.
    InvalidPrefix,
    /// The identifier fails its check-digit algorithm.
    InvalidChecksum,
    /// The identifier matches a rejected placeholder pattern.
    Placeholder,
    /// The input uses a digit script disabled by the validation policy.
    UnsupportedNumeralSystem,
    /// Strict validation requires the identifier's canonical input layout.
    NonCanonicalFormat,
    /// The policy requires a bank or operator assignment absent from the bundled data.
    UnknownReference,
}

/// A structural validation failure with the identifier kind and reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ValidationError {
    identifier: Identifier,
    kind: ValidationErrorKind,
}

impl ValidationError {
    pub(crate) const fn new(identifier: Identifier, kind: ValidationErrorKind) -> Self {
        Self { identifier, kind }
    }

    /// Returns the identifier being validated.
    pub const fn identifier(self) -> Identifier {
        self.identifier
    }

    /// Returns the reason validation failed.
    pub const fn kind(self) -> ValidationErrorKind {
        self.kind
    }

    /// Returns a localized explanation of the failure.
    pub const fn message(self, locale: Locale) -> &'static str {
        self.kind.message(locale)
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} ({})",
            self.message(Locale::English),
            self.identifier.label(Locale::English)
        )
    }
}

impl Error for ValidationError {}
