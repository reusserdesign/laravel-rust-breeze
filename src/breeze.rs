//! Breeze's service provider.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// The Breeze package. Register it in `src/app.rs`, which `breeze:install` does for you:
///
/// ```ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(laravel_breeze::Breeze);
///     })
/// ```
///
/// It reads [`BreezeConfig`](crate::BreezeConfig) from the environment, registers the
/// `breeze:install` command and, with the `minijinja` feature, the `route_is` template function.
#[derive(Debug, Clone, Copy, Default)]
pub struct Breeze;

impl ServiceProvider for Breeze {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.commands().add::<crate::console::Install>();

        #[cfg(feature = "minijinja")]
        {
            app.middleware().web(|web| {
                web.append(crate::route_is::share_route);
            });
            app.views().minijinja(crate::route_is::register);
        }
    }
}
