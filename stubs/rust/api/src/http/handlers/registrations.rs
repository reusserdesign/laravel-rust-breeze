//! Signs up new users.

use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::User;

/// The registration form.
#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Handles an incoming registration request.
pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Registration>,
) -> laravel::Result<NoContent> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    verification.send_link(&user).await?;

    auth.login(&user).await?;

    Ok(NoContent)
}
