//! Breeze's service provider.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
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
/// It reads [`BreezeConfig`](crate::BreezeConfig) from the environment and, with the `minijinja`
/// feature, registers the `route_is` template function.
#[derive(Debug, Clone, Copy, Default)]
pub struct Breeze;

impl ServiceProvider for Breeze {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    #[cfg_attr(not(feature = "minijinja"), allow(unused_variables))]
    fn register(&self, app: &mut Registrar) {
        #[cfg(feature = "minijinja")]
        {
            app.middleware().web(|web| {
                web.append(crate::route_is::share_route);
            });
            app.views().minijinja(crate::route_is::register);
        }
    }
}
