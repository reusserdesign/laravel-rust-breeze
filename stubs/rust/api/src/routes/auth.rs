//! The routes that log users in, sign them up, reset their passwords, and verify their email
//! addresses, for a separate frontend.

use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{passwords, registrations, sessions, verification};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.post("/register", registrations::store);
        route.post("/login", sessions::store);
        route.post("/forgot-password", passwords::send_reset_link);
        route.get("/reset-password/{token}", passwords::show_reset_password);
        route.post("/reset-password", passwords::reset_password);
    });

    route.middleware(Authenticate).group(|route| {
        route
            .get("/verify-email/{id}/{hash}", verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
        route
            .post("/email/verification-notification", verification::resend)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));

        route.post("/logout", sessions::destroy);
    });
}
