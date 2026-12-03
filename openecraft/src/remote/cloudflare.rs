//! Sign-in with Cloudflare Access to a project server behind it: the sign-in saved by
//! `openecraft_client::access` gives the token of every request (Access lets no other
//! token through); it is renewed before it expires and dropped when Access refuses it.

use super::Remote;
use openecraft_client::access;
use openecraft_client::credentials::SystemCredentialStore;
use openecraft_i18n::{tr, tr_fmt};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Renew this many seconds before the token expires (`access` renews the last minute).
const EARLY: f64 = 90.0;
/// A failed load is tried again after this time.
const RETRY: f64 = 30.0;

enum Event {
    /// The saved token of an address and the seconds it stays valid.
    Loaded(String, Result<Option<(String, u64)>, String>),
    /// The answer of the sign-in with this cancel flag.
    SignedIn(Arc<AtomicBool>, Result<(), String>),
}

#[derive(Default)]
pub struct Cloudflare {
    /// The token of the saved sign-in and the address it belongs to.
    bearer: Option<(String, String)>,
    /// When (time of the window) to read the saved sign-in again: to renew its token,
    /// or after a failure.
    next_load: Option<f64>,
    /// The address the saved sign-in was last read for.
    loaded_for: Option<String>,
    busy: bool,
    /// Set to end the sign-in in the web browser under way.
    signing_in: Option<Arc<AtomicBool>>,
    /// Access asked for a sign-in.
    pub offered: bool,
    /// Projects are listed once the new sign-in is read.
    list_after: bool,
    /// Answers that were challenges of Access (set by the requests): the token of Access
    /// each request was sent with.
    challenged: Arc<Mutex<Vec<Option<String>>>>,
    inbox: Arc<Mutex<Vec<Event>>>,
}

impl Cloudflare {
    /// The token for requests to `url`, if a sign-in with Access is saved for it.
    pub fn bearer_for(&self, url: &str) -> Option<&str> {
        self.bearer.as_ref().filter(|(at, _)| at == url.trim()).map(|(_, token)| token.as_str())
    }

    /// Marks the answers to a request to `url` that are challenges of Access, with the
    /// token the request was sent with.
    pub fn watch(&self, url: &str) -> impl Fn(&openecraft_client::ehttp::Result<openecraft_client::ehttp::Response>) + Send + 'static {
        let challenged = self.challenged.clone();
        let sent_with = self.bearer_for(url).map(str::to_string);
        move |result| {
            if access::is_challenge(result) {
                if let Ok(mut challenged) = challenged.lock() {
                    challenged.push(sent_with.clone());
                }
            }
        }
    }

    /// The saved sign-in is being read; the sign-in in the web browser is not counted,
    /// it can be cancelled.
    pub fn busy(&self) -> bool {
        self.busy
    }

    pub fn signing_in(&self) -> bool {
        self.signing_in.is_some()
    }

    fn push(inbox: &Arc<Mutex<Vec<Event>>>, ctx: &Option<egui::Context>, event: Event) {
        if let Ok(mut inbox) = inbox.lock() {
            inbox.push(event);
        }
        if let Some(ctx) = ctx {
            ctx.request_repaint();
        }
    }
}

impl Remote {
    /// Sign-in with Cloudflare Access is offered for this server (Access asked for it,
    /// or one is saved) and can be kept on this computer.
    pub fn cloudflare_shown(&self) -> bool {
        (self.cloudflare.offered || self.cloudflare.bearer_for(&self.url).is_some()) && SystemCredentialStore::access_available_for(self.url.trim())
    }

    pub fn cloudflare_signed_in(&self) -> bool {
        self.cloudflare.bearer_for(&self.url).is_some()
    }

    /// Signs in with Cloudflare Access in the web browser; the sign-in is saved for this
    /// Windows user and the projects are listed with it.
    pub fn sign_in_cloudflare(&mut self) {
        let url = self.url.trim().to_string();
        let (inbox, ctx) = (self.cloudflare.inbox.clone(), self.ctx.clone());
        let cancel = Arc::new(AtomicBool::new(false));
        self.cloudflare.signing_in = Some(cancel.clone());
        self.status = tr("Sign in with Cloudflare Access in the web browser…").into();
        openecraft_ui::io::background(move || {
            let open = |page: &str| {
                if let Some(ctx) = &ctx {
                    ctx.open_url(egui::OpenUrl::new_tab(page));
                }
            };
            let result = access::sign_in(&url, &SystemCredentialStore, &openecraft_ui::io::fetch_blocking, &open, &|| cancel.load(Ordering::SeqCst));
            Cloudflare::push(&inbox, &ctx, Event::SignedIn(cancel, result));
        });
    }

