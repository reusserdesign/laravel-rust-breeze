use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_view_is("welcome")
        .assert_see("Log in");
}

#[laravel::test]
async fn the_welcome_page_links_logged_in_users_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/").acting_as(&user).await.assert_ok().assert_see("Dashboard");

    Ok(())
}

#[laravel::test]
async fn the_dashboard_highlights_its_navigation_link(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_view_is("dashboard")
        .assert_see("border-indigo-400");

    Ok(())
}
