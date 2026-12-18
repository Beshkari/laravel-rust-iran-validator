use super::IranValidatorConfig;
use super::config::policy_from_env;
use crate::registry::{BankRegistry, OperatorRegistry};
use laravel::{
    config::{Config, Env},
    container::Registrar,
    foundation::ServiceProvider,
};

/// Registers the typed settings and offline lookup services with Laravel.
#[derive(Debug, Default, Clone, Copy)]
pub struct IranValidatorServiceProvider;

impl ServiceProvider for IranValidatorServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(IranValidatorConfig::from_env(env));
        config.set(policy_from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        app.instance(BankRegistry);
        app.instance(OperatorRegistry);
    }
}
