//! Verifies users' email addresses.

use laravel::auth::{EmailVerification, MustVerifyEmail};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

/// The session key that `Redirect::intended` reads.
const INTENDED: &str = "url.intended";

/// Sends a new email verification link.
pub async fn resend(
    session: Session,
    user: Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Response> {
    if user.has_verified_email() {
        return Ok(redirect_intended(&session, "/dashboard").into_response());
    }

    verification.send_link(&user).await?;

    Ok(Json(json!({ "status": "verification-link-sent" })).into_response())
}

/// Marks the logged-in user's email address as verified, then sends them to the frontend's
/// dashboard.
#[laravel::auth::page(verify_email)]
pub async fn verify(session: Session, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(redirect_intended(&session, "/dashboard?verified=1"))
}

/// Sends the user to the page they were on their way to, or else to `path` on the frontend.
fn redirect_intended(session: &Session, path: &str) -> Redirect {
    let intended = session.pull::<String>(INTENDED);

    Redirect::to(intended.unwrap_or_else(|| laravel_breeze::frontend_url(path)))
}
