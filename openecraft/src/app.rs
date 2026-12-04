//! Main application window: the ribbon with the quick access row and the backstage,
//! the docked panes (page, navigators, Insert center, properties, panel layout, wiring
//! assistant, tools), the status bar and the dialogs.

use openecraft_i18n::{tr, tr_fmt};
use crate::commands::Cmd;
use crate::editor::{symbol_icon, Editor, Tool};
use crate::session::Session;
use crate::stored;
use crate::workspaces::Workspace;
use openecraft_core::index::Index;
use crate::io::{self, FileIo, Loaded, Purpose, PROJECT_EXT};
use openecraft_core::parts::{self, PartsDb};
use crate::panel_ui::{NcFormat, PanelUi};
use crate::mounting_ui::MountingUi;
use crate::wiring_ui::WiringUi;
use crate::parts_ui::{PartsAction, PartsUi};
use openecraft_core::model::*;
use openecraft_core::netlist::{pin_designation, PinRef};
use openecraft_core::ops;
use openecraft_core::analysis::Analysis;
use openecraft_core::issue::Severity;
use openecraft_core::structure::{self, Aspect, Dt};
use openecraft_core::symbols::Func;
use openecraft_core::{potentials, properties, sample, translation, wirenum};
use openecraft_ui::icons::{self, Icon};
use openecraft_ui::logos;
use egui::{Key, RichText};
use openecraft_api::params::{text, Args};
use openecraft_client::PortalKind;
use serde_json::Map;
use std::collections::HashMap;

mod arrange_ui;
mod assistant_ui;
mod backstage;
mod cables_ui;
mod cable_rename;
mod bug_report_ui;
mod parts_import_ui;
mod check_ui;
mod command_search;
mod commands_ui;
mod cross_select_ui;
mod dialog;
mod dock_ui;
mod pane_windows_ui;
mod files;
mod find_ui;
mod help_pane;
mod insert_center_ui;
mod layout_panes;
mod navigator;
mod numbering_ui;
mod properties_panel;
mod ribbon_ui;
mod settings_ui;
mod start_page;
mod status_bar;
mod windows;
mod xref_ui;
mod wires_ui;
mod compare_ui;
mod engineering;
mod field_ui;
mod form_layout_ui;
mod forms_ui;
mod buildings_ui;
mod floor_plan_ui;
mod installation_ui;
mod harness_ui;
mod integration_ui;
mod languages_ui;
mod config_ui;
mod templates_ui;
mod wizard_ui;
mod drawing_ui;
mod electrical_ui;
mod inspection_ui;
mod plc_ui;
mod plugins_ui;
mod plugs_ui;
mod tables_ui;
mod pages_ui;
mod page_dnd;
mod part_drop;
mod sections_ui;
mod potentials_ui;
mod projects_ui;
mod properties_ui;
mod structure_ui;
mod preplanning_ui;
mod workspaces_ui;
mod window_frame_ui;
mod process_ui;
mod simulation_ui;
mod singleline_ui;
mod remote_ui;
mod requests_ui;
mod review_ui;
mod revisions_ui;
mod report_blocks_ui;
mod report_page_ui;
mod symbol_editor;
mod update_ui;
mod vault_ui;
mod whats_new;

use crate::dock::{LeftTab, Pane, ToolPane};

/// Storage keys of the shell.
const RECENT_KEY: &str = "recent_projects";
/// The files of the open split project as they were read (`Session::tracked`).
const TRACKED_KEY: &str = "split_project_files";
const UI_KEY: &str = "shell";
/// The server project of the last session (open or as a local copy).
const SERVER_PROJECT_KEY: &str = "project_server_project";

/// What the shell remembers besides the panes: ribbon state, scale, first start.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct ShellState {
    ribbon_minimized: bool,
    ui_scale: f32,
    tablet: bool,
    /// Tablet mode for this session only (`--wiring`, `#wiring`), not stored.
    #[serde(skip)]
    tablet_once: bool,
    /// The project had unsaved changes when the app was closed.
    dirty: bool,
    /// No project was open (File › Close project) when the app was closed.
    closed: bool,
    /// The unsaved changes were discarded when the app was closed: the autosaved
    /// project is not kept open behind File › Start at the next start.
    discarded: bool,
    /// The editor was started once.
    started: bool,
    workspace: String,
    /// Arrangements of the workspaces not shown (key → dock JSON).
    docks: Vec<(String, String)>,
    /// Panes the user floated or docked against their default (current workspace).
    placement: crate::dock::Placement,
    /// Placement and floating panes of the other workspaces.
    sides: crate::dock::Sides,
    /// Windows of their own with panes (current workspace).
    windows: crate::pane_windows::PaneWindows,
    /// The wiring and mounting assistants hide the details of the current step.
    workbench_details_hidden: bool,
    /// Opacity of the walls in front in the 3D view of the panel layout, 0 … 1.
    wall_opacity: f32,
    /// Opening angle of the door and orbit direction of the 3D view.
    view_3d: crate::panel_ui::Prefs3d,
    /// The title bar shows the frame time and the frames per second.
    frame_stats: bool,
    /// How cross references of new projects name the target page.
    xref_page: openecraft_core::model::XrefPage,
    /// Extend the schematic placement crosshair to the edges of the canvas.
    full_crosshair: bool,
    /// Cross-select mode: the schematic and the panel layout select the same.
    cross_select: bool,
    /// A double-click on a device, a cable or a wire shows it in the other view (the
    /// panel layout or the schematic) instead of opening its properties.
    double_click_other: bool,
    /// The 3D view of the panel layout is drawn by the graphics card.
    gpu_3d: bool,
    /// The data portal shows the logos of the parts server's catalogs.
    catalog_logos: bool,
    /// Look for a new release when the editor starts: what was stored before
    /// `updates`, kept in step with it for older versions (`migrate_update_check`).
    update_check: bool,
    /// What the editor does about new releases (Settings › Updates).
    updates: crate::updater::Policy,
    /// The release the user skipped: a check at start passes it over.
    skipped_version: String,
    /// The title bar shows the button of the Discord server.
    discord_button: bool,
    /// The main window keeps the title bar of the system instead of the app's
    /// (`window_frame_ui`): some graphics drivers draw a window without it shifted
    /// against the mouse pointer.
    system_title_bar: bool,
    /// What the wheel, trackpads and touch screens do in the views.
    nav: openecraft_ui::nav::Settings,
    /// Whether the unknown wheel-source default has been migrated.
    wheel_source_policy_migrated: bool,
    /// What the editor opens when it starts.
    startup: crate::startup::Startup,
    /// Reopen last project, the default of earlier versions, became File › Start.
    startup_migrated: bool,
    /// The version that was started last (What's new shows what came since).
    seen_version: String,
    /// Automatic saving of shared projects to the project server.
    server_autosave: crate::server_save::Settings,
}

impl Default for ShellState {
    fn default() -> Self {
        ShellState {
            ribbon_minimized: false,
            ui_scale: 1.0,
            tablet: false,
            tablet_once: false,
            dirty: false,
            closed: false,
            discarded: false,
            started: false,
            workspace: "schematic".into(),
            docks: Vec::new(),
            placement: crate::dock::Placement::default(),
            sides: crate::dock::Sides::default(),
            windows: crate::pane_windows::PaneWindows::default(),
            workbench_details_hidden: false,
            wall_opacity: crate::panel_ui::WALL_OPACITY,
            view_3d: crate::panel_ui::Prefs3d::default(),
            frame_stats: false,
            xref_page: openecraft_core::model::XrefPage::Full,
            full_crosshair: false,
            cross_select: false,
            double_click_other: false,
            gpu_3d: true,
            catalog_logos: true,
            update_check: true,
            updates: crate::updater::Policy::default(),
            skipped_version: String::new(),
            discord_button: true,
            system_title_bar: false,
            nav: openecraft_ui::nav::Settings::default(),
            wheel_source_policy_migrated: false,
            startup: crate::startup::Startup::default(),
            startup_migrated: false,
            seen_version: String::new(),
            server_autosave: crate::server_save::Settings::default(),
        }
    }
}

impl ShellState {
    /// The check at start switched off before the policies of updates: off it stays.
    fn migrate_update_check(&mut self) {
        if !self.update_check {
            self.updates = crate::updater::Policy::Off;
        }
    }

    /// Earlier versions reopened the last project by default and stored that choice:
    /// the editor starts on File › Start now (Settings › On startup brings it back).
    fn migrate_startup(&mut self) {
        if !self.startup_migrated {
            if self.startup == crate::startup::Startup::ReopenLast {
                self.startup = crate::startup::Startup::ProjectManager;
            }
            self.startup_migrated = true;
        }
    }

    fn migrate_wheel_source_policy(&mut self) {
        if !self.wheel_source_policy_migrated {
            self.nav.wheel_source_policy =
                openecraft_ui::nav::WheelSourcePolicy::AssumeWindowsTrackpad;
            self.wheel_source_policy_migrated = true;
        }
    }

