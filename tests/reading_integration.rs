mod common;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use common::{body_json, call, login_as_admin, test_app};
use tower::ServiceExt;

#[tokio::test]
async fn only_the_configured_readers_summary_is_available() {
    const KEY: &str = "integration-test-key-for-reading-only";
    const PATH: &str = "/api/integrations/reading?today=2026-11-08";
    std::env::set_var("READCRAB_STATS_TOKEN", KEY);
    std::env::set_var("READCRAB_STATS_USER", "admin");
    let (app, _dirs) = test_app().await;
    let cookie = login_as_admin(&app).await;
    let (status, _) = call(&app, "GET", PATH, &cookie, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = call(
        &app,
        "PUT",
        "/api/goal",
        &cookie,
        Some(r#"{"year":2026,"target":42}"#),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let get = |path: &str, key: &str| {
        app.clone().oneshot(
            Request::builder()
                .uri(path)
                .header("authorization", format!("Bearer {key}"))
                .body(Body::empty())
                .unwrap(),
        )
    };
    assert_eq!(
        get(PATH, "wrong").await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        get("/api/me", KEY).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    let stats = body_json(get(PATH, KEY).await.unwrap()).await;
    assert_eq!(stats["goal"]["target"], 42);
    assert_eq!(stats["daily"][29]["date"], "2026-11-08");
    assert!(stats.get("username").is_none());
}
