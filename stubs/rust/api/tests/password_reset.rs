use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_reset_password_link_can_be_requested(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .json(serde_json::json!({ "email": user.email }))
        .await
        .assert_ok()
        .assert_json_path(
            "status",
            "If that email has an account, we've sent it a password reset link.",
        );

    assert_eq!(mail.queued::<ResetPasswordEmail>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn the_reset_link_opens_the_frontend(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(format!("/reset-password/some-token?email={}", user.email))
        .await
        .assert_redirect_contains("/password-reset/some-token?email=");

    Ok(())
}

#[laravel::test]
async fn the_password_can_be_reset_with_a_valid_token(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .json(serde_json::json!({ "email": user.email }))
        .await;

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;

    app.post("/reset-password")
        .json(serde_json::json!({
            "token": token,
            "email": user.email,
            "password": "new-password",
            "password_confirmation": "new-password",
        }))
        .await
        .assert_ok()
        .assert_json_path("status", "Your password has been reset.");

    Ok(())
}
