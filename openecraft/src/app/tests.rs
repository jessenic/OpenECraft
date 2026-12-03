use super::*;

#[test]
fn tablet_mode_of_a_wiring_start_is_not_stored() {
    let mut shell = ShellState { tablet_once: true, ..Default::default() };
    assert!(shell.tablet());
    let stored: ShellState = serde_json::from_str(&serde_json::to_string(&shell).unwrap()).unwrap();
    assert!(!stored.tablet(), "the next normal start has no tablet mode");
    // Switching it off ends it for the session too; switching it on is stored.
    shell.set_tablet(false);
    assert!(!shell.tablet());
    shell.set_tablet(true);
    let stored: ShellState = serde_json::from_str(&serde_json::to_string(&shell).unwrap()).unwrap();
    assert!(stored.tablet());
}

#[test]
fn a_closed_project_is_stored_with_the_shell() {
    let shell = ShellState { closed: true, ..Default::default() };
    let stored: ShellState = serde_json::from_str(&serde_json::to_string(&shell).unwrap()).unwrap();
    assert!(stored.closed);
    let old: ShellState = serde_json::from_str("{}").unwrap();
    assert!(!old.closed, "stores written before have a project open");
}

#[test]
fn the_unsaved_state_is_stored_with_the_shell() {
    let shell = ShellState { dirty: true, ..Default::default() };
    let stored: ShellState = serde_json::from_str(&serde_json::to_string(&shell).unwrap()).unwrap();
    assert!(stored.dirty);
    let old: ShellState = serde_json::from_str("{}").unwrap();
    assert!(!old.dirty, "stores written before have no flag");
}

#[test]
fn the_schematic_crosshair_setting_is_stored_with_the_shell() {
    let shell = ShellState { full_crosshair: true, ..Default::default() };
    let stored: ShellState = serde_json::from_str(&serde_json::to_string(&shell).unwrap()).unwrap();
    assert!(stored.full_crosshair);
    let old: ShellState = serde_json::from_str("{}").unwrap();
    assert!(!old.full_crosshair, "stores written before use the short crosshair");
}

#[test]
fn catalog_logos_are_shown_unless_switched_off() {
    let shell = ShellState { catalog_logos: false, ..Default::default() };
    let stored: ShellState = serde_json::from_str(&serde_json::to_string(&shell).unwrap()).unwrap();
    assert!(!stored.catalog_logos);
    let old: ShellState = serde_json::from_str("{}").unwrap();
    assert!(old.catalog_logos, "stores written before show the logos");
}

#[test]
fn the_discord_button_is_shown_until_hidden() {
    let shell = ShellState { discord_button: false, ..Default::default() };
    let stored: ShellState = serde_json::from_str(&serde_json::to_string(&shell).unwrap()).unwrap();
    assert!(!stored.discord_button);
    let old: ShellState = serde_json::from_str("{}").unwrap();
    assert!(old.discord_button, "stores written before show the button");
}

#[test]
fn wheel_source_policy_is_stored_with_the_shell() {
    let shell = ShellState {
        nav: openecraft_ui::nav::Settings {
            wheel_source_policy: openecraft_ui::nav::WheelSourcePolicy::AssumeWindowsTrackpad,
            ..Default::default()
        },
        ..Default::default()
    };
    let stored = serde_json::to_value(&shell).unwrap();
    let restored: ShellState = serde_json::from_value(stored.clone()).unwrap();
    assert_eq!(
        restored.nav.wheel_source_policy,
        openecraft_ui::nav::WheelSourcePolicy::AssumeWindowsTrackpad
    );

    let mut old_value = serde_json::to_value(ShellState {
        nav: openecraft_ui::nav::Settings {
            wheel_source_policy: openecraft_ui::nav::WheelSourcePolicy::Strict,
            ..Default::default()
        },
        ..Default::default()
    })
    .unwrap();
    old_value
        .as_object_mut()
        .unwrap()
        .remove("wheel_source_policy_migrated");
    let mut old: ShellState = serde_json::from_value(old_value).unwrap();
    old.migrate_wheel_source_policy();
    assert_eq!(
        old.nav.wheel_source_policy,
        openecraft_ui::nav::WheelSourcePolicy::AssumeWindowsTrackpad,
        "previously saved default settings pan on unknown-source input"
    );

    let mut customized = ShellState {
        wheel_source_policy_migrated: true,
        nav: openecraft_ui::nav::Settings {
            wheel_source_policy: openecraft_ui::nav::WheelSourcePolicy::Strict,
            ..Default::default()
        },
        ..Default::default()
    };
    customized.migrate_wheel_source_policy();
    assert_eq!(
        customized.nav.wheel_source_policy,
        openecraft_ui::nav::WheelSourcePolicy::Strict,
        "an explicit user choice is preserved"
    );
}

