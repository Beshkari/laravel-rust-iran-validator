//! Per-call input and reference-data policies for the standalone validators.

use crate::{Identifier, ValidationError, ValidationErrorKind};
use std::{error::Error, fmt, str::FromStr};

/// Controls the accepted layout of a submitted identifier.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputFormat {
    /// Accepts the documented grouping, casing, and dialing forms.
    #[default]
    Flexible,
    /// Requires compact text, uppercase letters, and E.164 telephone input.
    ///
    /// Digits may still use any script enabled by the numeral policy.
    Strict,
}

/// The supported digit scripts for an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NumeralSystems(u8);

impl NumeralSystems {
    /// ASCII digits (0–9).
    pub const ASCII: Self = Self(1);
    /// Persian digits (۰–۹).
    pub const PERSIAN: Self = Self(2);
    /// Arabic-Indic digits (٠–٩).
    pub const ARABIC_INDIC: Self = Self(4);
    /// All supported scripts, including mixed-script input.
    pub const ALL: Self = Self(7);

    /// Allows digits from either set.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub(crate) const fn contains(self, script: Self) -> bool {
        self.0 & script.0 == script.0
    }
}

impl Default for NumeralSystems {
    fn default() -> Self {
        Self::ALL
    }
}

/// Adds a reference check after structural validation.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferencePolicy {
    /// Uses the existing structural checks, including the mobile numbering plan.
    #[default]
    Structural,
    /// Requires a bundled bank or an original operator assignment.
    ///
    /// Applies to cards, IBANs, and mobile numbers. Documented historical
    /// entries count as known.
    RequireKnown,
}

/// Input layout, digit scripts, and reference checks for a validation call.
///
/// The default allows flexible input, all supported digit scripts, and
/// structural validation. Every policy retains the canonical output format.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ValidationPolicy {
    /// Accepted grouping, casing, and dialing layout.
    pub input_format: InputFormat,
    /// Allowed digit scripts.
    pub numerals: NumeralSystems,
    /// Whether to require documented bank and operator assignments.
    pub reference_data: ReferencePolicy,
}

impl ValidationPolicy {
    pub(crate) fn check_reference(
        self,
        identifier: Identifier,
        is_known: impl FnOnce() -> bool,
    ) -> Result<(), ValidationError> {
        if self.reference_data == ReferencePolicy::RequireKnown && !is_known() {
            return Err(ValidationError::new(
                identifier,
                ValidationErrorKind::UnknownReference,
            ));
        }
        Ok(())
    }
}

/// An unsupported policy setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidPolicySetting;

impl fmt::Display for InvalidPolicySetting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("The input format, numeral script, or reference policy is unsupported.")
    }
}

impl Error for InvalidPolicySetting {}

impl FromStr for InputFormat {
    type Err = InvalidPolicySetting;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input.trim().to_ascii_lowercase().as_str() {
            "flexible" => Ok(Self::Flexible),
            "strict" => Ok(Self::Strict),
            _ => Err(InvalidPolicySetting),
        }
    }
}

impl FromStr for NumeralSystems {
    type Err = InvalidPolicySetting;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        input.split(',').try_fold(Self(0), |scripts, entry| {
            let script = match entry.trim().to_ascii_lowercase().as_str() {
                "all" => Self::ALL,
                "ascii" => Self::ASCII,
                "persian" => Self::PERSIAN,
                "arabic-indic" => Self::ARABIC_INDIC,
                _ => return Err(InvalidPolicySetting),
            };
            Ok(scripts.union(script))
        })
    }
}

impl FromStr for ReferencePolicy {
    type Err = InvalidPolicySetting;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input.trim().to_ascii_lowercase().as_str() {
            "structural" => Ok(Self::Structural),
            "require-known" => Ok(Self::RequireKnown),
            _ => Err(InvalidPolicySetting),
        }
    }
}
