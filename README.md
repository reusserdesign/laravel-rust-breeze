# Breeze for Laravel for Rust

A port of [Laravel Breeze](https://github.com/laravel/breeze) to [Laravel for Rust](https://github.com/laravel/rust-framework): a minimal, simple implementation of authentication with login, registration, password reset, email verification, password confirmation, and a profile page where users update their name, email address, and password, or delete their account.

Like the PHP original, Breeze publishes the handlers, routes, pages, and tests into your application, so you own and can customize all of that code. It builds on the framework's own authentication: the session guard logs users in, `Passwords` sends reset links, and `EmailVerification` verifies email addresses.

## Install

In a new Laravel for Rust application, install the command line tool and scaffold a stack from the application's root directory:

```shell
cargo install laravel-rust-breeze
breeze install react
```

The installer adds `laravel-rust-breeze` to `Cargo.toml` and registers the `laravel_breeze::Breeze` provider in `src/app.rs`. Once it is registered, you may also run the installer through your application:

```shell
laravel breeze:install react
```

Then run your migrations and start the development server:

```shell
laravel migrate
npm run dev
```

`breeze install` takes `--dir` to scaffold an application in another directory. The crate imports as `laravel_breeze` and needs `laravel-rust` 0.4 and Rust 1.99.

## Stacks

`breeze:install` takes the stack as its argument, or asks for one:

| Stack | |
| --- | --- |
| `react` | Inertia pages in React and TypeScript, the default of new Laravel for Rust applications. |
| `vue` | Inertia pages in Vue and TypeScript. Replaces the application's React entry point and pages. |
| `html` | Server-rendered MiniJinja views with Alpine.js, the counterpart of Breeze's Blade stack (`blade` is accepted too). It enables the crate's `minijinja` feature. The application's Inertia setup stays in place for its error page. |
| `api` | JSON endpoints for a separate frontend, such as a Next.js or Nuxt application, which authenticates with the session cookie. Set `FRONTEND_URL` to its origin. |

Pass `--dark` to keep Tailwind's `dark:` classes, and `--skip-npm` to skip `npm install` and `npm run build`.

## What gets published

Every stack publishes:

- Handlers in `src/http/handlers/sessions.rs`, `registrations.rs`, `passwords.rs`, and `verification.rs`, declared in `src/http/handlers/mod.rs`.
- The routes in `src/routes/auth.rs`, and a new `src/routes/web.rs`.
- Feature tests in `tests/` that port Breeze's own.

The page stacks also publish `profile.rs`, `dashboard.rs`, and a new `welcome.rs`, and add their pages, components, and layouts. The api stack publishes `users.rs` and a `src/config/cors.rs` that lets `FRONTEND_URL` call every path with credentials.

The installer derives `MustVerifyEmail` on `User` and makes it a mail recipient, which password reset and verification emails need. The Inertia stacks share the logged-in user with every page as `auth.user`.

New users are sent a verification email, and the dashboard requires a verified email address, as in a Laravel application whose `User` implements `MustVerifyEmail`. Remove `RequireVerifiedEmail` from the dashboard route in `src/routes/web.rs` to let unverified users in. Verification and password reset emails are queued, so run a queue worker (`npm run dev` starts one).

Failed logins are limited to five a minute for each account and IP address, counted by the matched user's ID so that differently spelled addresses of one account share a limit.

## Routes

| Route | Handler | |
| --- | --- | --- |
| `GET`, `POST /register` | `registrations::create`, `store` | Guests |
| `GET`, `POST /login` | `sessions::create`, `store` | Guests |
| `GET`, `POST /forgot-password` | `passwords::show_forgot_password`, `send_reset_link` | Guests |
| `GET /reset-password/{token}`, `POST /reset-password` | `passwords::show_reset_password`, `reset_password` | Guests |
| `GET /verify-email` | `verification::notice` | Signed in |
| `GET /verify-email/{id}/{hash}` | `verification::verify` | Signed in, 6 a minute |
| `POST /email/verification-notification` | `verification::resend` | Signed in, 6 a minute |
| `GET`, `POST /confirm-password` | `passwords::show_confirm`, `store_confirm` | Signed in |
| `PUT /password` | `passwords::update` | Signed in |
| `POST /logout` | `sessions::destroy` | Signed in |
| `GET /dashboard` | `dashboard::show` | Signed in and verified |
| `GET`, `PATCH`, `DELETE /profile` | `profile::edit`, `update`, `destroy` | Signed in |

The api stack keeps the `POST` routes, the reset link, and verification, without pages, the dashboard, or the profile, and adds `GET /api/user`.

## What stays in the crate

The crate remains installed after scaffolding, because it provides what Laravel for Rust doesn't:

- `laravel_breeze::require_password`, Laravel's `password.confirm` middleware, and `confirm_password`, which the confirm password page calls. Protect any route with it to make users confirm their password first:

  ```rust
  route
      .middleware(Authenticate)
      .middleware(laravel_breeze::require_password)
      .group(|route| {
          route.get("/settings/billing", billing::show);
      });
  ```

  `require_password_within(duration)` asks again sooner for routes that need it.

- With the `minijinja` feature, the `route_is` template function, which the html stack's navigation uses to highlight the current page, like Blade's `request()->routeIs()`. It matches the trailing segments of the route's handler, as the `route` function takes them: `route_is("profile::*")`.
- For the api stack, `laravel_breeze::frontend_url` to build links to the frontend.

## Configuration

| Variable | Default | |
| --- | --- | --- |
| `AUTH_PASSWORD_TIMEOUT` | `10800` | How long a password confirmation lasts, in seconds |
| `BREEZE_CONFIRM_PASSWORD_PATH` | `/confirm-password` | Where `require_password` sends users |
| `FRONTEND_URL` | none | The api stack's frontend origin |

Change them in code with `config.section_mut::<laravel_breeze::BreezeConfig>()` in `with_config`.

## Testing

The published tests run with the application's own:

```shell
cargo test
```

To test this crate, which compiles each stack's published handlers, routes, and tests against a test application and runs them:

```shell
cargo test --all-features
```

## Differences from Laravel Breeze

- The `html` stack uses MiniJinja templates, with components as macros, in place of Blade.
- No Livewire stacks, Pest, or server-side rendering option. The pages are TypeScript only.
- Routes have no names: links name a route's handler, as in `route("sessions::create")`.
- Password confirmation and `route_is` live in this crate rather than the framework, so it stays installed after scaffolding.
- Handlers are plain async functions grouped in modules, rather than controllers and form requests.
- The installer is a command line tool, `breeze install`, as well as the `breeze:install` command.

## License

MIT. See [LICENSE](LICENSE).
