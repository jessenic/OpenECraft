use super::*;
use axum::body::Body;
use axum::http::{header, StatusCode};
use axum::routing::get;
use tower::ServiceExt;

#[test]
fn base_paths_are_normalized_and_checked() {
    assert_eq!(parse(""), Ok(None));
    assert_eq!(parse(" / "), Ok(None));
    assert_eq!(parse("/parts"), Ok(Some("/parts".into())));
    assert_eq!(parse("/oec/parts/"), Ok(Some("/oec/parts".into())));
    for wrong in ["parts", "/a//b", "/../x", "/a b", "/a?b", "/a#b", "/ä"] {
        assert!(parse(wrong).is_err(), "{wrong}");
    }
}

async fn get_path(app: &Router, uri: &str) -> (StatusCode, String) {
    let response = app.clone().oneshot(Request::get(uri).body(Body::empty()).unwrap()).await.unwrap();
    let status = response.status();
    if let Some(location) = response.headers().get(header::LOCATION) {
        return (status, location.to_str().unwrap().to_string());
    }
    let body = axum::body::to_bytes(response.into_body(), 1 << 16).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

fn app(base: Option<&str>) -> Router {
    let router = Router::new()
        .route("/", get(|| async { "page" }))
        .route("/api/v1/info", get(|uri: Uri| async move { format!("info {}", uri.query().unwrap_or("")) }))
        .fallback(|| async { (StatusCode::NOT_FOUND, "none") });
    under(base, router)
}

#[tokio::test]
async fn a_server_answers_under_its_base_path_and_at_the_root() {
    let app = app(Some("/parts"));
    assert_eq!(get_path(&app, "/parts/").await, (StatusCode::OK, "page".into()));
    assert_eq!(get_path(&app, "/parts/api/v1/info?a=1").await, (StatusCode::OK, "info a=1".into()));
    assert_eq!(get_path(&app, "/").await, (StatusCode::OK, "page".into()));
    assert_eq!(get_path(&app, "/api/v1/info").await, (StatusCode::OK, "info ".into()));
    // The page needs the slash for its relative links.
    assert_eq!(get_path(&app, "/parts").await, (StatusCode::PERMANENT_REDIRECT, "/parts/".into()));
    assert_eq!(get_path(&app, "/parts?lang=de").await, (StatusCode::PERMANENT_REDIRECT, "/parts/?lang=de".into()));
    // Only whole segments are the prefix.
    assert_eq!(get_path(&app, "/partsx/api/v1/info").await, (StatusCode::NOT_FOUND, "none".into()));
}

#[tokio::test]
async fn without_a_base_path_the_router_is_unchanged() {
    let app = app(None);
    assert_eq!(get_path(&app, "/api/v1/info").await, (StatusCode::OK, "info ".into()));
    assert_eq!(get_path(&app, "/parts/").await, (StatusCode::NOT_FOUND, "none".into()));
}
