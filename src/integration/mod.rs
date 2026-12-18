//! Native Laravel Rust rules and an optional localization provider.
//!
//! The rules apply to string fields and preserve the submitted field text.
//! Use a core type to obtain canonical text after request validation.
//! The provider installs both the locale and [`crate::ValidationPolicy`]
//! configuration sections and registers the offline lookup services.

mod config;
mod provider;
mod validation;

pub use crate::registry::{BankRegistry, OperatorRegistry};
pub use config::IranValidatorConfig;
pub use provider::IranValidatorServiceProvider;
pub use validation::{
    IranCardNumberRule, IranEconomicCodeRule, IranIbanRule, IranLandlineRule,
    IranLegalEntityIdRule, IranMobileRule, IranNationalIdRule, IranPassportNumberRule,
    IranPostalCodeRule,
};
