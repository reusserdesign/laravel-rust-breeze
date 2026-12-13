//! Resets forgotten passwords.

use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

/// The form that requests a password reset link.
#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

/// The email address in a password reset link.
#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

/// The form that sets a new password from a reset link.
#[laravel::input]
#[validate(anyone)]
pub struct NewPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Handles an incoming password reset link request.
pub async fn send_reset_link(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Json<Value>> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Json(json!({
        "status": "If that email has an account, we've sent it a password reset link.",
    })))
}

/// Sends the link in a password reset email on to the frontend's reset page, at
/// `FRONTEND_URL/password-reset/{token}`.
#[laravel::auth::page(reset_password)]
pub async fn show_reset_password(
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> Redirect {
    Redirect::to(laravel_breeze::frontend_url(&format!("/password-reset/{token}"))).with_query([("email", email)])
}

/// Handles an incoming new password request.
pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<NewPassword>,
) -> laravel::Result<Json<Value>> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(Json(json!({ "status": "Your password has been reset." })))
}