    /// The touch sizes are shown: chosen in the settings or for this session.
    fn tablet(&self) -> bool {
        self.tablet || self.tablet_once
    }

    /// Switching tablet mode off also ends the one of this session.
    fn set_tablet(&mut self, on: bool) {
        self.tablet = on;
        if !on {
            self.tablet_once = false;
        }
    }
}

/// What a docked pane asked for while the panes were drawn (`App::in_dock`).
#[derive(Clone, Debug, PartialEq)]
enum Deferred {
    Cmd(Cmd),
    /// A device shown in the panel layout (`true`: in the 3D view).
    Focus(String, bool),
    /// A page shown (and an item on it selected).
    Goto(usize, u64),
    /// A page shown with items on it selected (the first one shown).
    Select(usize, Vec<u64>),
    Show(Pane),
    /// A pane opened in a window of its own.
    Window(Pane),
    Workspace(Workspace),
}

/// An action that replaces the project or ends the app: with unsaved changes it waits
/// for the answer of the discard dialog (`App::request_replace`).
#[derive(Clone, Debug)]
enum Replace {
    /// A command that replaces the project (New, Open, demo, example, template file).
    Cmd(Cmd),
    /// A project at hand (built-in template, project database).
    Project(Box<Project>, Option<String>),
    /// A project file to load (recent list, file given at the start).
    Path(String),
    /// A project of the project server.
    Shared(String),
    /// The copy of a project of the project server (`Remote::draft`), created and opened.
    Copy,
    /// A project file of the vault.
    Vault(Box<openecraft_client::vault::FileVersion>),
    /// The window closes; with `restart` the editor starts again, updated.
    Close { restart: bool },
}

/// A message of the status bar and of the message history.
#[derive(Clone, Debug, Default)]
struct Message {
    text: String,
    /// Technical detail (shown on hover).
    detail: String,
    level: crate::style::Level,
}

/// The file of another program that is imported: what was chosen for the parameters
/// of its importer so far and what the importer says about the file.
struct ImportForm {
    importer: openecraft_api::Importer,
    name: String,
    bytes: Vec<u8>,
    texts: Vec<String>,
    notes: Vec<String>,
}

pub struct App {
    /// The open project with its history, analysis and saved state.
    session: Session,
    /// The files of the split project that was just read, until it becomes the open
    /// project (`replace_project`).
    opened: Option<openecraft_core::storage::folder::Tracked>,
    editor: Editor,
    io: FileIo,
    /// Arrangement of the panes of the current workspace.
    dock: egui_tiles::Tree<Pane>,
    /// Arrangements of the other workspaces.
    docks: HashMap<Workspace, egui_tiles::Tree<Pane>>,
    /// Panes shown as windows (tools, pane menu › Float).
    floating: Vec<Pane>,
    /// The floating pane to bring to the front.
    raise: Option<Pane>,
    /// The window of panes to bring to the front.
    raise_window: Option<u32>,
    /// The selections of the page and the panel layout, kept in step (`cross_select_ui`).
    cross: cross_select_ui::CrossState,
    /// Where the windows of panes opened (`pane_windows_ui`).
    window_placed: HashMap<u32, pane_windows_ui::Placed>,
    /// Where the main window opens next time (`pane_windows_ui::MainWindow`).
    main_window: pane_windows_ui::MainWindow,
    /// Panes can have windows of their own (not in the browser).
    own_windows: bool,
    /// The main window has the title bar of the system (`window_frame_ui`), as last told.
    decorated: bool,
    /// Graphics card, driver and OpenGL version, for bug reports (read once).
    graphics: Option<String>,
    /// The graphics driver draws the main window shifted without the frame of the system:
    /// it keeps that frame (`window_frame_ui::frame_needed_by_driver`).
    driver_frame: bool,
    /// The document pane the user worked in last (keys go to it).
    active_doc: Pane,
    /// The pane last clicked (F6 cycles from it).
    active_pane: Option<Pane>,
    /// Pages shown as tabs above the page (ids).
    page_tabs: Vec<u64>,
    lib_filter: String,
    device_filter: String,
    connection_filter: String,
    report_filter: String,
    /// Rename device dialog: old tag and the tag entered.
    rename_device: Option<(String, String)>,
    rename_cable: Option<cable_rename::Draft>,
    /// Report a bug: the form and its screenshot.
    bug_report: openecraft_ui::bug_report::Report,
    /// Report a bug was chosen: the form opens when the frame's windows are drawn.
    bug_report_wanted: bool,
    /// What the report is about, when a dialog opened it: filled in for the user.
    bug_report_about: Option<openecraft_edz::report::Issue>,
    /// The dialog of the last import of parts.
    parts_import: Option<parts_import_ui::PartsImport>,
    /// Active work area (name); empty = the whole project.
    work_area: String,
    structure_ui: structure_ui::StructureUi,
    properties_ui: properties_ui::PropertiesUi,
    projects_ui: projects_ui::ProjectsUi,
    pages_ui: pages_ui::PagesUi,
    show_reports: bool,
    report_kind: ReportId,
    show_project: bool,
    parts_db: PartsDb,
    parts_ui: PartsUi,
    workspace: Workspace,
    panel_ui: PanelUi,
    wiring_ui: WiringUi,
    mounting_ui: MountingUi,
    /// The running simulation and the form of its pane.
    simulation: simulation_ui::SimulationUi,
    show_help: bool,
    show_shortcuts: bool,
    /// Saved workspaces (View › Workspaces) and the name typed for a new one.
    layouts: Vec<crate::workspaces::Layout>,
    /// Name of the workspace being saved (the window is open while it is set).
    layout_name: Option<String>,
    /// What waits for the user to keep or drop the unsaved changes.
    discard: crate::session::Guard<Replace>,
    /// Recovery data is ready: the next close request is not cancelled.
    closing: bool,
    /// File › Close project: no project is open, the start page takes the place of the
    /// panes until a project is opened or started.
    closed: bool,
    shutdown: Option<crate::shutdown::Shutdown>,
    /// Page (id) whose deletion waits for the confirmation.
    confirm_delete_page: Option<u64>,
    /// The index of a split project picked in the browser: its folder is asked for.
    pick_folder: Option<(String, Option<openecraft_ui::io::Handle>)>,
    /// The file or folder the browser opened the project from: Save writes there.
    web_target: Option<io::WebTarget>,
    /// A save to `web_target` in progress: the state of the project it saves and the
    /// files of a folder after it.
    web_saving: Option<(u64, Option<openecraft_core::storage::Files>)>,
    /// Saved workspace whose deletion waits for the confirmation.
    confirm_remove_layout: Option<String>,
    /// Example project chosen in a list, opened by `Cmd::OpenExample`.
    pending_example: Option<&'static str>,
    /// The example the open project was opened as (its routing may come with the page).
    example: Option<&'static str>,
    /// The worker of the web page that searches the 3D routing of an opened project
    /// (none on the desktop, which has threads), and the number of the last search.
    routing_worker: Option<openecraft_ui::io::RoutingWorker>,
    routing_search: u64,
    /// The docked panes are being drawn (their tree is taken out of `dock`): commands
    /// and device jumps wait in `deferred` until it is back.
    in_dock: bool,
    deferred: Vec<Deferred>,
    /// Exports and imports running on another thread.
    jobs: Vec<crate::jobs::Job<files::Done>>,
    /// Frame time and frames per second for the title bar.
    frame_stats: crate::frame_stats::FrameStats,
    /// Export whose parameters are being entered: exporter, language, text per parameter.
    export_form: Option<(openecraft_api::Exporter, Option<String>, Vec<String>)>,
    /// The file of another program whose import is being set up.
    import_form: Option<ImportForm>,
    /// Binding whose new shortcut is being recorded.
    recording: Option<&'static str>,
    show_cables: bool,
    show_numbering: bool,
    numbering_ui: numbering_ui::NumberingUi,
    check_ui: check_ui::CheckUi,
    arrange_ui: arrange_ui::ArrangeUi,
    show_xref: bool,
    find_ui: find_ui::FindUi,
    /// Pages tab grouped by structure.
    page_tree: bool,
    /// Devices tab grouped by type (%) instead of by structure.
    devices_by_type: bool,
    /// A page or section dragged in the Pages tab.
    page_drag: page_dnd::DragState,
    /// Macros, terminal strips, PLC overview, revisions.
    eng: engineering::EngineeringUi,
    macro_lib: openecraft_core::macros::MacroLibrary,
    symed: symbol_editor::SymbolEditor,
    forms_ui: forms_ui::FormsUi,
    report_blocks_ui: report_blocks_ui::ReportBlocksUi,
    harness_ui: harness_ui::HarnessUi,
    buildings_ui: buildings_ui::BuildingsUi,
    field_ui: field_ui::FieldUi,
    plugs_ui: plugs_ui::PlugsUi,
    plc_ui: plc_ui::PlcUi,
    integration_ui: integration_ui::IntegrationUi,
    process_ui: process_ui::ProcessUi,
    preplanning_ui: preplanning_ui::PreplanningUi,
    electrical_ui: electrical_ui::ElectricalUi,
    inspection_ui: inspection_ui::InspectionUi,
    singleline_ui: singleline_ui::SingleLineUi,
    languages_ui: languages_ui::LanguagesUi,
    tables_ui: tables_ui::TablesUi,
    config_ui: config_ui::ConfigUi,
    templates_ui: templates_ui::TemplatesUi,
    wizard_ui: wizard_ui::WizardUi,
    /// Wire numbering: also renumber / remove manually set numbers.
    numbering_overwrite: bool,
    page_props: Option<usize>,
    /// Section whose properties are shown.
    section_props: Option<u64>,
    message: Option<(Message, f64)>,
    /// The messages of this session (status bar › messages).
    messages: Vec<Message>,
    title: String,
    /// Language the texts kept between frames were made in.
    shown_lang: openecraft_i18n::Lang,
    /// Project server: shared projects and locks.
    remote: crate::remote::Remote,
    /// The open project is a local copy of this server project (restored from the last
    /// session or closed on the server), not the shared project itself.
    recovery: Option<crate::startup::ServerProject>,
    /// A server project being opened at the start.
    reconnect: Option<crate::startup::Reconnect>,
    /// The server project of the address the editor was started with (`#server=…&open=…`),
    /// opened by [`App::start`] instead of what Settings › On startup says.
    link: Option<crate::startup::ServerProject>,
    /// Autodesk Vault: browsing, imports and check-ins.
    vault: crate::vault::Vault,
    vault_ui: vault_ui::VaultUi,
    /// Comments and markup.
    review_ui: review_ui::ReviewUi,
    revisions_ui: revisions_ui::RevisionsUi,
    compare_ui: compare_ui::CompareUi,
    requests_ui: requests_ui::RequestsUi,
    /// Built-in and external plugins (`openecraft_api`).
    plugins: openecraft_api::Plugins,
    assistant: crate::assistant::Assistant,
    plugins_ui: plugins_ui::PluginsUi,
    /// The autosaved project and parts database (IndexedDB in the browser).
    autosave: crate::autosave::Autosave,
    /// The timer of the automatic save to the project server.
    server_auto: crate::server_save::Auto,
    /// Ribbon: active tab, customisation, key tips.
    ribbon: ribbon_ui::RibbonUi,
    /// Open page of the backstage (File tab).
    backstage: Option<crate::ribbon::Page>,
    /// Project files opened or saved lately (desktop).
    recent: Vec<String>,
    settings: settings_ui::SettingsUi,
    search: command_search::SearchUi,
    insert_center: crate::insert_center::InsertCenter,
    unplaced_cache: crate::insert_center::UnplacedCache,
    insert_catalog: crate::insert_center::CatalogCache,
    /// Favorite and recently used plugin commands.
    plugin_cmds: crate::plugin_commands::PluginCommands,
    help: help_pane::HelpUi,
    /// The dialogs shown (Esc closes the one on top).
    dialogs: dialog::Dialogs,
    shell: ShellState,
    /// The properties of the selection in a window (F2, double click).
    props_window: bool,
    /// Where the properties window opens (top left corner).
    props_at: egui::Pos2,
    /// Tab of the symbol properties.
    props_tab: properties_panel::PropTab,
    /// Part to add to the device placed next (Insert center › Devices).
    /// The pane F6 moved to (drawn with a frame until the next click).
    focus_pane: Option<Pane>,
    /// The dark theme is shown.
    dark: bool,
    /// The selection changed: navigators scroll to it (this frame).
    scroll_nav: bool,
    /// Selection and page of the last frame (to see a change).
    last_selection: (usize, Vec<u64>),
    /// The touch sizes of the tablet mode are applied (or not).
    tablet_applied: Option<bool>,
    /// A part dropped onto a page that is being downloaded from the parts server.
    pending_drop: Option<crate::parts_ui::PendingDrop>,
    /// A part dropped into the enclosures of the panel layout that is being downloaded
    /// from the parts server.
    pending_enclosure: Option<crate::panel_ui::PartDrop>,
    /// Updates from the releases on GitHub.
    updater: crate::updater::Updater,
    /// The versions What's new shows (indices of `whats_new::history`); empty: closed.
    whats_new: Vec<usize>,
}

