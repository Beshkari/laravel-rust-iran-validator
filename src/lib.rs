#![forbid(unsafe_code)]
//! Offline validation and canonicalization for Iranian identifiers.
//!
//! Each identifier type provides a boolean check, a fallible constructor and
//! canonical text output. The default policy accepts documented grouping and
//! mixed ASCII, Persian and Arabic-Indic digits. Inputs exceeding
//! [`MAX_INPUT_BYTES`] are rejected before normalization.
//!
//! The [`registry`] module looks up documented issuers and original operators.
//! A registry match identifies a documented prefix; validators separately
//! check structure and applicable checksums. Official assignment, ownership
//! and current account status require
//! independent verification. Errors and identifier debug output omit values.
//!
//! Enable the `laravel` Cargo feature for declarative validation rules and the
//! provider that installs policy and localization settings.
//!
//! ```
//! use laravel_rust_iran_validator::{IranMobile, IranNationalId, Locale};
//!
//! let id: IranNationalId = "۰۱۲-۳۴۵۶۷۸-۹".parse()?;
//! assert_eq!(id.as_str(), "0123456789");
//! assert_eq!(IranMobile::normalize("0912 000 1234")?, "+989120001234");
//!
//! let invalid = IranNationalId::validate("0123456788").unwrap_err();
//! assert_eq!(invalid.message(Locale::English), "The check digits do not match.");
//! # Ok::<(), laravel_rust_iran_validator::ValidationError>(())
//! ```
//!
//! Select a policy for inputs that require canonical layout and recognized
//! reference data:
//!
//! ```
//! use laravel_rust_iran_validator::{InputFormat, IranIban, ReferencePolicy, ValidationPolicy};
//! use laravel_rust_iran_validator::registry::BankRegistry;
//!
//! let policy = ValidationPolicy {
//!     input_format: InputFormat::Strict,
//!     reference_data: ReferencePolicy::RequireKnown,
//!     ..ValidationPolicy::default()
//! };
//! let iban = IranIban::validate_with("IR060170000000000000000000", policy)?;
//! assert_eq!(BankRegistry.by_iban(iban.as_str()).map(|bank| bank.id), Some("melli"));
//! # Ok::<(), laravel_rust_iran_validator::ValidationError>(())
//! ```

mod digits;
pub mod error;
pub mod localization;
mod normalization;
pub mod policy;
pub mod registry;
mod validated;

#[cfg(test)]
mod tests;

pub mod card_number;
pub mod economic_code;
pub mod iban;
pub mod landline;
pub mod legal_entity_id;
pub mod mobile;
pub mod national_id;
pub mod passport_number;
pub mod postal_code;

#[cfg(feature = "laravel")]
pub mod integration;

pub use card_number::IranCardNumber;
pub use economic_code::{EconomicCodeKind, IranEconomicCode};
pub use error::{Identifier, ValidationError, ValidationErrorKind};
pub use iban::IranIban;
pub use landline::IranLandline;
pub use legal_entity_id::IranLegalEntityId;
pub use localization::{Locale, UnknownLocale};
pub use mobile::IranMobile;
pub use national_id::IranNationalId;
pub use normalization::MAX_INPUT_BYTES;
pub use passport_number::IranPassportNumber;
pub use policy::{
    InputFormat, InvalidPolicySetting, NumeralSystems, ReferencePolicy, ValidationPolicy,
};
pub use postal_code::IranPostalCode;
