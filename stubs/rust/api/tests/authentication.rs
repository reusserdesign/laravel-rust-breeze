use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_authenticate(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .json(serde_json::json!({ "email": user.email, "password": "password" }))
        .await
        .assert_no_content()
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_can_not_authenticate_with_an_invalid_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .json(serde_json::json!({ "email": user.email, "password": "wrong-password" }))
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_logout(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .json(serde_json::json!({}))
        .await
        .assert_no_content()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_user_endpoint_returns_the_logged_in_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/user")
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_path("email", user.email.as_str());

    app.get("/api/user")
        .header("accept", "application/json")
        .await
        .assert_status(401);

    Ok(())
}
