use super::*;
use openecraft_client::ehttp;

/// No sign-in is saved for this address on any computer.
const URL: &str = "https://access.invalid/projects";

fn response(status: u16, challenge: bool) -> ehttp::Result<ehttp::Response> {
    let mut headers = ehttp::Headers::default();
    if challenge {
        headers.insert("WWW-Authenticate", "Bearer realm=\"OAuth\"");
    }
    Ok(ehttp::Response { url: String::new(), ok: status < 300, status, status_text: String::new(), headers, bytes: Vec::new() })
}

fn signed_in(next_load: f64) -> Remote {
    let mut remote = Remote { url: URL.into(), token: "server-session".into(), ..Default::default() };
    remote.cloudflare.bearer = Some((URL.into(), "oauth:1".into()));
    remote.cloudflare.loaded_for = Some(URL.into());
    remote.cloudflare.next_load = Some(next_load);
    remote
}

#[test]
fn the_token_of_access_is_sent_only_to_its_server() {
    let mut remote = signed_in(1e9);
    assert_eq!(remote.endpoint().token, "oauth:1", "Access lets no other token through");
    assert!(remote.cloudflare_signed_in());
    remote.url = "http://lan:8091".into();
    assert_eq!(remote.endpoint().token, "server-session", "on the local network the server's own sign-in");
    remote.poll_cloudflare(&egui::Context::default());
    assert!(remote.cloudflare.bearer.is_none() && !remote.cloudflare_shown());
}

#[test]
fn only_challenges_of_access_count() {
    let remote = Remote::default();
    let watch = remote.cloudflare.watch(URL);
    watch(&response(401, false));
    assert!(remote.cloudflare.challenged.lock().unwrap().is_empty(), "the server's own 401");
    watch(&response(401, true));
    assert_eq!(*remote.cloudflare.challenged.lock().unwrap(), vec![None], "sent without a token of Access");
}

#[test]
fn a_refused_valid_token_ends_the_sign_in_and_offers_a_new_one() {
    let mut remote = signed_in(1e9);
    remote.cloudflare.watch(URL)(&response(401, true));
    remote.poll_cloudflare(&egui::Context::default());
    assert!(remote.cloudflare.bearer.is_none());
    assert!(remote.cloudflare.offered);
    assert_eq!(remote.endpoint().token, "server-session");
    assert!(remote.status.contains("Sign in with Cloudflare Access"), "{}", remote.status);
}

#[test]
fn an_expired_token_is_read_again_to_renew_it() {
    let mut remote = signed_in(0.0);
    remote.cloudflare.watch(URL)(&response(401, true));
    remote.poll_cloudflare(&egui::Context::default());
    assert!(remote.cloudflare.bearer.is_none());
    if SystemCredentialStore::access_available_for(URL) {
        assert!(remote.cloudflare.busy() && remote.cloudflare.loaded_for.as_deref() == Some(URL), "the saved sign-in is read again");
    }
}

#[test]
fn a_renewed_token_replaces_the_old_one_and_a_new_sign_in_lists_the_projects() {
    let mut remote = signed_in(1e9);
    remote.cloudflare.busy = true;
    remote.cloudflare.list_after = true;
    Cloudflare::push(&remote.cloudflare.inbox, &None, Event::Loaded(URL.into(), Ok(Some(("oauth:2".into(), 900)))));
    remote.poll_cloudflare(&egui::Context::default());
    assert_eq!(remote.endpoint().token, "oauth:2");
    assert!(remote.cloudflare.next_load.is_some_and(|t| t > 800.0), "renewed before it expires");
    assert!(!remote.cloudflare.list_after, "the projects are listed");
    Cloudflare::push(&remote.cloudflare.inbox, &None, Event::Loaded("https://other.invalid".into(), Ok(None)));
    remote.poll_cloudflare(&egui::Context::default());
    assert_eq!(remote.endpoint().token, "oauth:2", "an answer for another address changes nothing");
}

#[test]
fn a_late_challenge_of_a_request_sent_before_the_sign_in_was_read_keeps_it() {
    let mut remote = Remote { url: URL.into(), ..Default::default() };
    // File › Start lists the projects before the saved sign-in is read.
    let watch = remote.cloudflare.watch(URL);
    remote.cloudflare.bearer = Some((URL.into(), "oauth:1".into()));
    remote.cloudflare.loaded_for = Some(URL.into());
    remote.cloudflare.next_load = Some(1e9);
    watch(&response(401, true));
    remote.poll_cloudflare(&egui::Context::default());
    assert_eq!(remote.endpoint().token, "oauth:1", "the saved sign-in stays");
    assert!(remote.cloudflare.offered);
    assert!(!remote.status.contains("Sign in with Cloudflare Access"), "{}", remote.status);
    // A challenge of an older token proves nothing about the current one either.
    let older = remote.cloudflare.watch(URL);
    remote.cloudflare.bearer = Some((URL.into(), "oauth:2".into()));
    older(&response(401, true));
    remote.poll_cloudflare(&egui::Context::default());
    assert_eq!(remote.endpoint().token, "oauth:2");
}

#[test]
fn the_sign_in_in_the_web_browser_can_be_cancelled_and_does_not_block_the_pane() {
    let mut remote = Remote { url: URL.into(), ..Default::default() };
    let cancel = Arc::new(AtomicBool::new(false));
    remote.cloudflare.signing_in = Some(cancel.clone());
    assert!(!remote.busy(), "the pane stays usable while the browser is open");
    assert!(remote.cloudflare.signing_in());
    remote.cancel_cloudflare_sign_in();
    assert!(cancel.load(Ordering::SeqCst), "the wait for the browser ends");
    assert!(!remote.cloudflare.signing_in());
    // The answer of the cancelled sign-in changes nothing.
    Cloudflare::push(&remote.cloudflare.inbox, &None, Event::SignedIn(cancel, Err("The sign-in was cancelled".into())));
    remote.status = "Connecting…".into();
    remote.poll_cloudflare(&egui::Context::default());
    assert_eq!(remote.status, "Connecting…");
}
