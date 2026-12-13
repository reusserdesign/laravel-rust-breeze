//! The `route_is` template function, like Blade's `request()->routeIs()`.

use laravel::http::{Next, Request, Response, middleware};

/// The view data that holds the handler of the request's route.
const ROUTE: &str = "breeze_route";

/// Shares the handler of the matched route with the request's views, for `route_is`. Breeze
/// adds it to the `web` group.
#[middleware]
pub async fn share_route(request: Request, next: Next) -> Response {
    if let Some(route) = request.current_route() {
        laravel::view::share(ROUTE, route.handler());
    }

    next.run(request).await
}

/// Adds `route_is` to the `MiniJinja` environment. It reports whether the handler of the current
/// route ends with any of the patterns, where `*` matches any characters within a segment, like
/// the handler paths that the `route` function takes:
///
/// ```html
/// <a href="/dashboard" class="{{ 'active' if route_is('dashboard::*') }}">Dashboard</a>
/// ```
pub(crate) fn register(environment: &mut laravel::view::minijinja::Environment<'static>) {
    environment.add_function(
        "route_is",
        |state: &laravel::view::minijinja::State, patterns: laravel::view::minijinja::value::Rest<String>| {
            let handler = state.lookup(ROUTE).and_then(|value| value.as_str().map(str::to_owned));

            handler.is_some_and(|handler| patterns.iter().any(|pattern| matches(&handler, pattern)))
        },
    );
}

/// Whether `handler`, such as `app::http::handlers::profile::edit`, ends with the segments of
/// `pattern`, such as `profile::*`.
pub fn matches(handler: &str, pattern: &str) -> bool {
    let handler: Vec<&str> = handler.split("::").collect();
    let pattern: Vec<&str> = pattern.split("::").collect();
    if pattern.len() > handler.len() {
        return false;
    }

    handler[handler.len() - pattern.len()..]
        .iter()
        .zip(&pattern)
        .all(|(segment, pattern)| glob(segment, pattern))
}

fn glob(text: &str, pattern: &str) -> bool {
    match pattern.split_once('*') {
        None => text == pattern,
        Some((prefix, rest)) => {
            let Some(text) = text.strip_prefix(prefix) else {
                return false;
            };

            (0..=text.len()).any(|at| text.is_char_boundary(at) && glob(&text[at..], rest))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn patterns_match_the_trailing_segments_of_the_handler() {
        let handler = "app::http::handlers::profile::edit";

        assert!(matches(handler, "profile::edit"));
        assert!(matches(handler, "profile::*"));
        assert!(matches(handler, "*::edit"));
        assert!(matches(handler, "handlers::profile::e*"));
        assert!(!matches(handler, "dashboard::*"));
        assert!(!matches(handler, "profile"));
        assert!(!matches("edit", "profile::edit"));
    }
}
