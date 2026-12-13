//! A port of [Laravel Breeze](https://github.com/laravel/breeze) to Laravel for Rust.
//!
//! Breeze is a minimal, simple implementation of Laravel's authentication features: login,
//! registration, password reset, email verification, password confirmation, and a profile page
//! where users update their name, email address, and password, or delete their account. Like the
//! PHP original, it publishes the handlers, routes, pages, and tests into your application, so you
//! own and can customize all of that code.
//!
//! It provides what Laravel for Rust doesn't:
//!
//! - [`require_password`], Laravel's `password.confirm` middleware, and [`confirm_password`],
//!   which the confirm password page calls.
//! - [`frontend_url`], which the api stack's handlers use to send users to a separate frontend.

mod breeze;
mod config;
mod confirm;

pub use breeze::Breeze;
pub use config::{BreezeConfig, frontend_url};
pub use confirm::{
    CONFIRMED_AT, confirm_password, password_confirmed_within, require_password, require_password_within,
};