impl App {
    #[allow(clippy::too_many_lines)]
    pub fn new(cc: &eframe::CreationContext<'_>) -> App {
        // System fonts for scripts the bundled fonts lack, on screen and in PDF exports.
        let system_fonts = openecraft_ui::fonts::system_fallbacks();
        openecraft_ui::fonts::install(&cc.egui_ctx, &system_fonts);
        for (_, bytes) in system_fonts {
            if openecraft_core::pdf::set_fallback_font(bytes) {
                break;
            }
        }
        openecraft_ui::theme::follow_system(&cc.egui_ctx);
        let mut prj: Option<Project> = None;
        let mut file_name = None;
        let mut parts_db: Option<PartsDb> = None;
        // A web editor starts with the servers its operator set (config.js).
        let mut server_url: Option<String> = openecraft_ui::io::site_server("partsServer");
        let mut eplan_url: Option<String> = None;
        let mut server_kind: Option<PortalKind> = None;
        let mut remote = crate::remote::Remote::default();
        if let Some(url) = openecraft_ui::io::site_server("projectServer") {
            remote.url = url;
        }
        let mut vault = crate::vault::Vault::default();
        let mut macro_lib = None;
        let mut stored_templates: Vec<Project> = Vec::new();
        let mut disabled_plugins: Vec<String> = Vec::new();
        let mut plugin_folders: Vec<String> = Vec::new();
        let mut language: Option<String> = None;
        let mut shortcuts = crate::shortcuts::Shortcuts::default();
        let mut gestures = crate::gestures::Gestures::default();
        let mut layouts: Vec<crate::workspaces::Layout> = Vec::new();
        let mut projects_ui = projects_ui::ProjectsUi::default();
        let mut dock = None;
        let mut recent: Vec<String> = Vec::new();
        let mut shell = ShellState::default();
        let mut ribbon = ribbon_ui::RibbonUi::default();
        let mut insert_center = crate::insert_center::InsertCenter::default();
        let mut plugin_cmds = crate::plugin_commands::PluginCommands::default();
        let mut assistant = crate::assistant::Settings::default();
        let mut stored = false;
        let mut recovery = None;
        let mut tracked = None;
        if let Some(storage) = cc.storage {
            stored = storage.get_string("file_name").is_some();
            language = stored::get(storage, openecraft_ui::language::STORAGE_KEY);
            // Packed; stores written before have the plain project.
            prj = storage.get_string("project_packed").and_then(|s| openecraft_core::archive::unpack(&s).ok()).or_else(|| stored::get_as(storage, "project", |text| Project::from_json(text).ok()));
            file_name = stored::get(storage, "file_name").flatten();
            tracked = stored::get(storage, TRACKED_KEY).flatten();
            parts_db = stored::get_as(storage, "parts_db", PartsDb::from_json);
            let default_parts = openecraft_client::Endpoint::default().url;
            server_url = openecraft_ui::io::site_or_stored(server_url, stored::get(storage, "parts_server_url"), &default_parts);
            eplan_url = stored::get(storage, "eplan_portal_url");
            server_kind = stored::get(storage, "parts_server_kind");
            macro_lib = stored::get_as(storage, "macros", |text| openecraft_core::macros::MacroLibrary::from_json(text).ok());
            stored_templates = stored::get_as(storage, templates_ui::STORAGE_KEY, |text| serde_json::from_str(text).ok()).unwrap_or_default();
            if let Some(db) = stored::get_as(storage, "project_database", |text| openecraft_core::projects::Database::from_json(text).ok()) {
                projects_ui.db = db;
            }
            disabled_plugins = stored::get(storage, plugins_ui::STORAGE_KEY).unwrap_or_default();
            plugin_folders = stored::get(storage, plugins_ui::FOLDERS_KEY).unwrap_or_default();
            if let Some(stored) = stored::get(storage, crate::shortcuts::STORAGE_KEY) {
                shortcuts = crate::shortcuts::Shortcuts::from_storage(&stored);
            }
            if let Some(stored) = stored::get(storage, crate::gestures::STORAGE_KEY) {
                gestures = crate::gestures::Gestures::from_storage(&stored);
            }
            layouts = stored::get(storage, crate::workspaces::STORAGE_KEY).unwrap_or_default();
            dock = storage.get_string(crate::dock::STORAGE_KEY).and_then(|s| crate::dock::from_json(&s));
            recent = stored::get(storage, RECENT_KEY).unwrap_or_default();
            shell = stored::get(storage, UI_KEY).unwrap_or_default();
            if let Some(c) = storage.get_string(crate::ribbon::STORAGE_KEY).and_then(|s| crate::ribbon::Custom::from_json(&s).ok()) {
                ribbon.custom = c;
            }
            insert_center = stored::get(storage, crate::insert_center::STORAGE_KEY).unwrap_or_default();
            plugin_cmds = stored::get(storage, crate::plugin_commands::STORAGE_KEY).unwrap_or_default();
            assistant = stored::get(storage, crate::assistant::STORAGE_KEY).unwrap_or_default();
            let default_projects = openecraft_client::ProjectEndpoint::default().url;
            let preset = openecraft_ui::io::site_server("projectServer");
            if let Some(url) = openecraft_ui::io::site_or_stored(preset, stored::get(storage, "project_server_url"), &default_projects) {
                remote.url = url;
            }
            if let Some(user) = stored::get::<String>(storage, "project_server_user").filter(|u| !u.is_empty()) {
                remote.user = user;
            }
            // The restored project is only a copy of the server project of the last session.
            recovery = stored::get::<Option<crate::startup::ServerProject>>(storage, SERVER_PROJECT_KEY).flatten().filter(|_| file_name.is_none());
            if let Some(url) = stored::get(storage, "vault_url") {
                vault.url = url;
            }
            if let Some(name) = stored::get::<String>(storage, "vault_name").filter(|n| !n.is_empty()) {
                vault.vault_name = name;
            }
            if let Some(user) = stored::get(storage, "vault_user") {
                vault.user = user;
            }
        }
        shell.migrate_wheel_source_policy();
        shell.migrate_update_check();
        shell.migrate_startup();
        openecraft_i18n::init(language.as_deref());
        openecraft_ui::fonts::follow_language(&cc.egui_ctx);
        let parts_db = parts_db.unwrap_or_default();
        let autosave = crate::autosave::Autosave::start(openecraft_ui::io::Store::new("OpenECraft"), &cc.egui_ctx, &parts_db);
        let mut parts_ui = PartsUi::default();
        if let Some(url) = server_url {
            parts_ui.server.set_url_of(PortalKind::OpenECraft, url);
        }
        if let Some(url) = eplan_url {
            parts_ui.server.set_url_of(PortalKind::Eplan, url);
        }
        parts_ui.server.set_kind(server_kind.unwrap_or_default());
        let prj = prj.unwrap_or_else(sample::demo_project);
        let unsaved = shell.dirty;
        let closed = shell.closed && !unsaved;
        let workspace = Workspace::from_key(&shell.workspace).unwrap_or(Workspace::Schematic);
        let dock = dock.unwrap_or_else(|| crate::dock::default_tree_for(workspace));
        let docks: HashMap<Workspace, egui_tiles::Tree<Pane>> =
            shell.docks.iter().filter_map(|(k, json)| Some((Workspace::from_key(k)?, crate::dock::from_json(json)?))).filter(|(w, _)| *w != workspace).collect();
        // The tools of the AI assistant beside the commands keep their names.
        let mut plugins = openecraft_api::Plugins::new(openecraft_api::output::TOOLS.iter().map(|t| t.name));
        plugins.load_env();
        for folder in &plugin_folders {
            plugins.load_dir(std::path::Path::new(folder));
        }
        for id in &disabled_plugins {
            plugins.set_enabled(id, false);
        }
        let first_start = !shell.started && !stored;
        let whats_new = whats_new::at_start(first_start, &shell.seen_version);
        let mut app = App {
            session: Session::new(prj, file_name),
            opened: None,
            editor: {
                let mut editor = Editor::default();
                editor.shortcuts = shortcuts;
                editor.gestures = gestures;
                editor
            },
            io: FileIo::default(),
            dock,
            docks,
            floating: Vec::new(),
            raise: None,
            raise_window: None,
            cross: cross_select_ui::CrossState::default(),
            window_placed: HashMap::new(),
            main_window: pane_windows_ui::MainWindow::new(cc.storage),
            own_windows: false,
            decorated: !openecraft_ui::io::OWN_TITLE_BAR,
            graphics: None,
            driver_frame: false,
            active_doc: Pane::Page,
            active_pane: None,
            page_tabs: Vec::new(),
            lib_filter: String::new(),
            device_filter: String::new(),
            connection_filter: String::new(),
            report_filter: String::new(),
            rename_device: None,
            rename_cable: None,
            bug_report: Default::default(),
            bug_report_wanted: false,
            bug_report_about: None,
            parts_import: None,
            work_area: String::new(),
            structure_ui: Default::default(),
            properties_ui: Default::default(),
            projects_ui,
            pages_ui: Default::default(),
            show_reports: false,
            report_kind: ReportKind::DeviceList.into(),
            show_project: false,
            parts_db,
            parts_ui,
            workspace,
            panel_ui: PanelUi::default(),
            wiring_ui: WiringUi::default(),
            simulation: Default::default(),
            mounting_ui: MountingUi::default(),
            show_help: false,
            show_shortcuts: false,
            layouts,
            layout_name: None,
            discard: Default::default(),
            closing: false,
            closed,
            shutdown: None,
            confirm_delete_page: None,
            pick_folder: None,
            web_target: None,
            web_saving: None,
            confirm_remove_layout: None,
            pending_example: None,
            example: None,
            routing_worker: openecraft_ui::io::RoutingWorker::start(&cc.egui_ctx),
            routing_search: 0,
            in_dock: false,
            deferred: Vec::new(),
            jobs: Vec::new(),
            frame_stats: crate::frame_stats::FrameStats::default(),
            export_form: None,
            import_form: None,
            recording: None,
            show_cables: false,
            show_numbering: false,
            numbering_ui: Default::default(),
            check_ui: Default::default(),
            arrange_ui: Default::default(),
            show_xref: false,
            find_ui: Default::default(),
            page_tree: false,
            devices_by_type: false,
            page_drag: Default::default(),
            eng: Default::default(),
            macro_lib: macro_lib.unwrap_or_default(),
            symed: Default::default(),
            forms_ui: Default::default(),
            report_blocks_ui: Default::default(),
            harness_ui: Default::default(),
            buildings_ui: Default::default(),
            field_ui: Default::default(),
            plugs_ui: Default::default(),
            plc_ui: Default::default(),
            integration_ui: Default::default(),
            process_ui: Default::default(),
            preplanning_ui: Default::default(),
            electrical_ui: Default::default(),
            inspection_ui: Default::default(),
            singleline_ui: Default::default(),
            languages_ui: Default::default(),
            tables_ui: Default::default(),
            config_ui: Default::default(),
            templates_ui: templates_ui::TemplatesUi::new(stored_templates),
            wizard_ui: Default::default(),
            numbering_overwrite: false,
            page_props: None,
            section_props: None,
            message: None,
            messages: Vec::new(),
            title: String::new(),
            shown_lang: openecraft_i18n::lang(),
            remote,
            recovery,
            reconnect: None,
            link: None,
            vault,
            vault_ui: Default::default(),
            review_ui: Default::default(),
            revisions_ui: Default::default(),
            compare_ui: Default::default(),
            requests_ui: Default::default(),
            plugins,
            assistant: crate::assistant::Assistant::new(assistant),
            plugins_ui: plugins_ui::PluginsUi::with_folders(plugin_folders),
            autosave,
            server_auto: crate::server_save::Auto::default(),
            ribbon,
            backstage: None,
            recent,
            settings: Default::default(),
            search: Default::default(),
            insert_center,
            unplaced_cache: Default::default(),
            insert_catalog: Default::default(),
            plugin_cmds,
            help: Default::default(),
            dialogs: Default::default(),
            shell,
            props_window: false,
            props_at: egui::Pos2::ZERO,
            props_tab: Default::default(),
            focus_pane: None,
            scroll_nav: false,
            last_selection: (0, Vec::new()),
            tablet_applied: None,
            pending_drop: None,
            pending_enclosure: None,
            updater: crate::updater::Updater::default(),
            whats_new,
            dark: cc.egui_ctx.theme() == egui::Theme::Dark,
        };
        app.panel_ui.prefs_3d = app.shell.view_3d;
        crate::style::apply(&cc.egui_ctx);
        app.remote.attach(&cc.egui_ctx);
        // A split project: its files as the last run read them tell what another
        // program changed while the app was closed (a `git pull`). Without unsaved
        // changes the project is read again, so that it shows them.
        app.session.restore_tracked(tracked);
        if unsaved {
            app.session.mark_unsaved();
        } else if let Some(path) = app.session.file_name.clone().filter(|f| io::is_split(f)) {
            if let Ok((prj, _, read)) = openecraft_core::storage::folder::open_tracked(std::path::Path::new(&path)) {
                app.session.replace(prj, Some(path), Some(read));
            }
        }
        app.mounting_ui.active = workspace == Workspace::Mounting;
        app.assistant.load_secrets(&cc.egui_ctx);
        app.ribbon.follow_workspace(workspace);
        app.shell.windows.tidy(&app.dock);
        app.active_doc = crate::dock::panes(&app.dock).into_iter().find(|p| p.is_document()).unwrap_or(Pane::Page);
        app.shell.started = true;
        app.shell.seen_version = whats_new::VERSION.to_string();
        // In the background: without a connection nothing waits for it.
        if app.shell.updates.looks_at_start() && crate::updater::allowed_at_start() {
            let wish = app.shell.updates.wish(false, &app.shell.skipped_version);
            app.updater.start(&cc.egui_ctx, false, wish);
        }
        // On the desktop the stored values are there at once.
        app.autosave.poll(&mut app.session, &mut app.parts_db);
        app
    }

