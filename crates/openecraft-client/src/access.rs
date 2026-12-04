//! Sign-in to a parts or project server behind Cloudflare Access with its managed OAuth: the
//! client registers itself, the user signs in with the identity provider of Access in
//! the web browser (PKCE, answer to a port of `127.0.0.1`), and the access token goes
//! with every request as `Authorization: Bearer …`. Access swaps it for its token of
//! the user, which the server checks. The grant (tokens, client) is kept in the
//! credential store and renewed with its refresh token before it expires.

use crate::credentials::{self, CredentialStore};
use crate::{Connection, PortalKind};
use openecraft_i18n::{tr, tr_fmt};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Sends a request and waits for its answer.
pub type Fetch<'a> = &'a dyn Fn(&ehttp::Request) -> ehttp::Result<ehttp::Response>;

/// How long the sign-in in the web browser may take.
pub const SIGN_IN_TIMEOUT: Duration = Duration::from_secs(300);
/// Access tokens are renewed this many seconds before they expire.
const EARLY: u64 = 60;
/// Lifetime of an access token whose answer names none (the default of Access).
const LIFETIME: u64 = 900;
/// One renewal at a time in this program (the store makes other programs wait): refresh
/// tokens may only be used once.
static RENEW: Mutex<()> = Mutex::new(());

/// What the credential store keeps of a sign-in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grant {
    pub client_id: String,
    pub token_endpoint: String,
    #[serde(default)]
    pub resource: String,
    pub access_token: String,
    /// Seconds since 1970.
    pub expires_at: u64,
    #[serde(default)]
    pub refresh_token: String,
}

/// Where the token of a connection comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Typed in, from the command line or the environment.
    Given,
    /// The sign-in with Cloudflare Access saved on this computer.
    Access,
    /// The saved sign-in of the server or PAT of the EPLAN endpoint, if any.
    Saved,
}

/// The authorization server of an Access application (RFC 8414).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Metadata {
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    #[serde(default)]
    pub registration_endpoint: Option<String>,
    #[serde(default)]
    pub code_challenge_methods_supported: Vec<String>,
}

#[derive(Deserialize)]
struct ProtectedResource {
    #[serde(default)]
    resource: String,
    #[serde(default)]
    authorization_servers: Vec<String>,
}

#[derive(Deserialize)]
struct Registered {
    client_id: String,
}

#[derive(Deserialize)]
struct Tokens {
    access_token: String,
    #[serde(default)]
    expires_in: Option<u64>,
    #[serde(default)]
    refresh_token: Option<String>,
}

/// Seconds since 1970.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The answer asks for a sign-in with Cloudflare Access: `401` with a `Bearer`
/// challenge in `WWW-Authenticate` (the parts server itself sends none; `Basic` of an
/// authenticating proxy is not one of Access).
pub fn is_challenge(response: &ehttp::Result<ehttp::Response>) -> bool {
    let bearer = |value: &str| value.split(',').any(|c| c.trim_start().get(..6).is_some_and(|s| s.eq_ignore_ascii_case("bearer")));
    matches!(response, Ok(r) if r.status == 401 && r.headers.get("www-authenticate").is_some_and(bearer))
}

/// The connection of a parts client: the saved sign-in with Cloudflare Access
/// (renewed when needed), else the token given, else the saved sign-in or PAT. A
/// server behind Access takes only tokens of Access, so the sign-in comes before a
/// token of the server itself (e.g. one from the environment).
pub fn connection(kind: PortalKind, url: &str, token: &str, store: &(impl CredentialStore + ?Sized), fetch: Fetch) -> Result<(Connection, Source), String> {
    if kind == PortalKind::OpenECraft {
        if let Some((bearer, _)) = saved_bearer(url, store, fetch, now)? {
            return Ok((Connection::new(kind, url, &bearer), Source::Access));
        }
    }
    if !token.trim().is_empty() {
        return Ok((Connection::new(kind, url, token), Source::Given));
    }
    Ok((credentials::connection_with_store(kind, url, token, store)?, Source::Saved))
}

/// The access token of the saved sign-in, renewed shortly before it expires. `None`
/// without a sign-in, or when Access refuses to renew it (the sign-in is removed).
pub fn bearer(url: &str, store: &(impl CredentialStore + ?Sized), fetch: Fetch, now: u64) -> Result<Option<String>, String> {
    Ok(saved_bearer(url, store, fetch, || now)?.map(|(token, _)| token))
}

/// [`bearer`] and the seconds it stays valid, for clients that keep it and renew it in
/// time (the project server client of the editor). The clock is read only for a saved
/// sign-in.
pub fn bearer_lifetime(url: &str, store: &(impl CredentialStore + ?Sized), fetch: Fetch) -> Result<Option<(String, u64)>, String> {
    let mut read = 0;
    let found = saved_bearer(url, store, fetch, || {
        read = now();
        read
    })?;
    Ok(found.map(|(token, expires_at)| (token, expires_at.saturating_sub(read))))
}

