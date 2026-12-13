//! A port of [Laravel Breeze](https://github.com/laravel/breeze) to Laravel for Rust.
//!
//! Breeze is a minimal, simple implementation of Laravel's authentication features: login,
//! registration, password reset, email verification, password confirmation, and a profile page
//! where users update their name, email address, and password, or delete their account. Like the
//! PHP original, it publishes the handlers, routes, pages, and tests into your application, so you
//! own and can customize all of that code.
//!
//! Install the command line tool and scaffold a stack from your application's root directory:
//!
//! ```shell
//! cargo install laravel-rust-breeze
//! breeze install react
//! ```
//!
//! The installer adds the crate to `Cargo.toml` and registers [`Breeze`] in `src/app.rs`. Once
//! it is registered, you may also run the installer through your application with
//! `laravel breeze:install react`.
//!
//! The crate stays installed after scaffolding, because it provides what Laravel for Rust
//! doesn't:
//!
//! - [`require_password`], Laravel's `password.confirm` middleware, and [`confirm_password`],
//!   which the confirm password page calls.
//! - With the `minijinja` feature, the `route_is` template function, which the html stack's
//!   navigation uses to highlight the current page.
//! - [`frontend_url`], which the api stack's handlers use to send users to a separate frontend.

mod breeze;
mod config;
mod confirm;
mod console;
pub mod install;
#[cfg(feature = "minijinja")]
mod route_is;

pub use breeze::Breeze;
pub use config::{BreezeConfig, frontend_url};
pub use confirm::{
    CONFIRMED_AT, confirm_password, password_confirmed_within, require_password, require_password_within,
};
pub use console::Install;
#[cfg(feature = "minijinja")]
pub use route_is::{matches as route_matches, share_route};