    /// The server project of the address the editor was started with
    /// (`openecraft_core::share::server_project_of`), which [`App::start`] opens, or the
    /// server address of the link that is not one the editor opens
    /// (`openecraft_core::share::server_address`), which is told.
    pub fn link(mut self, ctx: &egui::Context, link: Option<Result<crate::startup::ServerProject, String>>) -> Self {
        match link {
            Some(Ok(project)) => self.link = Some(project),
            Some(Err(server)) => self.notify_error(ctx, tr_fmt!("The project of the link could not be opened: {}", server)),
            None => {}
        }
        self
    }

    /// Opens the wiring assistant instead of the schematic and a project file, e.g. one
    /// double-clicked in the file manager (desktop), or the server project of a link
    /// ([`App::link`]); without either what Settings › On startup says. A link skips the
    /// startup settings: the project of the last session is not opened on the server
    /// first, so that only one project is being opened. `system_title_bar`: the main
    /// window was opened with the frame of the system (`--system-title-bar`).
    pub fn start(mut self, wiring: bool, system_title_bar: bool, file: Option<String>) -> Self {
        if wiring {
            self.set_workspace(Workspace::Wiring);
            self.shell.tablet_once = true;
        }
        if system_title_bar {
            self.keep_system_title_bar();
        }
        // Changes discarded when the app was closed are not unsaved work to keep.
        let discarded = std::mem::take(&mut self.shell.discarded);
        match (file, self.link.take()) {
            (Some(path), _) => self.open_at_start(crate::startup::Target::File(path)),
            (None, Some(project)) => self.open_at_start(crate::startup::Target::Server(project)),
            (None, None) => self.apply_startup(discarded),
        }
        self.remote.restore_sign_in();
        self
    }

