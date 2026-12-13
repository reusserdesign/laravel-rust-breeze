use laravel::testing::prelude::*;

#[laravel::test]
async fn new_users_can_register(app: Application) {
    app.post("/register")
        .json(serde_json::json!({
            "name": "Test User",
            "email": "test@example.com",
            "password": "password",
            "password_confirmation": "password",
        }))
        .await
        .assert_no_content()
        .assert_authenticated();
}
