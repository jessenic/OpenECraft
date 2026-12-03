use super::*;
use crate::routes::{default_access, router};
use crate::storage::Store;
use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::Router;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use http_body_util::BodyExt;
use openecraft_auth::cloudflare::{CloudflareAccess, Fetch, Verifier, ASSERTION_HEADER, IDENTITY_HEADER};
use openecraft_auth::AccessFile;
use openecraft_parts::api::ServerInfo;
use openecraft_parts::default_catalog;
use openecraft_parts::portal::Role;
use ring::rand::SystemRandom;
use ring::signature::{RsaKeyPair, RSA_PKCS1_SHA256};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

const KEY: &[u8] = include_bytes!("../../../crates/openecraft-auth/src/cloudflare/test-key.der");
const AUD: &str = "aud-parts";
const ADMIN_TOKEN: &str = "secret-token";

fn pair() -> RsaKeyPair {
    RsaKeyPair::from_der(KEY).unwrap()
}

fn verifier() -> Verifier {
    let public = ring::rsa::PublicKeyComponents::<Vec<u8>>::from(pair().public());
    let certs = json!({ "keys": [{ "kid": "k1", "kty": "RSA", "n": URL_SAFE_NO_PAD.encode(&public.n), "e": URL_SAFE_NO_PAD.encode(&public.e) }] }).to_string();
    let fetch: Fetch = Arc::new(move |_: &str| Ok(certs.clone()));
    let config = CloudflareAccess { team_domain: "team.cloudflareaccess.com".into(), audience: vec![AUD.into()], groups_claim: "groups".into(), ..Default::default() };
    Verifier::with_fetch(config, fetch)
}

fn token(claims: Value) -> String {
    let b64 = |v: &Value| URL_SAFE_NO_PAD.encode(v.to_string());
    let input = format!("{}.{}", b64(&json!({ "alg": "RS256", "kid": "k1" })), b64(&claims));
    let key = pair();
    let mut sig = vec![0; key.public().modulus_len()];
    key.sign(&RSA_PKCS1_SHA256, &SystemRandom::new(), input.as_bytes(), &mut sig).unwrap();
    format!("{input}.{}", URL_SAFE_NO_PAD.encode(sig))
}

fn user_token(email: &str, groups: &[&str]) -> String {
    let now = openecraft_auth::unix_now();
    token(json!({ "aud": [AUD], "email": email, "exp": now + 600, "iat": now, "iss": "https://team.cloudflareaccess.com", "type": "app", "custom": { "groups": groups } }))
}

fn state() -> AppState {
    AppState::new(Store::in_memory(default_catalog()), Some(ADMIN_TOKEN.into()), AccessFile::in_memory(default_access())).with_cloudflare(verifier())
}

async fn call(app: &Router, method: &str, uri: &str, headers: &[(&str, &str)], body: &str) -> (StatusCode, String) {
    let mut req = Request::builder().method(method).uri(uri).header(header::CONTENT_TYPE, "application/json");
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let resp = app.clone().oneshot(req.body(Body::from(body.to_string())).unwrap()).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).to_string())
}

async fn info(app: &Router, headers: &[(&str, &str)]) -> ServerInfo {
    let (status, body) = call(app, "GET", "/api/v1/info", headers, "").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    serde_json::from_str(&body).unwrap()
}

#[tokio::test]
async fn the_user_of_an_access_token_gets_an_account_with_the_groups() {
    let state = state();
    let app = router(state.clone());
    let t = user_token("Anna@Example.com", &["Engineering"]);
    let user = info(&app, &[(ASSERTION_HEADER, &t)]).await.user.unwrap();
    assert_eq!((user.name.as_str(), user.provider.as_str(), user.role), ("anna@example.com", "cf", Role::Reader));
    assert_eq!(user.groups, ["cf:Engineering"]);
    let stored = crate::routes::store(&state).account("anna@example.com").unwrap().clone();
    assert!(stored.password.is_empty() && stored.sessions.is_empty(), "no password or session of the server");
    let t = user_token("anna@example.com", &["Quality"]);
    assert_eq!(info(&app, &[(ASSERTION_HEADER, &t)]).await.user.unwrap().groups, ["cf:Quality"], "the groups follow the token");
}

#[tokio::test]
async fn changes_need_the_rights_of_the_access_user() {
    let app = router(state());
    let t = user_token("anna@example.com", &[]);
    let part = r#"{"number": "CF.1", "manufacturer": "ACME"}"#;
    let (status, _) = call(&app, "PUT", "/api/v1/parts/CF.1", &[(ASSERTION_HEADER, &t)], part).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "a reader cannot change parts");
    let auth = format!("Bearer {ADMIN_TOKEN}");
    let (status, body) = call(&app, "PUT", "/api/v1/users/anna@example.com", &[("authorization", &auth)], r#"{"role": "editor"}"#).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = call(&app, "PUT", "/api/v1/parts/CF.1", &[(ASSERTION_HEADER, &t)], part).await;
    assert!(status.is_success(), "{status} {body}");
}