    fn apply_startup(&mut self, discarded: bool) {
        use crate::startup::Action;
        let unsaved = self.session.dirty() && !discarded;
        match crate::startup::plan(&self.shell.startup, self.session.file_name.as_deref(), self.recovery.as_ref()) {
            Action::Keep => {}
            Action::ShowStart => {
                // Unsaved work of the last session stays open behind File › Start;
                // otherwise no project is open until one is chosen there.
                if unsaved {
                    self.backstage = Some(crate::ribbon::Page::Start);
                    self.remote.list();
                } else {
                    self.close_project();
                }
            }
            Action::ShowServer => {
                // Unsaved work of the last session stays; otherwise no project of it is open.
                if !unsaved {
                    self.replace_project(self.new_project(), None);
                }
                self.show_pane(Pane::Tool(ToolPane::ProjectServer));
                self.remote.list();
            }
            Action::Open(target) => self.open_at_start(target),
        }
    }

    /// Opens a project at the start; the project restored from the last session may
    /// have unsaved changes, the discard dialog asks first.
    fn open_at_start(&mut self, target: crate::startup::Target) {
        match target {
            crate::startup::Target::File(path) => {
                if let Some(Replace::Path(path)) = self.discard.request(self.session.dirty(), Replace::Path(path)) {
                    self.io.open_path(&path, Purpose::Project);
                }
            }
            crate::startup::Target::Server(mut project) => {
                if !project.url.trim().is_empty() {
                    self.remote.select_server(&project.url);
                }
                project.url = self.remote.url.clone();
                let name = project.name.clone();
                self.reconnect = Some(crate::startup::Reconnect { project, state: crate::startup::ReconnectState::Connecting, ask_name: false });
                if let Some(Replace::Shared(name)) = self.discard.request(self.session.dirty(), Replace::Shared(name)) {
                    self.remote.open(&name);
                }
            }
        }
    }