/// [`bearer`] and when it expires, reading the clock only for a saved sign-in: the web
/// has neither a store for it nor a clock of `std`.
fn saved_bearer(url: &str, store: &(impl CredentialStore + ?Sized), fetch: Fetch, now: impl FnOnce() -> u64) -> Result<Option<(String, u64)>, String> {
    let _renewing = RENEW.lock().unwrap_or_else(|e| e.into_inner());
    let Some((_, grant)) = load(url, store)? else { return Ok(None) };
    let now = now();
    if grant.expires_at > now + EARLY {
        return Ok(Some((grant.access_token, grant.expires_at)));
    }
    // Another program may have renewed it meanwhile.
    let _others = store.renewing_access(url).map_err(|e| e.to_string())?;
    let Some((saved, grant)) = load(url, store)? else { return Ok(None) };
    if grant.expires_at > now + EARLY {
        return Ok(Some((grant.access_token, grant.expires_at)));
    }
    if grant.refresh_token.is_empty() {
        store.forget_access_if(url, &saved).map_err(|e| e.to_string())?;
        return Ok(None);
    }
    let mut form = vec![("grant_type", "refresh_token"), ("refresh_token", grant.refresh_token.as_str()), ("client_id", grant.client_id.as_str())];
    if !grant.resource.is_empty() {
        form.push(("resource", grant.resource.as_str()));
    }
    match tokens(&grant.token_endpoint, &form, fetch) {
        Ok(tokens) => {
            let renewed = Grant {
                access_token: tokens.access_token,
                expires_at: now + tokens.expires_in.unwrap_or(LIFETIME),
                refresh_token: tokens.refresh_token.unwrap_or(grant.refresh_token.clone()),
                ..grant
            };
            save(url, store, &renewed)?;
            Ok(Some((renewed.access_token, renewed.expires_at)))
        }
        Err(TokenError::Refused(_)) => {
            // Only this sign-in: one saved meanwhile by another program stays.
            if store.forget_access_if(url, &saved).map_err(|e| e.to_string())? {
                return Ok(None);
            }
            Ok(load(url, store)?.map(|(_, g)| g).filter(|g| g.expires_at > now + EARLY).map(|g| (g.access_token, g.expires_at)))
        }
        Err(TokenError::Failed(e)) => Err(e),
    }
}

/// Signs in with the web browser: `open` shows the sign-in page of Access. The sign-in
/// is saved for `url`. `cancelled` ends the wait for the browser early.
pub fn sign_in(url: &str, store: &(impl CredentialStore + ?Sized), fetch: Fetch, open: &dyn Fn(&str), cancelled: &dyn Fn() -> bool) -> Result<(), String> {
    sign_in_with(url, store, fetch, open, cancelled, &credentials::random)
}

fn sign_in_with(
    url: &str,
    store: &(impl CredentialStore + ?Sized),
    fetch: Fetch,
    open: &dyn Fn(&str),
    cancelled: &dyn Fn() -> bool,
    random: &dyn Fn(usize) -> Option<Vec<u8>>,
) -> Result<(), String> {
    let random_text = |len| random(len).map(|b| base64url(&b)).ok_or_else(|| tr("Sign-in with Cloudflare Access is not available on this system").to_string());
    let (verifier, state) = (random_text(32)?, random_text(16)?);
    let (metadata, resource) = discover(url, fetch)?;
    let redirect = Redirect::new()?;
    let client_id = register(&metadata, &redirect.uri, fetch)?;
    open(&authorize_url(&metadata, &client_id, &redirect.uri, &challenge(&verifier), &state, &resource)?);
    let code = redirect.wait(&state, Instant::now() + SIGN_IN_TIMEOUT, cancelled)?;
    let form = [
        ("grant_type", "authorization_code"),
        ("code", code.as_str()),
        ("redirect_uri", redirect.uri.as_str()),
        ("client_id", client_id.as_str()),
        ("code_verifier", verifier.as_str()),
        ("resource", resource.as_str()),
    ];
    let tokens = tokens(&metadata.token_endpoint, &form, fetch).map_err(TokenError::text)?;
    let grant = Grant {
        client_id,
        token_endpoint: metadata.token_endpoint,
        resource,
        access_token: tokens.access_token,
        expires_at: now() + tokens.expires_in.unwrap_or(LIFETIME),
        refresh_token: tokens.refresh_token.unwrap_or_default(),
    };
    save(url, store, &grant)
}

/// Removes the saved sign-in; `true` if there was one.
pub fn forget(url: &str, store: &(impl CredentialStore + ?Sized)) -> Result<bool, String> {
    store.forget_access(url).map_err(|e| e.to_string())
}

