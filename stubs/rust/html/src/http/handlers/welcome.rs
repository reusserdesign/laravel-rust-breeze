//! The welcome page.

use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;

/// Displays the welcome page.
pub async fn show(auth: Auth<User>) -> laravel::Result<View> {
    let user = auth.user().await?;

    Ok(view(
        "welcome",
        data! {
            user,
            can_login => true,
            can_register => true,
            laravel_version => laravel::VERSION,
        },
    ))
}
