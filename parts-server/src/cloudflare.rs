//! Users of Cloudflare Access: `openecraft_auth::cloudflare::check_token` checks the
//! token of Access of every request and passes its user on; [`user`] gives the account
//! of that user, created at the first request like the accounts of directory users and
//! with the groups of the token.

use crate::auth::Account;
use crate::routes::AppState;
use openecraft_auth::cloudflare::AccessUser;
use openecraft_parts::portal::User;

/// The account of the user of Access, created or given the groups of the token and
/// the time of a newer sign-in; `None` if a local or directory account has the name.
pub fn user(state: &AppState, access_user: &AccessUser) -> Option<User> {
    let identity = &access_user.identity;
    let mut store = crate::routes::store(state);
    let stored = store.account(&identity.name).cloned();
    let new = stored.is_none();
    let mut account = match stored {
        Some(a) if a.user.provider.eq_ignore_ascii_case(&identity.provider) => a,
        Some(_) => {
            log::warn!("Cloudflare Access user '{}' has the name of another account", identity.name);
            return None;
        }
        None => Account { user: User { name: identity.name.clone(), provider: identity.provider.clone(), ..Default::default() }, ..Default::default() },
    };
    let newer = access_user.signed_in > account.access_signed_in;
    if new || newer || account.user.groups != identity.groups {
        account.user.groups = identity.groups.clone();
        account.access_signed_in = account.access_signed_in.max(access_user.signed_in);
        if let Err(e) = store.put_account(account.clone()) {
            log::error!("cannot store the account of {}: {e}", identity.name);
        } else if new {
            log::info!("{} signed in with Cloudflare Access", identity.name);
        }
    }
    Some(account.user)
}

#[cfg(test)]
mod tests;
