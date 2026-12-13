//! Lets users update and delete their account.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::View;

use crate::models::User;

/// The profile information form.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

/// The form that deletes the user's account.
#[laravel::input]
#[validate(authenticated, form = "userDeletion")]
pub struct DeleteUser {
    #[validate(required, current_password)]
    password: Password,
}

/// Displays the user's profile form.
pub async fn edit(Authenticated(user): Authenticated<User>) -> View {
    view("profile.edit", data! { user })
}

/// Updates the user's profile information.
pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    if form.email == user.email {
        update!(user { name: &form.name }).await?;
    } else {
        update!(user {
            name: &form.name,
            email: &form.email,
            email_verified_at: None::<Timestamp>,
        })
        .await?;
    }

    Ok(redirect!(edit).with("status", "profile-updated"))
}

/// Deletes the user's account.
pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Valid(_): Valid<DeleteUser>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;

    user.delete().await?;

    Ok(Redirect::to("/"))
}
