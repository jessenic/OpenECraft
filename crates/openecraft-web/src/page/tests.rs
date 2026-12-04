use super::*;
use openecraft_parts::portal::PartsRight;

#[test]
fn the_shared_scripts_use_known_texts_only() {
    let missing = unknown_texts(&[COMMON_SCRIPT, ACCESS_SCRIPT], TEXTS);
    assert!(missing.is_empty(), "texts of the shared scripts missing in TEXTS: {missing:?}");
    // Labels the scripts translate by name.
    for label in ["Identifier", "Name", "Type", "Address", "Encryption", "Service account", "Password", "Search base", "Groups", "Test", "Timeout (s)"] {
        assert!(TEXTS.contains(&label), "{label}");
    }
}

#[test]
fn the_shared_script_shows_every_field_of_the_legal_notice() {
    for (name, _) in openecraft_parts::legal::FIELDS {
        assert!(COMMON_SCRIPT.contains(&format!("\"{name}\")")), "common.js does not show {name}");
    }
    for label in ["Represented by", "Email", "Phone", "Register entry", "VAT ID", "Responsible for the content"] {
        assert!(TEXTS.contains(&label) && COMMON_SCRIPT.contains(&format!("row(\"{label}\"")), "{label}");
    }
    // The pages route by the fragment of the address: the notices open by buttons.
    assert!(!COMMON_SCRIPT.contains("href=\"#"));
}

#[test]
fn unknown_texts_are_found_once() {
    let page = r#"<b data-t="Known">x</b> t("New") tf("New") tp("Other {}") at("not a text")"#;
    assert_eq!(unknown_texts(&[page], &["Known"]), ["New", "Other {}"]);
}

#[test]
fn texts_hold_the_page_the_rights_and_the_roles() {
    let title = |name: &str| if name == "admin" { "Administrator" } else { "Reader" };
    let mut de = WebTexts::new::<PartsRight>(Lang::De, ["Favorites"], title);
    de.key("role", "Admin", "Administrator");
    assert_eq!(de.lang, "de");
    assert_eq!(de.texts["Favorites"], translate("Favorites", Lang::De));
    assert_eq!(de.texts["Sign in"], translate("Sign in", Lang::De));
    assert_eq!(de.keys["role:Admin"], translate("Administrator", Lang::De));
    assert_eq!(de.languages.len(), Lang::ALL.len());
    assert_eq!(de.rights.len(), PartsRight::ALL.len());
    assert_eq!(de.roles.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), PartsRight::ROLES);
    assert_eq!(de.roles[0].rights, ["read"]);
    assert_eq!(de.roles.last().unwrap().title, translate("Administrator", Lang::De));
}

#[test]
fn a_sign_in_in_front_of_the_server_is_taken_over_and_not_kept() {
    // Cloudflare Access signs the user in before the page loads: the server names the
    // user in /info, the page shows it instead of its sign-in form, and signing out ends
    // the sign-in of Access.
    assert!(COMMON_SCRIPT.contains("else if (info.user) session = { user: info.user, access: info.access, kind: \"proxy\" };"));
    assert!(COMMON_SCRIPT.contains("session.kind !== \"proxy\" ? session : null"));
    assert!(COMMON_SCRIPT.contains("location.href = \"/cdn-cgi/access/logout\""));
}

#[test]
fn files_are_named_by_the_hash_of_their_content() {
    assert_eq!(version("a"), version("a"));
    assert_ne!(version("a"), version("b"));
    assert_eq!(version("a").len(), 12);
    let page = versioned(r#"<link href="web.css"><img src="logo.svg"><script src="own.js"></script><script src="other.js"></script>"#, &[("own.js", "x")]);
    assert!(page.contains(&format!(r#"href="web.css?v={}""#, version(STYLE))));
    assert!(page.contains(&format!(r#"src="logo.svg?v={}""#, version(LOGO))));
    assert!(page.contains(&format!(r#"src="own.js?v={}""#, version("x"))));
    // A file the page does not name stays as it is.
    assert!(page.contains(r#"src="other.js""#));
}

#[test]
fn only_a_file_asked_for_by_version_is_kept() {
    let v = version(COMMON_SCRIPT);
    let cache = |uri: &str| file_cache(&uri.parse().unwrap(), COMMON_SCRIPT);
    assert_eq!(cache(&format!("/common.js?v={v}")), IMMUTABLE);
    assert_eq!(cache(&format!("/common.js?lang=de&v={v}")), IMMUTABLE);
    assert_eq!(cache("/common.js"), NO_CACHE);
    assert_eq!(cache("/common.js?x=1"), NO_CACHE);
    // The version of the next release, asked for before it runs, must not pin this
    // content under its address in a cache in front.
    assert_eq!(cache("/common.js?v=0123456789ab"), NO_CACHE);
    assert_eq!(cache(&format!("/common.js?v={v}x")), NO_CACHE);
}
