//! Password confirmation: Laravel's `password.confirm` middleware.

use std::time::Duration;

use laravel::http::{Method, Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::BreezeConfig;

/// The session key that holds the Unix time when the user last confirmed their password, the
/// key Laravel uses.
pub const CONFIRMED_AT: &str = "auth.password_confirmed_at";

/// The session key that `Redirect::intended` reads.
const INTENDED: &str = "url.intended";

/// Asks the logged-in user to confirm their password before they reach a sensitive page, such as
/// one that changes billing details. It is Laravel's `password.confirm` middleware:
///
/// ```ignore
/// route.middleware(Authenticate).middleware(laravel_breeze::require_password).group(|route| {
///     route.get("/settings/billing", billing::show);
/// });
/// ```
///
/// A user who confirmed their password within `AUTH_PASSWORD_TIMEOUT` passes through. Others are
/// sent to the confirm password page, and a `GET` request's URL is saved so that
/// `Redirect::intended` returns them to it. A request that expects JSON receives `423 Locked`
/// instead.
#[middleware]
pub async fn require_password(request: Request, next: Next) -> laravel::Result<Response> {
    let timeout = Duration::from_secs(laravel::config().section::<BreezeConfig>().password_timeout);

    check(request, next, timeout).await
}

/// [`require_password`] with a timeout of its own, for routes that need a fresher confirmation:
///
/// ```ignore
/// route
///     .delete("/account", account::destroy)
///     .middleware(laravel_breeze::require_password_within(Duration::from_secs(300)));
/// ```
#[middleware]
pub async fn require_password_within(request: Request, next: Next, timeout: Duration) -> laravel::Result<Response> {
    check(request, next, timeout).await
}

async fn check(request: Request, next: Next, timeout: Duration) -> laravel::Result<Response> {
    if password_confirmed_within(&request, timeout) {
        return Ok(next.run(request).await);
    }

    if request.wants_json() {
        return Err(laravel::abort_with(423, "Password confirmation required."));
    }

    let session = request.session()?;
    if request.method() == Method::GET {
        session.put(INTENDED, request.full_url());
    }

    let path = laravel::config()
        .section::<BreezeConfig>()
        .confirm_password_path
        .clone();

    Ok(Redirect::to(laravel::url::to(&path)).into_response())
}

/// Records that the logged-in user just confirmed their password, so [`require_password`] lets
/// them through until the timeout passes. Check the password first:
///
/// ```ignore
/// if !auth.check_password(&form.password).await? {
///     invalid!(password => "The provided password is incorrect.");
/// }
/// laravel_breeze::confirm_password(&session);
/// ```
pub fn confirm_password(session: &Session) {
    session.put(CONFIRMED_AT, laravel::now().timestamp().as_second());
}

/// Whether the request's user confirmed their password within `within`.
#[must_use]
pub fn password_confirmed_within(request: &Request, within: Duration) -> bool {
    let Ok(session) = request.session() else {
        return false;
    };
    let Some(confirmed_at) = session.get::<i64>(CONFIRMED_AT) else {
        return false;
    };
    let elapsed = laravel::now().timestamp().as_second() - confirmed_at;

    elapsed >= 0 && u64::try_from(elapsed).is_ok_and(|elapsed| elapsed < within.as_secs())
}
