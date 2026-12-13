use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_returns_the_laravel_version(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_json_path("Laravel", laravel::VERSION);
}
