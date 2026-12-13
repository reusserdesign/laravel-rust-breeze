//! The logged-in user's home page.

use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;

/// Displays the dashboard.
#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> View {
    view("dashboard", data! { user })
}