/// The saved sign-in as stored and read.
fn load(url: &str, store: &(impl CredentialStore + ?Sized)) -> Result<Option<(String, Grant)>, String> {
    let saved = store.load_access(url).map_err(|e| e.to_string())?;
    Ok(saved.and_then(|json| serde_json::from_str(&json).ok().map(|grant| (json, grant))))
}

fn save(url: &str, store: &(impl CredentialStore + ?Sized), grant: &Grant) -> Result<(), String> {
    let json = serde_json::to_string(grant).map_err(|e| e.to_string())?;
    match store.save_access(url, &json).map_err(|e| e.to_string())? {
        true => Ok(()),
        false => Err(tr("The sign-in with Cloudflare Access cannot be saved for this server").to_string()),
    }
}

/// The authorization server of the Access application in front of `url` and the
/// resource to ask tokens for: from the protected resource metadata (RFC 9728) if
/// Access offers it, otherwise the address itself and its origin.
pub fn discover(url: &str, fetch: Fetch) -> Result<(Metadata, String), String> {
    let base = origin_url(url).ok_or_else(|| tr("the address is not a valid URL (e.g. http://server:8090)").to_string())?;
    let protected: Option<ProtectedResource> = get_json(&format!("{base}/.well-known/oauth-protected-resource"), fetch).ok();
    let resource = protected.as_ref().map(|p| p.resource.trim().to_string()).filter(|r| !r.is_empty()).unwrap_or_else(|| url.trim().trim_end_matches('/').to_string());
    let issuer = protected.and_then(|p| p.authorization_servers.into_iter().next()).and_then(|s| origin_url(&s)).unwrap_or(base);
    let metadata: Metadata = get_json(&format!("{issuer}/.well-known/oauth-authorization-server"), fetch)
        .map_err(|e| tr_fmt!("The server offers no sign-in with Cloudflare Access ({})", e))?;
    let endpoints = [Some(&metadata.authorization_endpoint), Some(&metadata.token_endpoint), metadata.registration_endpoint.as_ref()];
    if let Some(endpoint) = endpoints.into_iter().flatten().find(|e| !is_https(e)) {
        return Err(tr_fmt!("The sign-in server of Cloudflare Access names an address that is not https: {}", endpoint));
    }
    let methods = &metadata.code_challenge_methods_supported;
    if !methods.is_empty() && !methods.iter().any(|m| m == "S256") {
        return Err(tr("The sign-in server of Cloudflare Access does not support PKCE (S256)").to_string());
    }
    Ok((metadata, resource))
}

/// An address of `https` (the web browser opens the sign-in page, which must not be a
/// program or a file).
fn is_https(url: &str) -> bool {
    url::Url::parse(url.trim()).is_ok_and(|u| u.scheme() == "https" && u.host().is_some())
}

/// `https://host[:port]` of an address.
fn origin_url(url: &str) -> Option<String> {
    let (scheme, host, port) = crate::origin(url)?;
    let host = if host.contains(':') { format!("[{host}]") } else { host };
    let default = matches!((scheme.as_str(), port), ("https", 443) | ("http", 80));
    Some(if default { format!("{scheme}://{host}") } else { format!("{scheme}://{host}:{port}") })
}

fn get_json<T: DeserializeOwned>(url: &str, fetch: Fetch) -> Result<T, String> {
    let mut request = ehttp::Request::get(url);
    request.headers.insert("Accept", "application/json");
    crate::decode(fetch(&request))
}

/// Dynamic client registration (RFC 7591) of OpenECraft as a public client.
fn register(metadata: &Metadata, redirect_uri: &str, fetch: Fetch) -> Result<String, String> {
    let endpoint = metadata.registration_endpoint.as_deref().filter(|e| !e.trim().is_empty())
        .ok_or_else(|| tr("The sign-in server of Cloudflare Access does not register clients").to_string())?;
    let body = serde_json::json!({
        "client_name": "OpenECraft",
        "redirect_uris": [redirect_uri],
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none",
    });
    let request = crate::endpoint::with_content_type(ehttp::Request::post(endpoint, body.to_string().into_bytes()), "application/json");
    let registered: Registered = crate::decode(fetch(&request)).map_err(|e| tr_fmt!("Cloudflare Access did not register OpenECraft ({})", e))?;
    Ok(registered.client_id)
}

