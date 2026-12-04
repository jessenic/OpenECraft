use super::*;
use axum::body::Body;
use axum::http::Request;

#[tokio::test]
async fn answers_get_the_security_headers() {
    let resp = security_headers(Response::new(Body::from("x"))).await;
    let h = resp.headers();
    assert_eq!(h[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(h[header::X_FRAME_OPTIONS], "DENY");
    assert_eq!(h[header::REFERRER_POLICY], "no-referrer");
    assert_eq!(h[header::CONTENT_SECURITY_POLICY], DEFAULT_CSP);
    // A policy of the answer is kept.
    let mut own = Response::new(Body::from("x"));
    own.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'self'"));
    assert_eq!(security_headers(own).await.headers()[header::CONTENT_SECURITY_POLICY], "default-src 'self'");
}

#[tokio::test]
async fn client_address() {
    let (mut parts, _) = Request::new(Body::empty()).into_parts();
    assert_eq!(ClientIp::from_request_parts(&mut parts, &()).await.unwrap(), ClientIp(None));
    parts.extensions.insert(ConnectInfo(SocketAddr::from(([192, 0, 2, 7], 4711))));
    assert_eq!(ClientIp::from_request_parts(&mut parts, &()).await.unwrap(), ClientIp(Some(IpAddr::from([192, 0, 2, 7]))));
}

async fn ip(req: Request<Body>, peer: [u8; 4], trusted: &[[u8; 4]]) -> IpAddr {
    let (mut parts, _) = req.into_parts();
    parts.extensions.insert(ConnectInfo(SocketAddr::from((peer, 4711))));
    parts.extensions.insert(TrustedProxies(trusted.iter().map(|a| IpAddr::from(*a)).collect()));
    ClientIp::from_request_parts(&mut parts, &()).await.unwrap().0.unwrap()
}

#[tokio::test]
async fn trusted_proxies_name_the_client() {
    let cf = || Request::builder().header("CF-Connecting-IP", "198.51.100.9").header("X-Forwarded-For", "203.0.113.1").body(Body::empty()).unwrap();
    assert_eq!(ip(cf(), [127, 0, 0, 1], &[[127, 0, 0, 1]]).await, IpAddr::from([198, 51, 100, 9]));
    assert_eq!(ip(cf(), [192, 0, 2, 7], &[[127, 0, 0, 1]]).await, IpAddr::from([192, 0, 2, 7]), "others cannot name a client");
    let xff = Request::builder().header("X-Forwarded-For", "203.0.113.1, 203.0.113.2").body(Body::empty()).unwrap();
    assert_eq!(ip(xff, [127, 0, 0, 1], &[[127, 0, 0, 1]]).await, IpAddr::from([203, 0, 113, 2]), "the address the proxy added");
    let bad = Request::builder().header("CF-Connecting-IP", "nonsense").body(Body::empty()).unwrap();
    assert_eq!(ip(bad, [127, 0, 0, 1], &[[127, 0, 0, 1]]).await, IpAddr::from([127, 0, 0, 1]));
}