#[test]
fn the_startup_setting_is_stored_with_the_shell() {
    use crate::startup::{ServerProject, Startup, Target};
    let startup = Startup::Project(Target::Server(ServerProject { url: "http://srv:8091".into(), name: "plant".into() }));
    let shell = ShellState { startup: startup.clone(), ..Default::default() };
    let stored: ShellState = serde_json::from_str(&serde_json::to_string(&shell).unwrap()).unwrap();
    assert_eq!(stored.startup, startup);
    let old: ShellState = serde_json::from_str("{}").unwrap();
    assert_eq!(old.startup, Startup::ProjectManager, "the editor starts on File › Start");
}

#[test]
fn the_former_default_of_reopening_the_last_project_becomes_the_start_page() {
    use crate::startup::Startup;
    // Stored by an earlier version, which reopened the last project by default.
    let mut old: ShellState = serde_json::from_str(r#"{"startup":"ReopenLast"}"#).unwrap();
    old.migrate_startup();
    assert_eq!(old.startup, Startup::ProjectManager);
    // Chosen again in Settings › On startup: it stays.
    let mut chosen: ShellState = serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
    chosen.startup = Startup::ReopenLast;
    chosen.migrate_startup();
    assert_eq!(chosen.startup, Startup::ReopenLast);
    let mut other: ShellState = serde_json::from_str(r#"{"startup":"ProjectServer"}"#).unwrap();
    other.migrate_startup();
    assert_eq!(other.startup, Startup::ProjectServer);
}

#[test]
fn counts_of_one_use_their_own_sentence() {
    openecraft_i18n::with_lang(openecraft_i18n::Lang::En, || {
        assert_eq!(errors_warnings(1, 1), "1 error, 1 warning");
        assert_eq!(errors_warnings(1, 3), "1 error, 3 warnings");
        assert_eq!(errors_warnings(2, 1), "2 errors, 1 warning");
        assert_eq!(errors_warnings(0, 0), "0 errors, 0 warnings");
        assert_eq!(counted(1, "1 note", "x".into()), "1 note");
        assert_eq!(counted(4, "1 note", "4 notes".into()), "4 notes");
    });
}

#[test]
fn updates_switched_off_before_stay_off() {
    let mut old: ShellState = serde_json::from_str(r#"{"update_check":false}"#).unwrap();
    old.migrate_update_check();
    assert_eq!(old.updates, crate::updater::Policy::Off);
    let mut new: ShellState = serde_json::from_str("{}").unwrap();
    new.migrate_update_check();
    assert_eq!(new.updates, crate::updater::Policy::Automatic, "stores written before install as before");
    let shell = ShellState { updates: crate::updater::Policy::Ask, skipped_version: "0.2.0".into(), ..Default::default() };
    let stored: ShellState = serde_json::from_str(&serde_json::to_string(&shell).unwrap()).unwrap();
    assert_eq!(stored.updates, crate::updater::Policy::Ask);
    assert_eq!(stored.skipped_version, "0.2.0");
}

#[test]
fn a_web_editor_starts_with_the_servers_of_its_operator_unless_the_user_chose_others() {
    let default = "http://127.0.0.1:8091";
    let site = || Some("/projects".to_string());
    assert_eq!(site_or_stored(site(), None, default).as_deref(), Some("/projects"));
    assert_eq!(site_or_stored(site(), Some(default.into()), default).as_deref(), Some("/projects"), "a default saved before the operator set one");
    assert_eq!(site_or_stored(site(), Some("https://other.example".into()), default).as_deref(), Some("https://other.example"), "the user's choice");
    assert_eq!(site_or_stored(None, Some(default.into()), default).as_deref(), Some(default), "without a site setting nothing changes");
    assert_eq!(site_or_stored(None, None, default), None);
}
