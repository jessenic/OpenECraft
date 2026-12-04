use super::*;
use crate::ribbon::Page;

fn app() -> (App, egui::Context) {
    let ctx = egui::Context::default();
    let app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
    (app, ctx)
}

#[test]
fn every_start_shows_file_start_without_a_project() {
    let (app, _) = app();
    assert_eq!(app.shell.startup, crate::startup::Startup::ProjectManager);
    let app = app.start(false, false, None);
    assert!(app.closed, "the project of the last session is not opened");
    assert_eq!(app.backstage_page(), Some(Page::Start));
    assert!(!app.cmd_enabled(Cmd::Save));
    assert!(app.cmd_enabled(Cmd::OpenDemo));
}

#[test]
fn unsaved_work_of_the_last_session_stays_behind_file_start() {
    let (mut app, _) = app();
    app.session.mark_unsaved();
    let app = app.start(false, false, None);
    assert!(!app.closed, "the unsaved project stays open");
    assert_eq!(app.backstage_page(), Some(Page::Start));
}

#[test]
fn changes_discarded_at_close_do_not_come_back_behind_file_start() {
    // Closed with "Discard changes": the autosaved project is still unsaved.
    let (mut last, _) = app();
    last.session.mark_unsaved();
    last.shell.discarded = true;
    let stored: ShellState = serde_json::from_str(&serde_json::to_string(&last.shell).unwrap()).unwrap();
    assert!(stored.discarded, "stored with the shell");
    let started = last.start(false, false, None);
    assert!(started.closed, "the discarded project is not opened");
    assert!(!started.session.dirty());
    assert_eq!(started.backstage_page(), Some(Page::Start));
    assert!(!started.shell.discarded, "only the next start passes over the discarded changes");
    // Settings › On startup › Project server: no project of the last session either.
    let (mut server, _) = app();
    server.shell.startup = crate::startup::Startup::ProjectServer;
    server.session.mark_unsaved();
    server.shell.discarded = true;
    let started = server.start(false, false, None);
    assert!(!started.session.dirty(), "an empty project instead of the discarded one");
}

#[test]
fn reopen_last_project_keeps_the_project() {
    let (mut app, _) = app();
    app.shell.startup = crate::startup::Startup::ReopenLast;
    let app = app.start(false, false, None);
    assert!(!app.closed);
    assert_eq!(app.backstage_page(), None);
}

#[test]
fn opening_a_project_leaves_file_start() {
    let (app, ctx) = app();
    let mut app = app.start(false, false, None);
    app.run(&ctx, Cmd::OpenDemo);
    assert!(!app.closed);
    assert_eq!(app.backstage_page(), None, "the pages of the demo are shown");
    app.run(&ctx, Cmd::StartPage);
    assert_eq!(app.backstage_page(), Some(Page::Start), "Help › Start page opens File › Start");
}

#[test]
fn without_a_project_its_free_panes_open_as_windows() {
    let (app, ctx) = app();
    let mut app = app.start(false, false, None);
    // Docked in the workspace: the dock is not drawn while no project is open.
    crate::dock::show(&mut app.dock, Pane::Tool(ToolPane::Parts));
    for (cmd, pane) in [
        (Cmd::PartsManagement, ToolPane::Parts),
        (Cmd::DataPortal, ToolPane::DataPortal),
        (Cmd::ManagePlugins, ToolPane::Plugins),
        (Cmd::ProjectManagement, ToolPane::Projects),
        (Cmd::ProjectServer, ToolPane::ProjectServer),
        (Cmd::Vault, ToolPane::Vault),
        (Cmd::Help, ToolPane::Help),
    ] {
        assert!(app.cmd_enabled(cmd), "{cmd:?}");
        app.run(&ctx, cmd);
        assert!(app.floating.contains(&Pane::Tool(pane)), "{cmd:?} opens a window over File › Start");
    }
    // A frame keeps them: they float although Parts is docked.
    ctx.run_ui(egui::RawInput::default(), |ui| app.floating_panes(ui.ctx())).drop_without_applying_deltas();
    assert!(app.floating.contains(&Pane::Tool(ToolPane::Parts)));
    // The panes of the project wait for one.
    app.show_pane(Pane::Tool(ToolPane::Reports));
    assert!(!app.floating.contains(&Pane::Tool(ToolPane::Reports)));
    // With a project the docked pane is shown in the dock again.
    app.run(&ctx, Cmd::NewProject);
    ctx.run_ui(egui::RawInput::default(), |ui| app.floating_panes(ui.ctx())).drop_without_applying_deltas();
    assert!(!app.floating.contains(&Pane::Tool(ToolPane::Parts)));
    assert!(app.floating.contains(&Pane::Tool(ToolPane::Help)));
}
