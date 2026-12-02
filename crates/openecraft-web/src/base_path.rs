//! The path a server is also reached under behind a reverse proxy that sends the whole
//! address on, e.g. a Cloudflare Tunnel with `https://example.com/parts` (`--base-path
//! /parts`). The prefix is removed before the routes see the request, so the server
//! answers at the root as well (clients on the network); `/parts` itself is sent on to
//! `/parts/`, where the relative links of the web page resolve.

use axum::extract::{Request, State};
use axum::http::uri::PathAndQuery;
use axum::http::Uri;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Router;
use std::sync::Arc;

/// The base path of a setting: starts with `/`, no trailing `/`; `None` for the root.
pub fn parse(text: &str) -> Result<Option<String>, String> {
    let path = text.trim().trim_end_matches('/');
    if path.is_empty() {
        return Ok(None);
    }
    let valid = path.starts_with('/')
        && path[1..].split('/').all(|s| !s.is_empty() && s != "." && s != ".." && s.chars().all(|c| c.is_ascii_alphanumeric() || "-._~".contains(c)));
    if valid {
        Ok(Some(path.to_string()))
    } else {
        Err(format!("base path {text:?} is no path such as /parts"))
    }
}

/// The router, also under `base` when one is set.
pub fn under(base: Option<&str>, router: Router) -> Router {
    match base {
        None => router,
        Some(base) => Router::new().fallback_service(router).layer(middleware::from_fn_with_state(Arc::<str>::from(base), strip)),
    }
}

async fn strip(State(base): State<Arc<str>>, mut request: Request, next: Next) -> Response {
    let uri = request.uri();
    let query = uri.query().map(|q| format!("?{q}")).unwrap_or_default();
    if uri.path() == &*base {
        return Redirect::permanent(&format!("{base}/{query}")).into_response();
    }
    if let Some(rest) = uri.path().strip_prefix(&*base).filter(|rest| rest.starts_with('/')) {
        let mut parts = uri.clone().into_parts();
        parts.path_and_query = format!("{rest}{query}").parse::<PathAndQuery>().ok();
        if let Ok(stripped) = Uri::from_parts(parts) {
            *request.uri_mut() = stripped;
        }
    }
    next.run(request).await
}

#[cfg(test)]
mod tests;