/// The address of the sign-in page.
pub fn authorize_url(metadata: &Metadata, client_id: &str, redirect_uri: &str, challenge: &str, state: &str, resource: &str) -> Result<String, String> {
    let mut url = url::Url::parse(&metadata.authorization_endpoint).map_err(|e| e.to_string())?;
    if url.scheme() != "https" {
        return Err(tr_fmt!("The sign-in server of Cloudflare Access names an address that is not https: {}", metadata.authorization_endpoint));
    }
    url.query_pairs_mut()
        .append_pair("response_type", "code")
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("code_challenge", challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", state)
        .append_pair("resource", resource);
    Ok(url.into())
}

/// The PKCE code challenge of a verifier (S256).
pub fn challenge(verifier: &str) -> String {
    base64url(&Sha256::digest(verifier.as_bytes()))
}

/// Base64 for URLs without padding.
fn base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..=chunk.len() {
            out.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
        }
    }
    out
}

enum TokenError {
    /// The authorization server refused (e.g. an expired refresh token).
    Refused(String),
    /// No answer, or one that is not a token.
    Failed(String),
}

impl TokenError {
    fn text(self) -> String {
        match self {
            TokenError::Refused(e) | TokenError::Failed(e) => e,
        }
    }
}

fn tokens(endpoint: &str, form: &[(&str, &str)], fetch: Fetch) -> Result<Tokens, TokenError> {
    let body = url::form_urlencoded::Serializer::new(String::new()).extend_pairs(form).finish();
    let mut request = crate::endpoint::with_content_type(ehttp::Request::post(endpoint, body.into_bytes()), "application/x-www-form-urlencoded");
    request.headers.insert("Accept", "application/json");
    let response = fetch(&request);
    let refused = matches!(&response, Ok(r) if matches!(r.status, 400 | 401));
    crate::decode(response).map_err(|e| {
        let text = tr_fmt!("Cloudflare Access did not issue a token ({})", e);
        if refused { TokenError::Refused(text) } else { TokenError::Failed(text) }
    })
}

/// The port of `127.0.0.1` the browser is sent back to with the code.
pub struct Redirect {
    listener: TcpListener,
    pub uri: String,
}

impl Redirect {
    pub fn new() -> Result<Redirect, String> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| e.to_string())?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        Ok(Redirect { listener, uri: format!("http://127.0.0.1:{port}/callback") })
    }

    /// Waits for the browser and gives the code of its answer; other requests (an
    /// icon) are answered with `404`.
    pub fn wait(&self, state: &str, deadline: Instant, cancelled: &dyn Fn() -> bool) -> Result<String, String> {
        loop {
            match self.listener.accept() {
                Ok((stream, _)) => {
                    if let Some(result) = answer(stream, state) {
                        return result;
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    if cancelled() {
                        return Err(tr("The sign-in was cancelled").to_string());
                    }
                    if Instant::now() > deadline {
                        return Err(tr("The sign-in in the web browser was not finished in time").to_string());
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(e) => return Err(e.to_string()),
            }
        }
    }
}

/// Reads one request of the browser; `None` if it is not the answer of this sign-in
/// (another page cannot end it with a wrong `state`).
fn answer(mut stream: TcpStream, state: &str) -> Option<Result<String, String>> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut head = Vec::new();
    let mut buffer = [0u8; 1024];
    while !head.windows(4).any(|w| w == b"\r\n\r\n") && head.len() < 16 * 1024 {
        match stream.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(n) => head.extend_from_slice(&buffer[..n]),
        }
    }
    let head = String::from_utf8_lossy(&head);
    let target = head.lines().next().and_then(|line| line.split(' ').nth(1)).unwrap_or_default();
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    if path != "/callback" {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return None;
    }
    let result = callback(query, state);
    let foreign = result.is_err() && !belongs(query, state);
    let message = match &result {
        Ok(_) => tr("Signed in with Cloudflare Access. You can close this window and go back to OpenECraft.").to_string(),
        Err(e) => e.clone(),
    };
    let page = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>OpenECraft</title></head><body style=\"font-family:sans-serif;margin:3em\"><p>{}</p></body></html>",
        escape(&message)
    );
    let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{page}", page.len());
    (!foreign).then_some(result)
}

/// The answer (a query) carries the `state` of this sign-in.
fn belongs(query: &str, state: &str) -> bool {
    url::form_urlencoded::parse(query.as_bytes()).any(|(k, v)| k == "state" && v == state)
}

/// The code of the answer of the sign-in page (its query), if it belongs to `state`.
pub fn callback(query: &str, state: &str) -> Result<String, String> {
    let pairs: Vec<(String, String)> = url::form_urlencoded::parse(query.as_bytes()).into_owned().collect();
    let value = |key: &str| pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
    if !belongs(query, state) {
        return Err(tr("The answer does not belong to this sign-in").to_string());
    }
    if let Some(error) = value("error") {
        return Err(tr_fmt!("Cloudflare Access refused the sign-in: {}", value("error_description").unwrap_or(error)));
    }
    value("code").filter(|c| !c.is_empty()).map(str::to_string).ok_or_else(|| tr("The answer of the sign-in has no code").to_string())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests;