    /// Where the open project comes from and where Save puts it.
    fn origin(&self) -> crate::startup::Origin<'_> {
        use crate::startup::Origin;
        if let Some(sh) = &self.remote.shared {
            Origin::Server { url: &self.remote.url, name: &sh.name, link: self.remote.link }
        } else if let Some(f) = &self.session.file_name {
            Origin::File(f)
        } else if let Some(p) = &self.recovery {
            Origin::Recovery(p)
        } else {
            Origin::New
        }
    }

    /// The reports of the registry (built-in and of plugins): id and title.
    /// The reports a search finds (all for an empty one), with their titles.
    fn report_list(&self, query: &str) -> Vec<(ReportId, String)> {
        self.plugins.reports().map(|r| (r, text(&r.title).to_string())).filter(|(r, t)| r.matches(t, query)).map(|(r, t)| (ReportId::new(&r.name), t)).collect()
    }

    /// Title of a report: from the registry, otherwise of the built-in kind or the name.
    pub(super) fn report_title(&self, id: ReportId) -> String {
        self.plugins.report(id.as_str()).map(|r| text(&r.title).to_string()).unwrap_or_else(|| id.title())
    }

    fn notify(&mut self, ctx: &egui::Context, msg: impl Into<String>) {
        self.post(ctx, Message { text: msg.into(), ..Default::default() });
    }

    /// A message of something done (saved, opened, exported).
    fn notify_ok(&mut self, ctx: &egui::Context, msg: impl Into<String>) {
        self.post(ctx, Message { text: msg.into(), detail: String::new(), level: crate::style::Level::Ok });
    }

    /// A message of something done only in part.
    fn notify_warning(&mut self, ctx: &egui::Context, msg: impl Into<String>) {
        self.post(ctx, Message { text: msg.into(), detail: String::new(), level: crate::style::Level::Warning });
    }

    /// A message of something that failed.
    fn notify_error(&mut self, ctx: &egui::Context, msg: impl Into<String>) {
        self.post(ctx, Message { text: msg.into(), detail: String::new(), level: crate::style::Level::Error });
    }

    /// A failure told in a plain sentence, the technical `detail` on hover.
    fn notify_failure(&mut self, ctx: &egui::Context, msg: impl Into<String>, detail: impl Into<String>) {
        self.post(ctx, Message { text: msg.into(), detail: detail.into(), level: crate::style::Level::Error });
    }

    fn post(&mut self, ctx: &egui::Context, msg: Message) {
        self.messages.push(msg.clone());
        if self.messages.len() > 50 {
            self.messages.remove(0);
        }
        self.message = Some((msg, ctx.input(|i| i.time)));
    }

    /// Every action that replaces the project (or closes the window) comes here: with
    /// unsaved changes the discard dialog asks first.
    fn request_replace(&mut self, ctx: &egui::Context, r: Replace) {
        if let Some(r) = self.discard.request(self.session.dirty(), r) {
            self.perform(ctx, r);
        }
    }

    /// Runs an action the user agreed to (or one that drops no changes).
    fn perform(&mut self, ctx: &egui::Context, r: Replace) {
        match r {
            Replace::Cmd(cmd) => self.exec(ctx, cmd),
            Replace::Project(prj, file) => self.replace_project(*prj, file),
            Replace::Path(path) => {
                self.io.open_path(&path, Purpose::Project);
                self.backstage = None;
            }
            Replace::Shared(name) => self.remote.open(&name),
            Replace::Copy => self.remote.copy(),
            Replace::Vault(file) => self.vault.download(*file, crate::vault::Use::Project),
            Replace::Close { restart } => {
                self.updater.restart = restart;
                if self.shutdown.is_none() {
                    // Unsaved changes here were discarded in the dialog.
                    self.shell.discarded = self.session.dirty();
                    self.shutdown = Some(crate::shutdown::Shutdown::start(&mut self.autosave, &self.session, &self.parts_db, &self.macro_lib, ctx));
                }
            }
        }
    }

    /// An empty project with the user's defaults for new projects.
    fn new_project(&self) -> Project {
        let mut prj = Project::new_default();
        prj.xref.page = self.shell.xref_page;
        prj
    }

    /// The page of the File tab shown: the one chosen, File › Start while no project is
    /// open.
    fn backstage_page(&self) -> Option<crate::ribbon::Page> {
        self.backstage.or(self.closed.then_some(crate::ribbon::Page::Start))
    }

    /// File › Close project and the start: no project stays open, File › Start takes the
    /// place of the pages, the layout and the tools of the project (an empty project,
    /// saved nowhere, stays behind it until a project is opened).
    fn close_project(&mut self) {
        self.replace_project(self.new_project(), None);
        self.closed = true;
        self.floating.retain(|p| !crate::commands::pane_needs_project(*p));
        self.remote.list();
    }

    fn replace_project(&mut self, prj: Project, file_name: Option<String>) {
        self.rename_cable = None;
        self.remote.close();
        self.recovery = None;
        // Another project must not be checked in as a version of the vault's file.
        self.vault.origin = None;
        if let Some(path) = &file_name {
            self.remember_recent(path);
        }
        // The files of a split project as they were just read, if this is that project.
        let tracked = self.opened.take();
        self.web_target = None;
        self.web_saving = None;
        self.session.replace(prj, file_name, tracked);
        if std::mem::take(&mut self.closed) {
            // Opened from File › Start that stood alone: the project comes to the front.
            self.show_pane(crate::dock::main_document(self.workspace));
        }
        self.example = None;
        self.find_ui.clear_results();
        parts::link_unassigned_plc_parts(&mut self.session.prj, &self.parts_db, None);
        self.editor.selection.clear();
        self.editor.cancel();
        self.editor.fit_pending = true;
        self.page_tabs.clear();
        self.backstage = None;
        self.simulation_follows_project();
    }

    /// In the browser the 3D routing of a project being opened, edited or shown in
    /// another language is searched by the worker of the page, so that the page goes
    /// on while it is searched; without a worker (or once it failed) the analysis
    /// searches it here.
    fn route_elsewhere(&mut self) {
        let Some(worker) = &self.routing_worker else { return };
        for (search, routing) in worker.answers() {
            if search == self.routing_search {
                self.session.routing_found(routing.as_deref());
            }
        }
        if worker.failed() {
            self.session.search_routing_elsewhere(false);
            self.session.routing_found(None);
            self.routing_worker = None;
            return;
        }
        self.session.search_routing_elsewhere(true);
        let opening = self.session.routes_here();
        if !opening && !self.session.routing_wanted() {
            return;
        }
        self.routing_search += 1;
        let example = self.example.filter(|_| !self.session.history.can_undo());
        worker.search(self.routing_search, &serde_json::to_string(&self.session.prj).unwrap_or_default(), openecraft_i18n::lang().code(), example);
        if opening {
            self.session.await_routing();
        } else {
            self.session.routing_asked();
        }
    }

    /// Puts a project file at the top of the recent files.
    fn remember_recent(&mut self, path: &str) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_string());
        self.recent.truncate(12);
    }

    fn goto(&mut self, page: usize, id: u64) {
        if page >= self.session.prj.pages.len() {
            return;
        }
        // While the panes are drawn the tree is not in `dock`: the page would seem closed.
        if self.in_dock {
            self.deferred.push(Deferred::Goto(page, id));
            return;
        }
        self.session.page = page;
        self.editor.cancel();
        self.editor.selection.clear();
        if self.workspace.is_workshop() || crate::dock::find(&self.dock, Pane::Page).is_none() {
            self.set_workspace(Workspace::Schematic);
        }
        self.show_pane(Pane::Page);
        self.editor.show_item(&self.session.prj, page, id);
    }

    // ------------------------------------------------------------------ pages

    fn add_page(&mut self, kind: PageKind) {
        let at = (self.session.page + 1).min(self.session.prj.pages.len());
        self.session.page = ops::add_page(&mut self.session.prj, kind, at);
        self.editor.selection.clear();
        self.show_pane(Pane::Page);
    }

    /// The installation plan pages of the levels of a building that have none yet,
    /// after the page shown; the first of them is shown.
    fn add_plan_pages(&mut self, ctx: &egui::Context, building: &str) {
        let at = (self.session.page + 1).min(self.session.prj.pages.len());
        match openecraft_core::installation::add_plan_pages(&mut self.session.prj, Some(building), Some(at)) {
            Ok(pages) => {
                if let Some(first) = pages.first() {
                    self.session.page = *first;
                    self.editor.selection.clear();
                    self.show_pane(Pane::Page);
                }
                self.notify_ok(ctx, tr_fmt!("{} installation plan pages added", pages.len()));
            }
            Err(e) => self.notify_error(ctx, e),
        }
    }

    // ------------------------------------------------------------------ panes and workspaces

    /// Shows a pane: the active tab where it is docked, otherwise a window (tools) or a
    /// tab of the area it belongs to. A floating pane comes to the front.
    pub(super) fn show_pane(&mut self, pane: Pane) {
        if self.in_dock {
            self.deferred.push(Deferred::Show(pane));
            return;
        }
        if self.closed {
            // The dock and the windows of panes wait behind File › Start: a pane that
            // needs no project opens as a window over it, wherever it is kept.
            if !crate::commands::pane_needs_project(pane) {
                if !self.floating.contains(&pane) {
                    self.floating.push(pane);
                }
                self.raise = Some(pane);
                self.active_pane = Some(pane);
            }
            return;
        }
        // A pane in a window of its own: its tab in front, the window too.
        if let Some(id) = self.shell.windows.find(pane) {
            if let Some(w) = self.shell.windows.get_mut(id) {
                w.tree.make_active(|_, tile| matches!(tile, egui_tiles::Tile::Pane(p) if *p == pane));
            }
            self.raise_window = Some(id);
            if pane.is_document() {
                self.active_doc = pane;
            }
            self.active_pane = Some(pane);
            return;
        }
        let docked = crate::dock::find(&self.dock, pane).is_some();
        if self.floating.contains(&pane) || (!docked && self.shell.placement.floats(pane)) {
            if !self.floating.contains(&pane) {
                self.floating.push(pane);
            }
            self.raise = Some(pane);
            self.active_pane = Some(pane);
            return;
        }
        crate::dock::show(&mut self.dock, pane);
        if pane.is_document() {
            self.active_doc = pane;
        }
        self.active_pane = Some(pane);
    }

    pub(super) fn pane_shown(&self, pane: Pane) -> bool {
        crate::dock::find(&self.dock, pane).is_some() || self.floating.contains(&pane) || self.shell.windows.find(pane).is_some()
    }

    /// Shows a placed device in the panel layout (`three_d`: in the 3D view).
    pub(super) fn focus_device(&mut self, tag: &str, three_d: bool) {
        if self.in_dock {
            self.deferred.push(Deferred::Focus(tag.to_string(), three_d));
        } else if self.panel_ui.focus_device(&self.session.prj, tag, three_d) {
            self.bring_layout_view();
        }
    }

    /// Switches the workspace: its own arrangement of the panes comes back.
    pub(super) fn set_workspace(&mut self, w: Workspace) {
        // While the panes are drawn the tree of the workspace is not in `dock`.
        if self.in_dock {
            self.deferred.push(Deferred::Workspace(w));
            return;
        }
        match w {
            Workspace::Mounting => self.mounting_ui.active = true,
            Workspace::Wiring => self.mounting_ui.active = false,
            _ => {}
        }
        if w != self.workspace {
            let from = self.workspace;
            self.swap_workspace(w);
            self.simulation_follows_workspace(from, w);
        }
        // The workspace is chosen for its main document (the panel layout, the
        // workbench, …), even where another tab was left in front of it.
        self.show_pane(crate::dock::main_document(w));
    }

    fn swap_workspace(&mut self, w: Workspace) {
        let tree = self.docks.remove(&w).unwrap_or_else(|| crate::dock::default_tree_for(w));
        let old = std::mem::replace(&mut self.dock, tree);
        self.docks.insert(self.workspace, old);
        // Floating panes, windows and where panes open belong to the workspace.
        let mut side = self.take_side();
        self.shell.sides.switch(self.workspace, w, &mut side);
        self.put_side(side);
        self.workspace = w;
        self.ribbon.follow_workspace(w);
        self.active_doc = crate::dock::panes(&self.dock).into_iter().find(|p| p.is_document()).unwrap_or(Pane::Page);
    }

    /// Puts the panes of the current workspace back at their default places and closes
    /// its floating panes.
    pub(super) fn reset_layout(&mut self) {
        let mut side = self.take_side();
        crate::dock::reset(self.workspace, &mut self.dock, &mut side);
        self.put_side(side);
        self.active_doc = crate::dock::panes(&self.dock).into_iter().find(|p| p.is_document()).unwrap_or(Pane::Page);
    }

    fn take_side(&mut self) -> crate::dock::Side {
        crate::dock::Side { placement: std::mem::take(&mut self.shell.placement), floating: std::mem::take(&mut self.floating), windows: std::mem::take(&mut self.shell.windows) }
    }

    /// The side of the workspace shown; its windows open where they were.
    fn put_side(&mut self, side: crate::dock::Side) {
        self.shell.placement = side.placement;
        self.floating = side.floating;
        self.shell.windows = side.windows;
        self.shell.windows.tidy(&self.dock);
        self.window_placed.clear();
    }

    /// Tool windows asked for by a flag of the tools (`open = true`) become panes; a
    /// flag follows whether its pane is shown.
    fn open_requests(&mut self, before: bool) {
        let shown: Vec<Pane> = crate::dock::panes(&self.dock).into_iter().chain(self.floating.iter().copied()).chain(self.shell.windows.panes()).collect();
        let mut show = Vec::new();
        for (flag, pane) in self.request_flags() {
            let is = shown.contains(&pane);
            if before && *flag && !is {
                show.push(pane);
            } else {
                *flag = is;
            }
        }
        for p in show {
            self.show_pane(p);
        }
        // Settings shown as a node of the settings dialog.
        for (flag, node) in [
            (&mut self.show_numbering, settings_ui::Node::WireNumbering),
            (&mut self.show_xref, settings_ui::Node::CrossReferences),
            (&mut self.check_ui.show_settings, settings_ui::Node::Checks),
            (&mut self.eng.show_marking, settings_ui::Node::Marking),
            (&mut self.show_shortcuts, settings_ui::Node::Shortcuts),
        ] {
            if std::mem::take(flag) {
                self.settings.open_at(node);
            }
        }
    }

    /// The flags of the tools with the pane each opens.
    /// The texts of the chosen language and of the languages of the project, whose
    /// documents are generated in them: the web editor fetches those it lacks.
    fn load_languages(&self, ctx: &egui::Context) {
        openecraft_ui::io::load_language(openecraft_i18n::chosen_lang(), ctx);
        let languages = &self.session.prj.languages;
        for lang in std::iter::once(&languages.source).chain(&languages.targets).filter_map(|code| openecraft_i18n::Lang::from_code(code)) {
            openecraft_ui::io::load_language(lang, ctx);
        }
    }

    /// Status texts were made in the language before: they would stay in it.
    fn language_changed(&mut self) {
        self.shown_lang = openecraft_i18n::lang();
        self.remote.status.clear();
        self.parts_ui.server.status.clear();
        self.panel_ui.status.clear();
        self.vault.status.clear();
        self.message = None;
    }

    /// Clears the flag that asks for `pane` (the pane was closed).
    pub(super) fn forget_request(&mut self, pane: Pane) {
        for (flag, p) in self.request_flags() {
            if p == pane {
                *flag = false;
            }
        }
    }

    fn request_flags(&mut self) -> Vec<(&mut bool, Pane)> {
        use ToolPane as T;
        vec![
            (&mut self.show_reports, Pane::Tool(T::Reports)),
            (&mut self.show_cables, Pane::Tool(T::Cables)),
            (&mut self.show_help, Pane::Tool(T::Help)),
            (&mut self.eng.show_macros, Pane::Tool(T::Macros)),
            (&mut self.eng.show_strips, Pane::Tool(T::TerminalStrips)),
            (&mut self.eng.show_potentials, Pane::Tool(T::Potentials)),
            (&mut self.eng.show_plc, Pane::Tool(T::PlcOverview)),
            (&mut self.eng.show_revisions, Pane::Tool(T::Revisions)),
            (&mut self.find_ui.open, Pane::Tool(T::Find)),
            (&mut self.forms_ui.open, Pane::Tool(T::Forms)),
            (&mut self.report_blocks_ui.open, Pane::Tool(T::ReportBlocks)),
            (&mut self.harness_ui.open, Pane::Tool(T::Harnesses)),
            (&mut self.field_ui.open, Pane::Tool(T::FieldWiring)),
            (&mut self.buildings_ui.open, Pane::Tool(T::Buildings)),
            (&mut self.plugs_ui.open, Pane::Tool(T::Plugs)),
            (&mut self.plc_ui.open, Pane::Tool(T::PlcHardware)),
            (&mut self.integration_ui.open, Pane::Tool(T::Integration)),
            (&mut self.process_ui.open, Pane::Tool(T::Process)),
            (&mut self.preplanning_ui.open, Pane::Tool(T::Preplanning)),
            (&mut self.electrical_ui.open, Pane::Tool(T::Electrical)),
            (&mut self.singleline_ui.open, Pane::Tool(T::SingleLine)),
            (&mut self.languages_ui.open, Pane::Tool(T::Languages)),
            (&mut self.tables_ui.open, Pane::Tool(T::Tables)),
            (&mut self.config_ui.open, Pane::Tool(T::Configurator)),
            (&mut self.templates_ui.open, Pane::Tool(T::ProjectTemplate)),
            (&mut self.compare_ui.open, Pane::Tool(T::Compare)),
            (&mut self.requests_ui.open, Pane::Tool(T::ChangeRequests)),
            (&mut self.structure_ui.open, Pane::Tool(T::Structure)),
            (&mut self.properties_ui.open, Pane::Tool(T::PropertyDatabase)),
            (&mut self.projects_ui.open, Pane::Tool(T::Projects)),
            (&mut self.parts_ui.open, Pane::Tool(T::Parts)),
            (&mut self.parts_ui.show_portal, Pane::Tool(T::DataPortal)),
            (&mut self.symed.open, Pane::Tool(T::SymbolEditor)),
            (&mut self.remote.window, Pane::Tool(T::ProjectServer)),
            (&mut self.vault.window, Pane::Tool(T::Vault)),
            (&mut self.plugins_ui.open, Pane::Tool(T::Plugins)),
        ]
    }

    /// Keeps the current page among the page tabs; drops tabs of deleted pages.
    fn sync_page_tabs(&mut self) {
        let ids: Vec<u64> = self.session.prj.pages.iter().map(|p| p.id).collect();
        self.page_tabs.retain(|id| ids.contains(id));
        if let Some(cur) = self.session.prj.pages.get(self.session.page).map(|p| p.id) {
            if !self.page_tabs.contains(&cur) {
                self.page_tabs.push(cur);
                while self.page_tabs.len() > 10 {
                    let drop = self.page_tabs.iter().position(|id| *id != cur).unwrap_or(0);
                    self.page_tabs.remove(drop);
                }
            }
        }
    }

    /// UI scale and theme of the shell (tablet mode enlarges everything).
    fn apply_scale(&mut self, ctx: &egui::Context) {
        let tablet = self.shell.tablet();
        let scale = if tablet { self.shell.ui_scale.max(1.4) } else { self.shell.ui_scale }.clamp(0.75, 2.0);
        if (ctx.zoom_factor() - scale).abs() > 0.001 {
            ctx.set_zoom_factor(scale);
        }
        if self.tablet_applied != Some(tablet) {
            crate::style::touch(ctx, tablet);
            self.tablet_applied = Some(tablet);
        }
    }
}

