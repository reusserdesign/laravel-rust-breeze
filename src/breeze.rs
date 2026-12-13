//! Breeze's service provider.

use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;

/// The Breeze package. Register it in `src/app.rs`:
///
/// ```ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(laravel_breeze::Breeze);
///     })
/// ```
///
/// It reads [`BreezeConfig`](crate::BreezeConfig) from the environment.
#[derive(Debug, Clone, Copy, Default)]
pub struct Breeze;

impl ServiceProvider for Breeze {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}
