//! Sends the requests of the background clients. A web page sets how its requests are
//! prepared ([`set_prepare`]): the browser sends no cookies unless asked, and the
//! sign-in of Cloudflare Access in front of the page's own servers is a cookie.

use std::sync::OnceLock;

static PREPARE: OnceLock<fn(&mut ehttp::Request)> = OnceLock::new();

/// Sets how every request is prepared before it is sent (once, at the start).
pub fn set_prepare(prepare: fn(&mut ehttp::Request)) {
    let _ = PREPARE.set(prepare);
}

/// The request as it is sent.
pub fn prepared(mut request: ehttp::Request) -> ehttp::Request {
    if let Some(prepare) = PREPARE.get() {
        prepare(&mut request);
    }
    request
}

/// Sends a request in the background (`ehttp::fetch`), prepared.
pub fn fetch(request: ehttp::Request, on_done: impl 'static + Send + FnOnce(ehttp::Result<ehttp::Response>)) {
    ehttp::fetch(prepared(request), on_done);
}

#[cfg(test)]
mod tests;