/// A count as a whole sentence of the catalog: `one` for 1, `many` (with the number)
/// otherwise.
pub(super) fn counted(n: usize, one: &str, many: String) -> String {
    if n == 1 { one.to_string() } else { many }
}

/// "2 errors, 1 warning": the catalog has the sentence for one and several of each.
pub(super) fn errors_warnings(errors: usize, warnings: usize) -> String {
    match (errors == 1, warnings == 1) {
        (true, true) => tr("1 error, 1 warning").to_string(),
        (true, false) => tr_fmt!("1 error, {} warnings", warnings),
        (false, true) => tr_fmt!("{} errors, 1 warning", errors),
        (false, false) => tr_fmt!("{} errors, {} warnings", errors, warnings),
    }
}

/// An entry dragged into the page or clicked: the drag source lies over the entry and
/// takes its clicks, so it senses them as well.
fn drag_source<P: std::any::Any + Send + Sync>(ui: &mut egui::Ui, id: egui::Id, payload: P, add: impl FnOnce(&mut egui::Ui) -> egui::Response) -> egui::Response {
    let r = ui.dnd_drag_source(id, payload, add);
    r.inner.union(r.response.interact(egui::Sense::click()))
}

impl eframe::App for App {
    /// Tab picks the next routing of the connection symbol tool while no widget has
    /// the keyboard focus, instead of moving the focus to the first widget.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if matches!(self.editor.tool, crate::editor::Tool::Junction(_)) && ctx.memory(|m| m.focused().is_none()) {
            for _ in 0..self.editor.shortcuts.take_tab(raw_input, crate::shortcuts::Action::NextRouting) {
                self.editor.next_routing();
            }
        }
    }

    /// Runs also while the main window is minimized, `ui` does not.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.main_window.watch(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.frame_stats.record(ctx.input(|i| i.time), frame.info().cpu_usage);
        self.dark = ui.visuals().dark_mode;
        self.own_windows = !ctx.embed_viewports();
        self.read_graphics(frame.gl().map(|gl| gl.as_ref()));
        self.follow_title_bar(&ctx);
        crate::style::set_dark(self.dark);
        self.apply_scale(&ctx);
        self.panel_ui.wall_opacity = self.shell.wall_opacity;
        self.panel_ui.double_click_other = self.shell.double_click_other;
        self.panel_ui.gpu_3d = self.shell.gpu_3d && frame.gl().is_some();
        openecraft_ui::nav::set(&ctx, self.editor.gestures.nav(self.shell.nav));
        crate::shortcuts::set(&ctx, &self.editor.shortcuts);
        crate::gestures::set(&ctx, &self.editor.gestures);
        // Ask about unsaved changes, then keep the window until recovery is ready.
        if ctx.input(|i| i.viewport().close_requested()) && !self.closing {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.shutdown.is_none() {
                self.request_replace(&ctx, Replace::Close { restart: false });
            }
        }
        if self.shutdown.is_some() {
            self.closing_window(ui);
            return;
        }
        self.poll_loaded(&ctx);
        self.poll_written(&ctx);
        self.poll_jobs(&ctx);
        self.poll_remote(&ctx);
        self.poll_vault(&ctx);
        self.poll_update(&ctx);
        self.autosave.poll(&mut self.session, &mut self.parts_db);
        let actions = self.parts_ui.poll_server(&ctx, &mut self.parts_db);
        self.parts_actions(&ctx, actions);
        self.assistant_frame(&ctx);

        // The device index follows every committed change; while an edit may be in
        // progress (mouse down, text field focused, drag) it is rebuilt every frame.
        let editing = ctx.input(|i| i.pointer.any_down()) || ctx.memory(|m| m.focused().is_some()) || self.editor.busy() || self.panel_ui.busy() || self.symed.busy() || self.forms_ui.busy();
        self.route_elsewhere();
        self.session.refresh(&self.plugins, editing);
        self.simulation_frame(&ctx);
        // The routes searched in the background show as soon as they are ready.
        if self.session.routing() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        // A project just opened shows once it is analysed; until then only what is
        // being done.
        if let Some(progress) = self.session.opening() {
            self.opening_window(ui, progress);
            return;
        }
        self.finish_part_drop(&ctx);
        self.key_tips(&ctx);
        self.command_keys(&ctx);
        self.session.clamp_page();
        self.sync_page_tabs();
        let now = (self.session.page, self.editor.selection.iter().copied().collect::<Vec<u64>>());
        self.scroll_nav = now != self.last_selection;
        self.last_selection = now;
        let idx = std::mem::take(&mut self.session.index);

        self.load_languages(&ctx);
        if openecraft_i18n::lang() != self.shown_lang {
            // Chosen in a menu, or its texts arrived (`load_languages`).
            openecraft_ui::fonts::follow_language(&ctx);
            self.language_changed();
        }
        self.open_requests(true);
        self.layout_frame();
        // Show in panel layout and Show in 3D view in the ribbon follow the selection.
        self.page_pick();
        egui::Panel::top("ribbon").show(ui, |ui| self.ribbon_bar(ui));
        egui::Panel::bottom("status").show(ui, |ui| self.status_bar(ui));
        match self.backstage_page() {
            Some(page) => {
                egui::CentralPanel::default().show(ui, |ui| self.backstage_ui(ui, page));
            }
            None => {
                let fill = ui.visuals().panel_fill;
                egui::CentralPanel::default().frame(egui::Frame::NONE.fill(fill)).show(ui, |ui| self.docked(ui, &idx));
            }
        }
        if !self.closed {
            self.pane_windows(&ctx, &idx);
        }
        self.resize_edges(&ctx);
        for d in std::mem::take(&mut self.deferred) {
            match d {
                Deferred::Cmd(cmd) => self.run(&ctx, cmd),
                Deferred::Focus(tag, three_d) => self.focus_device(&tag, three_d),
                Deferred::Goto(page, id) => self.goto(page, id),
                Deferred::Select(page, ids) => self.goto_items(page, ids),
                Deferred::Show(pane) => self.show_pane(pane),
                Deferred::Window(pane) => self.open_in_window(pane),
                Deferred::Workspace(w) => self.set_workspace(w),
            }
        }
        self.open_requests(false);
        self.layout_requests(&ctx, &idx);
        self.cross_select_frame();
        self.session.index = idx;
        self.windows(&ctx);

        // Commit finished edits as one undo step.
        let can_commit = !ctx.input(|i| i.pointer.any_down()) && ctx.memory(|m| m.focused().is_none()) && !self.editor.busy() && !self.panel_ui.busy() && !self.symed.busy() && !self.forms_ui.busy();
        if self.session.commit(can_commit) {
            // Undo, the title and the status bar show the change at once.
            ctx.request_repaint();
        }
        for kept in std::mem::take(&mut self.session.structure_kept) {
            self.notify_warning(&ctx, kept);
        }
        if let Some(r) = self.discard.after_save(self.session.dirty(), self.remote.busy() || self.vault.busy()) {
            self.perform(&ctx, r);
        }
        self.check_locks(&ctx);
        self.autosave_remote(&ctx, can_commit);

        let mut title = if self.closed {
            "OpenECraft".to_string()
        } else {
            format!("OpenECraft – {}{}", self.session.prj.info.name, if self.session.dirty() { " *" } else { "" })
        };
        if let Some(stats) = self.frame_stats.text().filter(|_| self.shell.frame_stats) {
            title = format!("{title}   ({stats})");
        }
        if title != self.title {
            openecraft_ui::io::set_title(&ctx, &title);
            self.title = title;
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // The autosave of the last `save` is written before the app ends.
        self.autosave.finish();
        // A downloaded Windows setup runs now that the files are free.
        self.updater.finish();
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.main_window.keep(storage);
        // Large values go to the app's store, with eframe storage as a fallback.
        // During closing the worker prepares them and this callback only copies them.
        if let Some(shutdown) = &self.shutdown {
            let Some(prepared) = &shutdown.prepared else { return };
            prepared.apply(storage);
        } else if self.autosave.save(&self.session, &self.parts_db) {
            storage.set_string("project_packed", String::new());
            storage.set_string("parts_db", String::new());
        } else {
            storage.set_string("project_packed", openecraft_core::archive::pack(&self.session.prj));
            storage.set_string("parts_db", self.parts_db.to_json());
        }
        storage.set_string("project", String::new());
        stored::set(storage, "file_name", &self.session.file_name);
        stored::set(storage, TRACKED_KEY, &self.session.tracked);
        stored::set(storage, "parts_server_url", &self.parts_ui.server.url_of(PortalKind::OpenECraft));
        stored::set(storage, "eplan_portal_url", &self.parts_ui.server.url_of(PortalKind::Eplan));
        stored::set(storage, "parts_server_kind", &self.parts_ui.server.kind);
        if self.shutdown.is_none() {
            storage.set_string("macros", self.macro_lib.to_json());
        }
        storage.set_string("project_database", self.projects_ui.db.to_json());
        stored::set(storage, templates_ui::STORAGE_KEY, &self.templates_ui.stored);
        stored::set(storage, "project_server_url", &self.remote.url);
        stored::set(storage, "project_server_user", &self.remote.user);
        stored::set(storage, SERVER_PROJECT_KEY, &self.remote.project().or_else(|| self.recovery.clone()));
        stored::set(storage, "vault_url", &self.vault.url);
        stored::set(storage, "vault_name", &self.vault.vault_name);
        stored::set(storage, "vault_user", &self.vault.user);
        stored::set(storage, plugins_ui::STORAGE_KEY, &self.plugins.disabled());
        stored::set(storage, plugins_ui::FOLDERS_KEY, &self.plugins_ui.folders());
        stored::set(storage, crate::shortcuts::STORAGE_KEY, &self.editor.shortcuts.to_storage());
        stored::set(storage, crate::gestures::STORAGE_KEY, &self.editor.gestures.to_storage());
        stored::set(storage, crate::workspaces::STORAGE_KEY, &self.layouts);
        storage.set_string(crate::dock::STORAGE_KEY, crate::dock::to_json(&self.dock));
        storage.set_string(crate::ribbon::STORAGE_KEY, self.ribbon.custom.to_json());
        stored::set(storage, crate::insert_center::STORAGE_KEY, &self.insert_center);
        stored::set(storage, crate::plugin_commands::STORAGE_KEY, &self.plugin_cmds);
        stored::set(storage, crate::assistant::STORAGE_KEY, &self.assistant.settings);
        stored::set(storage, RECENT_KEY, &self.recent);
        let mut shell = self.shell.clone();
        shell.update_check = shell.updates.looks_at_start();
        shell.dirty = self.session.dirty();
        shell.closed = self.closed;
        shell.view_3d = self.panel_ui.prefs_3d;
        shell.workspace = self.workspace.key().to_string();
        shell.docks = self.docks.iter().map(|(w, t)| (w.key().to_string(), crate::dock::to_json(t))).collect();
        stored::set(storage, UI_KEY, &shell);
        stored::set(storage, openecraft_ui::language::STORAGE_KEY, &openecraft_i18n::chosen_lang().code());
    }
}

#[cfg(test)]
mod tests;
