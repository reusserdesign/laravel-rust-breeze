use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_email_can_be_verified(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .json(serde_json::json!({}))
        .await
        .assert_ok()
        .assert_json_path("status", "verification-link-sent");

    let emails = mail.queued::<VerificationEmail>();
    let link = &emails[0].mailable().url;

    app.get(link)
        .acting_as(&user)
        .await
        .assert_redirect_contains("/dashboard?verified=1");

    let user = User::find(user.id).await?.expect("the user exists");
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn the_email_is_not_verified_with_an_invalid_hash(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get(format!("/verify-email/{}/wrong-hash", user.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    let user = User::find(user.id).await?.expect("the user exists");
    assert!(user.email_verified_at.is_none());

    Ok(())
}
