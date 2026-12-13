//! The logged-in user's home page.

use laravel::inertia::{self, Page};

/// Displays the dashboard.
#[laravel::auth::page(home)]
pub async fn show() -> Page {
    inertia::render("Dashboard", ())
}