    /// Ends the wait for the sign-in in the web browser.
    pub fn cancel_cloudflare_sign_in(&mut self) {
        if let Some(cancel) = self.cloudflare.signing_in.take() {
            cancel.store(true, Ordering::SeqCst);
            self.status = tr("The sign-in was cancelled").into();
        }
    }

    /// Removes the saved sign-in with Cloudflare Access of this server.
    pub fn sign_out_cloudflare(&mut self) {
        self.cloudflare.bearer = None;
        self.cloudflare.offered = true;
        let url = self.url.trim().to_string();
        openecraft_ui::io::background(move || {
            if let Err(e) = access::forget(&url, &SystemCredentialStore) {
                log::warn!("{e}");
            }
        });
        self.status = tr("Signed out of Cloudflare Access").into();
    }

    /// Takes the answers of the sign-in, reads the saved sign-in of a new address and
    /// renews its token in time.
    pub(super) fn poll_cloudflare(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let events: Vec<Event> = self.cloudflare.inbox.lock().map(|mut i| std::mem::take(&mut *i)).unwrap_or_default();
        for event in events {
            match event {
                Event::Loaded(url, result) => {
                    self.cloudflare.busy = false;
                    if url != self.url.trim() {
                        continue;
                    }
                    match result {
                        Ok(Some((token, valid))) => {
                            self.cloudflare.bearer = Some((url, token));
                            self.cloudflare.next_load = Some(now + (valid as f64 - EARLY).max(5.0));
                            if std::mem::take(&mut self.cloudflare.list_after) {
                                self.list();
                            }
                        }
                        Ok(None) => self.cloudflare.bearer = None,
                        Err(e) => {
                            self.cloudflare.next_load = Some(now + RETRY);
                            self.status = tr_fmt!("Cloudflare Access: {}", e);
                        }
                    }
                }
                Event::SignedIn(of, result) => {
                    if !self.cloudflare.signing_in.as_ref().is_some_and(|c| Arc::ptr_eq(c, &of)) {
                        // Cancelled: one finished meanwhile is saved, so it is read.
                        if result.is_ok() {
                            self.cloudflare.loaded_for = None;
                        }
                        continue;
                    }
                    self.cloudflare.signing_in = None;
                    match result {
                        Ok(()) => {
                            self.cloudflare.offered = false;
                            self.cloudflare.loaded_for = None;
                            self.cloudflare.list_after = true;
                            self.status = tr("Signed in with Cloudflare Access").into();
                        }
                        Err(e) => self.status = e,
                    }
                }
            }
        }
        let challenged: Vec<Option<String>> = self.cloudflare.challenged.lock().map(|mut c| std::mem::take(&mut *c)).unwrap_or_default();
        if !challenged.is_empty() {
            self.cloudflare.offered = true;
            // Only a refusal of the current token ends the sign-in: a request sent
            // before it was read (or with an older one) proves nothing about it.
            let current = self.cloudflare.bearer.as_ref().map(|(_, token)| token.clone());
            let refused = current.is_some() && challenged.contains(&current);
            if let Some((url, _)) = self.cloudflare.bearer.take_if(|_| refused) {
                if self.cloudflare.next_load.is_some_and(|t| now < t) {
                    // Refused while it should be valid: the sign-in ended at Access.
                    openecraft_ui::io::background(move || {
                        let _ = access::forget(&url, &SystemCredentialStore);
                    });
                } else {
                    // Expired meanwhile: renewed by reading it again.
                    self.cloudflare.loaded_for = None;
                }
            }
            if self.cloudflare.bearer.is_none() && self.cloudflare.loaded_for.is_some() {
                self.status = tr("Cloudflare Access asks for a sign-in: use Sign in with Cloudflare Access").into();
            }
        }
        let url = self.url.trim().to_string();
        if self.cloudflare.bearer.as_ref().is_some_and(|(at, _)| *at != url) {
            self.cloudflare.bearer = None;
            self.cloudflare.offered = false;
        }
        let stale = self.cloudflare.loaded_for.as_deref() != Some(url.as_str());
        let due = self.cloudflare.next_load.is_some_and(|t| now >= t);
        if !self.cloudflare.busy && SystemCredentialStore::access_available_for(&url) && (stale || due) {
            self.cloudflare.busy = true;
            self.cloudflare.loaded_for = Some(url.clone());
            self.cloudflare.next_load = None;
            let (inbox, ctx) = (self.cloudflare.inbox.clone(), self.ctx.clone());
            openecraft_ui::io::background(move || {
                let result = access::bearer_lifetime(&url, &SystemCredentialStore, &openecraft_ui::io::fetch_blocking);
                Cloudflare::push(&inbox, &ctx, Event::Loaded(url, result));
            });
        } else if let Some(t) = self.cloudflare.next_load.filter(|t| *t > now) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(t - now));
        }
    }
}

#[cfg(test)]
mod tests;