#[tokio::test]
async fn invalid_tokens_are_refused_and_the_identity_header_cannot_be_forged() {
    let app = router(state());
    let (status, body) = call(&app, "GET", "/api/v1/info", &[(ASSERTION_HEADER, "forged.token.here")], "").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    let mut expired = serde_json::from_slice::<Value>(&URL_SAFE_NO_PAD.decode(user_token("a@example.com", &[]).split('.').nth(1).unwrap()).unwrap()).unwrap();
    expired["exp"] = json!(1);
    assert_eq!(call(&app, "GET", "/api/v1/info", &[(ASSERTION_HEADER, &token(expired))], "").await.0, StatusCode::UNAUTHORIZED);
    let forged = json!({ "name": "admin", "provider": "cf" }).to_string();
    assert!(info(&app, &[(IDENTITY_HEADER, &forged)]).await.user.is_none(), "only the middleware sets the identity");
}

#[tokio::test]
async fn tokens_are_ignored_without_access_settings() {
    let app = router(AppState::new(Store::in_memory(default_catalog()), None, AccessFile::in_memory(default_access())));
    assert!(info(&app, &[(ASSERTION_HEADER, &user_token("anna@example.com", &[]))]).await.user.is_none());
}

#[tokio::test]
async fn an_access_user_cannot_take_the_name_of_another_account() {
    let state = state();
    let app = router(state.clone());
    let auth = format!("Bearer {ADMIN_TOKEN}");
    let (status, body) = call(&app, "PUT", "/api/v1/users/bob@example.com", &[("authorization", &auth)], r#"{"role": "admin", "password": "password-bob"}"#).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let t = user_token("bob@example.com", &[]);
    let (status, _) = call(&app, "GET", "/api/v1/info", &[(ASSERTION_HEADER, &t)], "").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "not the local administrator bob");
}

#[tokio::test]
async fn a_session_of_the_server_wins_over_the_access_token() {
    let app = router(state());
    let auth = format!("Bearer {ADMIN_TOKEN}");
    let t = user_token("anna@example.com", &[]);
    assert_eq!(info(&app, &[(ASSERTION_HEADER, &t), ("authorization", &auth)]).await.user.unwrap().name, "admin");
}

#[tokio::test]
async fn the_last_sign_in_with_access_is_listed_and_only_a_newer_one_is_stored() {
    let state = state();
    let app = router(state.clone());
    let at = |iat: u64| token(json!({ "aud": [AUD], "email": "anna@example.com", "exp": openecraft_auth::unix_now() + 600, "iat": iat, "iss": "https://team.cloudflareaccess.com", "type": "app" }));
    let signed_in = |state: &AppState| crate::routes::store(state).account("anna@example.com").unwrap().access_signed_in;
    info(&app, &[(ASSERTION_HEADER, &at(1_000))]).await;
    assert_eq!(signed_in(&state), 1_000);
    info(&app, &[(ASSERTION_HEADER, &at(900))]).await;
    assert_eq!(signed_in(&state), 1_000, "an older token does not move the time back");
    info(&app, &[(ASSERTION_HEADER, &at(2_000))]).await;
    let auth = format!("Bearer {ADMIN_TOKEN}");
    let (status, body) = call(&app, "GET", "/api/v1/users", &[("authorization", &auth)], "").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let users: Value = serde_json::from_str(&body).unwrap();
    let anna = users.as_array().unwrap().iter().find(|u| u["name"] == "anna@example.com").unwrap();
    assert_eq!(anna["signed_in"], 2_000, "{anna}");
}

#[tokio::test]
async fn pages_of_other_sites_cannot_change_anything_as_the_access_user() {
    let app = router(state());
    let t = user_token("anna@example.com", &[]);
    info(&app, &[(ASSERTION_HEADER, &t)]).await;
    let auth = format!("Bearer {ADMIN_TOKEN}");
    call(&app, "PUT", "/api/v1/users/anna@example.com", &[("authorization", &auth)], r#"{"role": "editor"}"#).await;
    let part = r#"{"number": "CF.2", "manufacturer": "ACME"}"#;
    let (status, body) = call(&app, "PUT", "/api/v1/parts/CF.2", &[(ASSERTION_HEADER, &t), ("sec-fetch-site", "same-site")], part).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(body.contains("cross-site request refused"), "{body}");
    assert_eq!(call(&app, "GET", "/api/v1/info", &[(ASSERTION_HEADER, &t), ("sec-fetch-site", "cross-site")], "").await.0, StatusCode::OK, "reading is not refused");
    let (status, body) = call(&app, "PUT", "/api/v1/parts/CF.2", &[(ASSERTION_HEADER, &t), ("sec-fetch-site", "same-origin")], part).await;
    assert!(status.is_success(), "the server's own pages: {status} {body}");
}

#[tokio::test]
async fn email_names_are_kept_for_the_users_of_access() {
    let app = router(state().with_registration(Some(true)));
    let login = |name: &str| format!(r#"{{"name": "{name}", "password": "password-long-enough"}}"#);
    let (status, body) = call(&app, "POST", "/api/v1/register", &[], &login("ceo@example.com")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(body.contains("reserved"), "{body}");
    let (status, body) = call(&app, "POST", "/api/v1/register", &[], &login("nina")).await;
    assert!(status.is_success(), "other names: {status} {body}");
}
