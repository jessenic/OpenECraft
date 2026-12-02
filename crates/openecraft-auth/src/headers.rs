//! What every answer of the servers carries and what they know of the client: headers
//! that keep browsers from guessing types, framing pages or passing addresses on, and
//! the address of the client (failed sign-ins are counted per client).

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::request::Parts;
use axum::http::{header, HeaderValue};
use axum::response::Response;
use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};

/// Content security policy of answers without one of their own: nothing is loaded or
/// run, and the answer is not shown in frames.
pub const DEFAULT_CSP: &str = "default-src 'none'; frame-ancestors 'none'";

/// Middleware for `axum::middleware::map_response`: adds `X-Content-Type-Options`,
/// `X-Frame-Options`, `Referrer-Policy` and, if the answer has none,
/// [`DEFAULT_CSP`].
pub async fn security_headers(mut resp: Response) -> Response {
    let h = resp.headers_mut();
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    if !h.contains_key(header::CONTENT_SECURITY_POLICY) {
        h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(DEFAULT_CSP));
    }
    resp
}

/// The address of the client, if the server was started with
/// `into_make_service_with_connect_info::<SocketAddr>()` (not in tests). Requests from
/// a [`TrustedProxies`] address are counted for the client the proxy names in
/// `CF-Connecting-IP` (Cloudflare) or as the last address of `X-Forwarded-For`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClientIp(pub Option<IpAddr>);

/// Reverse proxies whose headers name the client (an extension of the router, e.g.
/// `127.0.0.1` for cloudflared on the same machine).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrustedProxies(pub Vec<IpAddr>);

impl<S: Send + Sync> FromRequestParts<S> for ClientIp {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let peer = parts.extensions.get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip());
        let trusted = peer.is_some_and(|p| parts.extensions.get::<TrustedProxies>().is_some_and(|t| t.0.contains(&p)));
        if !trusted {
            return Ok(ClientIp(peer));
        }
        let header = |name: &str| parts.headers.get(name).and_then(|v| v.to_str().ok());
        let named = header("cf-connecting-ip")
            .and_then(|v| v.trim().parse().ok())
            .or_else(|| header("x-forwarded-for").and_then(|v| v.rsplit(',').next()).and_then(|v| v.trim().parse().ok()));
        Ok(ClientIp(named.or(peer)))
    }
}

#[cfg(test)]
mod tests;
