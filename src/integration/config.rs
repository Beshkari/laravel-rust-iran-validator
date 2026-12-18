use crate::{Locale, ValidationPolicy};
use laravel::config::Env;
use laravel::context::Context;

/// Application settings for messages produced by the Iranian validation rules.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct IranValidatorConfig {
    /// Language for custom rule messages. Defaults to English.
    pub locale: Locale,
}

impl IranValidatorConfig {
    /// Reads `IRAN_VALIDATOR_LOCALE` from Laravel's typed environment loader.
    #[must_use]
    pub fn from_env(env: &Env) -> Self {
        Self {
            locale: env.get("IRAN_VALIDATOR_LOCALE").unwrap_or_default(),
        }
    }
}

pub(super) fn policy_from_env(env: &Env) -> ValidationPolicy {
    ValidationPolicy {
        input_format: env.get("IRAN_VALIDATOR_INPUT_FORMAT").unwrap_or_default(),
        numerals: env.get("IRAN_VALIDATOR_NUMERALS").unwrap_or_default(),
        reference_data: env.get("IRAN_VALIDATOR_REFERENCE_DATA").unwrap_or_default(),
    }
}

pub(super) fn current_settings() -> (Locale, ValidationPolicy) {
    if Context::current().is_some() {
        let config = laravel::config();
        let locale = config
            .get::<IranValidatorConfig>()
            .copied()
            .unwrap_or_default()
            .locale;
        let policy = config
            .get::<ValidationPolicy>()
            .copied()
            .unwrap_or_default();
        (locale, policy)
    } else {
        (Locale::default(), ValidationPolicy::default())
    }
}
