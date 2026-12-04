use super::*;
use crate::credentials::CredentialError;
use std::collections::HashMap;

const URL: &str = "https://parts.example.com";

/// The saved sign-ins; the second field is saved by "another program" while this one
/// waits for the renewal lock.
#[derive(Default)]
struct Store(Mutex<HashMap<String, String>>, Mutex<Option<String>>);

impl Store {
    fn grant(&self) -> Option<Grant> {
        self.0.lock().unwrap().get(URL).map(|json| serde_json::from_str(json).unwrap())
    }
}

impl CredentialStore for Store {
    fn load(&self, _: &str) -> Result<Option<String>, CredentialError> { Ok(None) }
    fn save(&self, _: &str, _: &str) -> Result<bool, CredentialError> { Ok(false) }
    fn forget(&self, _: &str) -> Result<bool, CredentialError> { Ok(false) }
    fn load_sign_in(&self, _: &str) -> Result<Option<String>, CredentialError> { Ok(Some("server-session".into())) }
    fn load_access(&self, url: &str) -> Result<Option<String>, CredentialError> { Ok(self.0.lock().unwrap().get(url).cloned()) }
    fn save_access(&self, url: &str, grant: &str) -> Result<bool, CredentialError> {
        self.0.lock().unwrap().insert(url.into(), grant.into());
        Ok(true)
    }
    fn forget_access(&self, url: &str) -> Result<bool, CredentialError> { Ok(self.0.lock().unwrap().remove(url).is_some()) }
    fn renewing_access(&self, url: &str) -> Result<Option<crate::credentials::RenewalLock>, CredentialError> {
        if let Some(other) = self.1.lock().unwrap().take() {
            self.0.lock().unwrap().insert(url.into(), other);
        }
        Ok(None)
    }
}

fn respond(status: u16, body: &str) -> ehttp::Result<ehttp::Response> {
    Ok(ehttp::Response {
        url: String::new(),
        ok: (200..300).contains(&status),
        status,
        status_text: String::new(),
        headers: ehttp::Headers::default(),
        bytes: body.as_bytes().to_vec(),
    })
}

fn form(request: &ehttp::Request) -> HashMap<String, String> {
    url::form_urlencoded::parse(&request.body).into_owned().collect()
}

fn grant(expires_at: u64) -> Grant {
    Grant {
        client_id: "client-1".into(),
        token_endpoint: "https://parts.example.com/cdn-cgi/access/oauth/token".into(),
        resource: URL.into(),
        access_token: "oauth:old".into(),
        expires_at,
        refresh_token: "refresh-1".into(),
    }
}

const METADATA: &str = r#"{"issuer":"https://parts.example.com","authorization_endpoint":"https://parts.example.com/cdn-cgi/access/oauth/authorize","token_endpoint":"https://parts.example.com/cdn-cgi/access/oauth/token","registration_endpoint":"https://parts.example.com/cdn-cgi/access/oauth/register","code_challenge_methods_supported":["S256"]}"#;

