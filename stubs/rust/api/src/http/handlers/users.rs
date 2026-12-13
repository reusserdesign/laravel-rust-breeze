//! The logged-in user, for the frontend.

use laravel::prelude::*;

use crate::models::User;

/// Returns the logged-in user.
pub async fn me(Authenticated(user): Authenticated<User>) -> Json<User> {
    Json(user)
}
