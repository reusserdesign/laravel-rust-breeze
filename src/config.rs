//! Breeze's configuration section.

use laravel::config::Section;

/// Breeze's settings, read from the environment.
///
/// Change them in `src/app.rs` with
/// `config.section_mut::<BreezeConfig>()` inside `with_config`.
#[derive(Debug, Clone, Section)]
pub struct BreezeConfig {
    /// How long a confirmed password stays confirmed, in seconds, before
    /// [`require_password`](crate::require_password) asks for it again. Three hours unless set,
    /// as in Laravel.
    #[env("AUTH_PASSWORD_TIMEOUT", default = 10800)]
    pub password_timeout: u64,

    /// The path of the confirm password page, where
    /// [`require_password`](crate::require_password) sends users.
    #[env("BREEZE_CONFIRM_PASSWORD_PATH", default = "/confirm-password")]
    pub confirm_password_path: String,

    /// The origin of a separate frontend, such as a Next.js application, that authenticates
    /// against the api stack with cookies. The api stack's handlers send users there after they
    /// verify their email or open a password reset link.
    #[env("FRONTEND_URL")]
    pub frontend_url: Option<String>,
}

/// The `FRONTEND_URL` joined with `path`, such as `frontend_url("/dashboard?verified=1")`, or
/// `path` alone when no frontend URL is set.
///
/// # Panics
///
/// Panics outside an application, which has no configuration.
#[must_use]
pub fn frontend_url(path: &str) -> String {
    let base = laravel::config()
        .section::<BreezeConfig>()
        .frontend_url
        .as_deref()
        .unwrap_or_default()
        .trim_end_matches('/')
        .to_owned();

    if path.is_empty() || path.starts_with('/') {
        format!("{base}{path}")
    } else {
        format!("{base}/{path}")
    }
}