#[test]
fn the_code_challenge_is_that_of_rfc_7636() {
    assert_eq!(challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    assert_eq!(base64url(b"f"), "Zg");
    assert_eq!(base64url(b"fo"), "Zm8");
    assert_eq!(base64url(b"foo"), "Zm9v");
    assert_eq!(base64url(&[0xfb, 0xff]), "-_8");
}

#[test]
fn the_answer_of_the_sign_in_page_must_belong_to_it() {
    assert_eq!(callback("code=abc&state=s1", "s1"), Ok("abc".into()));
    assert!(callback("code=abc&state=other", "s1").is_err());
    assert!(callback("code=abc", "s1").is_err());
    let refused = callback("error=access_denied&error_description=Not+allowed&state=s1", "s1").unwrap_err();
    assert!(refused.contains("Not allowed"), "{refused}");
    assert!(callback("state=s1", "s1").is_err());
}

#[test]
fn a_challenge_of_access_has_www_authenticate() {
    let mut challenged = respond(401, "").unwrap();
    challenged.headers.insert("WWW-Authenticate", "Bearer realm=\"OAuth\"");
    assert!(is_challenge(&Ok(challenged)));
    assert!(!is_challenge(&respond(401, "{\"error\":\"missing or wrong access token\"}")), "the parts server's own 401");
    assert!(!is_challenge(&respond(200, "{}")));
    let challenge = |value: &str| {
        let mut r = respond(401, "").unwrap();
        r.headers.insert("WWW-Authenticate", value);
        is_challenge(&Ok(r))
    };
    assert!(!challenge("Basic realm=\"proxy\""), "an authenticating proxy is not Access");
    assert!(challenge("Basic realm=\"proxy\", Bearer error=\"invalid_token\""));
    assert!(challenge("bearer"));
}

#[test]
fn the_sign_in_server_comes_from_the_metadata_of_access() {
    let fetch = |r: &ehttp::Request| match r.url.as_str() {
        "https://parts.example.com/.well-known/oauth-protected-resource" => respond(200, r#"{"resource":"https://parts.example.com/","authorization_servers":["https://auth.example.com"]}"#),
        "https://auth.example.com/.well-known/oauth-authorization-server" => respond(200, METADATA),
        _ => respond(404, ""),
    };
    let (metadata, resource) = discover("https://parts.example.com/api", &fetch).unwrap();
    assert_eq!(resource, "https://parts.example.com/");
    assert_eq!(metadata.token_endpoint, "https://parts.example.com/cdn-cgi/access/oauth/token");

    // Without the resource metadata: the address and the server's own origin.
    let fetch = |r: &ehttp::Request| match r.url.as_str() {
        "https://parts.example.com:8443/.well-known/oauth-authorization-server" => respond(200, METADATA),
        _ => respond(404, ""),
    };
    let (_, resource) = discover("https://parts.example.com:8443/", &fetch).unwrap();
    assert_eq!(resource, "https://parts.example.com:8443");

    let none = discover(URL, &|_: &ehttp::Request| respond(302, "<html>")).unwrap_err();
    assert!(none.contains("Cloudflare Access"), "{none}");
    let plain = METADATA.replace("\"S256\"", "\"plain\"");
    let fetch = move |r: &ehttp::Request| if r.url.ends_with("oauth-authorization-server") { respond(200, &plain) } else { respond(404, "") };
    assert!(discover(URL, &fetch).unwrap_err().contains("S256"));
}

#[test]
fn a_valid_access_token_is_used_and_an_expiring_one_renewed() {
    let store = Store::default();
    let never = |_: &ehttp::Request| -> ehttp::Result<ehttp::Response> { panic!("no request expected") };
    assert_eq!(bearer(URL, &store, &never, 1000).unwrap(), None);
    save(URL, &store, &grant(2000)).unwrap();
    assert_eq!(bearer(URL, &store, &never, 1000).unwrap().as_deref(), Some("oauth:old"));

    let sent = Mutex::new(Vec::new());
    let fetch = |r: &ehttp::Request| {
        sent.lock().unwrap().push(form(r));
        respond(200, r#"{"access_token":"oauth:new","token_type":"Bearer","expires_in":300,"refresh_token":"refresh-2"}"#)
    };
    assert_eq!(bearer(URL, &store, &fetch, 1950).unwrap().as_deref(), Some("oauth:new"), "less than a minute left");
    let sent = sent.into_inner().unwrap();
    assert_eq!(sent[0]["grant_type"], "refresh_token");
    assert_eq!(sent[0]["refresh_token"], "refresh-1");
    assert_eq!(sent[0]["client_id"], "client-1");
    assert_eq!(sent[0]["resource"], URL);
    let renewed = store.grant().unwrap();
    assert_eq!((renewed.access_token.as_str(), renewed.expires_at, renewed.refresh_token.as_str()), ("oauth:new", 2250, "refresh-2"));
}

#[test]
fn a_refused_renewal_removes_the_sign_in_but_a_failed_one_keeps_it() {
    let store = Store::default();
    save(URL, &store, &grant(100)).unwrap();
    assert!(bearer(URL, &store, &|_: &ehttp::Request| Err("io: timed out".into()), 1000).is_err());
    assert!(store.grant().is_some(), "no answer: try again later");
    assert_eq!(bearer(URL, &store, &|_: &ehttp::Request| respond(400, r#"{"error":"invalid_grant"}"#), 1000).unwrap(), None);
    assert!(store.grant().is_none());
}

#[test]
fn a_sign_in_renewed_by_another_program_is_used_and_kept() {
    let renewed_elsewhere = || serde_json::to_string(&Grant { access_token: "oauth:other".into(), expires_at: 2000, refresh_token: "refresh-2".into(), ..grant(2000) }).unwrap();
    let never = |_: &ehttp::Request| -> ehttp::Result<ehttp::Response> { panic!("no renewal: the other program did it") };
    let store = Store::default();
    save(URL, &store, &grant(100)).unwrap();
    *store.1.lock().unwrap() = Some(renewed_elsewhere());
    assert_eq!(bearer(URL, &store, &never, 1000).unwrap().as_deref(), Some("oauth:other"), "renewed while this one waited");

    let store = Store::default();
    save(URL, &store, &grant(100)).unwrap();
    let refused_after_the_other_won = |_: &ehttp::Request| {
        store.0.lock().unwrap().insert(URL.into(), renewed_elsewhere());
        respond(400, r#"{"error":"invalid_grant"}"#)
    };
    assert_eq!(bearer(URL, &store, &refused_after_the_other_won, 1000).unwrap().as_deref(), Some("oauth:other"));
    assert_eq!(store.grant().unwrap().access_token, "oauth:other", "the sign-in of the other program stays");
}

#[test]
fn connections_prefer_access_then_the_given_token_then_the_saved_sign_in() {
    let store = Store::default();
    let never = |_: &ehttp::Request| -> ehttp::Result<ehttp::Response> { panic!("no request expected") };
    let token = |(c, s): (Connection, Source)| (c.parts_server().unwrap().token.clone(), s);
    assert_eq!(token(connection(PortalKind::OpenECraft, URL, "", &store, &never).unwrap()), ("server-session".into(), Source::Saved));
    assert_eq!(token(connection(PortalKind::OpenECraft, URL, "typed", &store, &never).unwrap()), ("typed".into(), Source::Given));
    save(URL, &store, &grant(now() + 600)).unwrap();
    assert_eq!(token(connection(PortalKind::OpenECraft, URL, "", &store, &never).unwrap()), ("oauth:old".into(), Source::Access));
    assert_eq!(token(connection(PortalKind::OpenECraft, URL, "typed", &store, &never).unwrap()), ("oauth:old".into(), Source::Access), "a token of the server does not pass Access");
    let (eplan, source) = connection(PortalKind::Eplan, URL, "", &store, &never).unwrap();
    assert_eq!((eplan.kind(), source), (PortalKind::Eplan, Source::Saved), "no Access sign-in for the EPLAN Data Portal");
}

#[test]
fn signing_in_registers_the_client_and_exchanges_the_code() {
    let store = Store::default();
    let sent = Mutex::new(Vec::<ehttp::Request>::new());
    let fetch = |r: &ehttp::Request| {
        sent.lock().unwrap().push(r.clone());
        match r.url.as_str() {
            "https://parts.example.com/.well-known/oauth-authorization-server" => respond(200, METADATA),
            "https://parts.example.com/cdn-cgi/access/oauth/register" => respond(201, r#"{"client_id":"client-7"}"#),
            "https://parts.example.com/cdn-cgi/access/oauth/token" => respond(200, r#"{"access_token":"oauth:first","expires_in":900,"refresh_token":"refresh-7"}"#),
            _ => respond(404, ""),
        }
    };
    let opened = Mutex::new(String::new());
    // The "browser": signs in and is sent back to the port of the client.
    let browser = |page: &str| {
        *opened.lock().unwrap() = page.to_string();
        let query: HashMap<String, String> = url::Url::parse(page).unwrap().query_pairs().into_owned().collect();
        let back = format!("{}?code=code-7&state={}", query["redirect_uri"], query["state"]);
        std::thread::spawn(move || {
            let address = back.trim_start_matches("http://").split('/').next().unwrap().to_string();
            let path = &back[back.find("/callback").unwrap()..];
            let mut icon = TcpStream::connect(&address).unwrap();
            icon.write_all(b"GET /favicon.ico HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            // Another page that found the port cannot end the sign-in.
            let mut forged = TcpStream::connect(&address).unwrap();
            forged.write_all(b"GET /callback?state=forged&code=evil HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            let _ = forged.read_to_string(&mut String::new());
            let mut stream = TcpStream::connect(&address).unwrap();
            write!(stream, "GET {path} HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            let mut page = String::new();
            let _ = stream.read_to_string(&mut page);
            assert!(page.starts_with("HTTP/1.1 200") && page.contains("Cloudflare Access"), "{page}");
        });
    };
    let random = |len: usize| Some((0..len as u8).collect::<Vec<u8>>());
    sign_in_with(URL, &store, &fetch, &browser, &|| false, &random).unwrap();

    let page = opened.into_inner().unwrap();
    let query: HashMap<String, String> = url::Url::parse(&page).unwrap().query_pairs().into_owned().collect();
    assert!(page.starts_with("https://parts.example.com/cdn-cgi/access/oauth/authorize?"));
    assert_eq!((query["response_type"].as_str(), query["client_id"].as_str(), query["code_challenge_method"].as_str()), ("code", "client-7", "S256"));
    assert_eq!(query["resource"], URL);
    assert!(query["redirect_uri"].starts_with("http://127.0.0.1:"));

    let sent = sent.into_inner().unwrap();
    let registration: serde_json::Value = serde_json::from_slice(&sent.iter().find(|r| r.url.ends_with("/register")).unwrap().body).unwrap();
    assert_eq!(registration["redirect_uris"][0], query["redirect_uri"].as_str());
    assert_eq!(registration["token_endpoint_auth_method"], "none");
    let exchange = form(sent.iter().find(|r| r.url.ends_with("/token")).unwrap());
    assert_eq!(exchange["grant_type"], "authorization_code");
    assert_eq!(exchange["code"], "code-7");
    assert_eq!(exchange["redirect_uri"], query["redirect_uri"]);
    assert_eq!(challenge(&exchange["code_verifier"]), query["code_challenge"], "PKCE");

    let saved = store.grant().unwrap();
    assert_eq!((saved.client_id.as_str(), saved.access_token.as_str(), saved.refresh_token.as_str()), ("client-7", "oauth:first", "refresh-7"));
    assert!(forget(URL, &store).unwrap() && store.grant().is_none());
}

#[test]
fn sign_in_pages_must_be_https() {
    for endpoint in ["file:///C:/Windows/System32/calc.exe", "ms-settings:privacy", "http://parts.example.com/authorize"] {
        let metadata = METADATA.replace("https://parts.example.com/cdn-cgi/access/oauth/authorize", endpoint);
        let fetch = |r: &ehttp::Request| match r.url.as_str() {
            "https://parts.example.com/.well-known/oauth-authorization-server" => respond(200, &metadata),
            _ => respond(404, ""),
        };
        let error = discover(URL, &fetch).unwrap_err();
        assert!(error.contains("not https"), "{endpoint}: {error}");
        let parsed: Metadata = serde_json::from_str(&metadata).unwrap();
        assert!(authorize_url(&parsed, "c", "http://127.0.0.1:1/callback", "x", "s", URL).is_err(), "{endpoint}");
    }
    let token = METADATA.replace("https://parts.example.com/cdn-cgi/access/oauth/token", "http://parts.example.com/token");
    assert!(discover(URL, &|_: &ehttp::Request| respond(200, &token)).unwrap_err().contains("not https"));
}

#[test]
fn servers_without_access_keep_working_over_http() {
    let never = |_: &ehttp::Request| -> ehttp::Result<ehttp::Response> { panic!("no Access request for a plain server") };
    let (plain, source) = connection(PortalKind::OpenECraft, "http://parts.lan:8090", "", &Store::default(), &never).unwrap();
    assert_eq!(source, Source::Saved);
    let _ = plain.info().run(|r: &ehttp::Request| {
        assert!(r.url.starts_with("http://parts.lan:8090/"), "{}", r.url);
        respond(500, "")
    });
    let (_, source) = connection(PortalKind::OpenECraft, "http://parts.lan:8090", "typed-token", &Store::default(), &never).unwrap();
    assert_eq!(source, Source::Given);
}

#[test]
fn waiting_for_the_browser_ends_when_cancelled() {
    let redirect = Redirect::new().unwrap();
    let error = redirect.wait("s", Instant::now() + Duration::from_secs(60), &|| true).unwrap_err();
    assert!(error.contains("cancelled"), "{error}");
    assert!(redirect.wait("s", Instant::now(), &|| false).is_err(), "time is up");
}

#[test]
fn without_a_random_generator_there_is_no_sign_in() {
    let error = sign_in_with(URL, &Store::default(), &|_: &ehttp::Request| respond(404, ""), &|_: &str| {}, &|| false, &|_| None).unwrap_err();
    assert!(error.contains("not available"), "{error}");
}

#[test]
fn without_a_saved_sign_in_the_clock_is_not_read() {
    // The web editor has no store for a sign-in and `std` has no clock there.
    let never = |_: &ehttp::Request| -> ehttp::Result<ehttp::Response> { panic!("no request expected") };
    let bearer = saved_bearer(URL, &Store::default(), &never, || panic!("the clock must not be read"));
    assert_eq!(bearer, Ok(None));
}
