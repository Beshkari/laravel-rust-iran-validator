use super::config::current_settings;
use crate::{
    EconomicCodeKind, Identifier, IranCardNumber, IranEconomicCode, IranIban, IranLandline,
    IranLegalEntityId, IranMobile, IranNationalId, IranPassportNumber, IranPostalCode, Locale,
    ValidationError, ValidationErrorKind, ValidationPolicy,
};
use laravel::validation::{Field, RuleError, ValidationRule};

macro_rules! iran_rule {
    ($(#[$meta:meta])* $name:ident, $validated:ty, $identifier:ident) => {
        $(#[$meta])*
        #[derive(Debug, Default, Clone, Copy)]
        pub struct $name;

        impl $name {
            /// Creates a rule with a field policy in place of the application's policy.
            pub fn with_policy(policy: ValidationPolicy) -> impl ValidationRule {
                ConfiguredRule {
                    identifier: Identifier::$identifier,
                    policy: Some(policy),
                    validate: |input: &str, policy| {
                        <$validated>::validate_with(input, policy).map(drop)
                    },
                }
            }
        }

        impl ValidationRule for $name {
            async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
                check_field(field, Identifier::$identifier, None, |input, policy| {
                    <$validated>::validate_with(input, policy).map(drop)
                })
            }
        }
    };
}

iran_rule!(
    /// Checks a string for a structurally valid personal national ID.
    IranNationalIdRule,
    IranNationalId,
    NationalId
);
iran_rule!(
    /// Checks a string for an Iranian mobile number.
    IranMobileRule,
    IranMobile,
    Mobile
);
iran_rule!(
    /// Checks a string for a structurally valid Iranian-format bank card number.
    IranCardNumberRule,
    IranCardNumber,
    CardNumber
);
iran_rule!(
    /// Checks a string for a structurally valid Iranian IBAN (Sheba).
    IranIbanRule,
    IranIban,
    Iban
);
iran_rule!(
    /// Checks a string for the Iranian postal code format.
    IranPostalCodeRule,
    IranPostalCode,
    PostalCode
);
iran_rule!(
    /// Checks a string for a structurally valid Iranian legal entity national ID.
    IranLegalEntityIdRule,
    IranLegalEntityId,
    LegalEntityId
);
iran_rule!(
    /// Checks a string for a legal entity, Iranian individual, or legacy economic code.
    ///
    /// Use [`Self::for_kind`] to require a specific category.
    IranEconomicCodeRule,
    IranEconomicCode,
    EconomicCode
);
iran_rule!(
    /// Checks a string for an Iranian landline number.
    IranLandlineRule,
    IranLandline,
    Landline
);
iran_rule!(
    /// Checks a string for the Iranian passport number format.
    IranPassportNumberRule,
    IranPassportNumber,
    PassportNumber
);

impl IranEconomicCodeRule {
    /// Creates a rule that requires the specified taxpayer category or legacy format.
    pub fn for_kind(kind: EconomicCodeKind) -> impl ValidationRule {
        economic_rule(kind, None)
    }

    /// Creates a category-specific rule with a field policy.
    pub fn for_kind_with_policy(
        kind: EconomicCodeKind,
        policy: ValidationPolicy,
    ) -> impl ValidationRule {
        economic_rule(kind, Some(policy))
    }
}

fn economic_rule(kind: EconomicCodeKind, policy: Option<ValidationPolicy>) -> impl ValidationRule {
    ConfiguredRule {
        identifier: Identifier::EconomicCode,
        policy,
        validate: move |input: &str, policy| {
            IranEconomicCode::validate_as_with(input, kind, policy).map(drop)
        },
    }
}

struct ConfiguredRule<F> {
    identifier: Identifier,
    policy: Option<ValidationPolicy>,
    validate: F,
}

impl<F> ValidationRule for ConfiguredRule<F>
where
    F: Fn(&str, ValidationPolicy) -> Result<(), ValidationError> + Send + Sync,
{
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        check_field(field, self.identifier, self.policy, &self.validate)
    }
}

fn check_field(
    field: &Field<'_>,
    identifier: Identifier,
    override_policy: Option<ValidationPolicy>,
    validate: impl FnOnce(&str, ValidationPolicy) -> Result<(), ValidationError>,
) -> Result<(), RuleError> {
    let (locale, policy) = current_settings();
    let result = field
        .value
        .and_then(|value| value.as_str())
        .map(|input| validate(input, override_policy.unwrap_or(policy)));
    match result {
        Some(Ok(())) => Ok(()),
        Some(Err(error))
            if matches!(
                error.kind(),
                ValidationErrorKind::NonCanonicalFormat
                    | ValidationErrorKind::UnsupportedNumeralSystem
                    | ValidationErrorKind::UnknownReference
            ) =>
        {
            Err(field.reject(error.message(locale)))
        }
        _ => Err(reject(field, identifier, locale)),
    }
}

fn reject(field: &Field<'_>, identifier: Identifier, locale: Locale) -> RuleError {
    let label = identifier.label(locale);
    field.reject(match locale {
        Locale::English => format!("Enter a valid {label}."),
        Locale::Persian => format!("{label} معتبر وارد کنید."),
    })
}
