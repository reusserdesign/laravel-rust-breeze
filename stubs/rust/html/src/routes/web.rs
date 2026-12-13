use laravel::auth::{Authenticate, RequireVerifiedEmail};
use laravel::prelude::*;

use crate::http::handlers::{dashboard, profile, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);
        });

    route.middleware(Authenticate).group(|route| {
        route.get("/profile", profile::edit);
        route.patch("/profile", profile::update);
        route.delete("/profile", profile::destroy);
    });

    crate::routes::auth::routes(route);

    route.fallback(async || laravel::abort(404));
}
