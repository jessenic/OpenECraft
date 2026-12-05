//! Runs the commands of `crate::commands` for the ribbon, the backstage, the quick
//! access row, the context menus, the command search and the shortcuts: whether a
//! command can run now, whether a toggle is on, the entries of the menus that change
//! with the project, and the global shortcuts.

use super::*;
use crate::commands::{self, Kind};
use openecraft_core::arrange::{self, Align};
use openecraft_core::review::{MarkupKind, Pen};
use openecraft_core::{conndef, graphics, routing};
use openecraft_core::spatial::SnapKind;

impl App {
    /// Whether a command can run now.
    pub(super) fn cmd_enabled(&self, cmd: Cmd) -> bool {
        let has_sel = !self.editor.selection.is_empty();
        let pages = self.session.prj.pages.len();
        let page = self.session.page;
        // Cut, copy and paste act on the panel layout while it is the document worked in.
        if self.active_doc == Pane::LayoutView && matches!(cmd, Cmd::Cut | Cmd::Copy | Cmd::Paste) {
            return if cmd == Cmd::Paste { self.panel_ui.can_paste() } else { !self.panel_ui.selection.is_empty() };
        }
        if commands::changes_page(cmd) && !self.page_editable() {
            return false;
        }
        if self.closed && commands::needs_project(cmd) {
            return false;
        }
        match cmd {
            Cmd::Undo => self.session.history.can_undo(),
            Cmd::Redo => self.session.history.can_redo(),
            // Rotate turns the symbol to place while a placing tool is active.
            Cmd::Rotate => has_sel || matches!(self.editor.tool, Tool::Place(_) | Tool::Junction(_)),
            Cmd::Cut | Cmd::Copy | Cmd::Delete | Cmd::Mirror | Cmd::MoveBy | Cmd::MultipleCopy | Cmd::SaveSelectionAsMacro | Cmd::AutoConnectSelection => has_sel,
            Cmd::Paste => self.editor.clip.is_some(),
            Cmd::AlignCoreLabels => self.core_label_definition().is_some(),
            Cmd::Align => self.editor.selection.len() >= 2,
            Cmd::Distribute => self.editor.selection.len() >= 3,
            Cmd::PreviousPage => page > 0,
            Cmd::NextPage => page + 1 < pages,
            Cmd::MovePageUp => page > 0 && openecraft_core::sections::of_page(&self.session.prj, page - 1) == openecraft_core::sections::of_page(&self.session.prj, page),
            Cmd::MovePageDown => page + 1 < pages && openecraft_core::sections::of_page(&self.session.prj, page + 1) == openecraft_core::sections::of_page(&self.session.prj, page),
            Cmd::DeletePage => self.session.may_delete_page(page, self.page_held_by_other(page)),
            Cmd::CheckInVault => self.vault.origin.is_some() && self.vault.signed_in && !self.vault.busy(),
            Cmd::PdfInLanguage => !self.session.prj.languages.targets.is_empty(),
            Cmd::UpdateReportBlocks => !self.session.prj.report_blocks.is_empty(),
            Cmd::RenameDevice | Cmd::PartSelection => self.selected_tag().is_some(),
            Cmd::RenameCable => self.selected_cable().is_some() && self.page_editable() && !self.remote.viewer(),
            Cmd::ShowInLayout | Cmd::ShowIn3d => self.page_pick_shown() || self.selected_tag().is_some_and(|t| openecraft_core::panel::locate(&self.session.prj, &t).is_some()),
            Cmd::ShowInSchematic => !self.panel_ui.pick().is_empty(),
            Cmd::DeleteCompletely if self.active_doc == Pane::LayoutView => !self.panel_ui.selection.is_empty(),
            Cmd::DeleteCompletely => has_sel && !self.remote.viewer(),
            Cmd::Quit | Cmd::FullScreen => FileIo::has_own_window(),
            Cmd::View3dInWindow => self.own_windows,
            Cmd::GatherWindows => self.own_windows && !self.shell.windows.is_empty(),
            Cmd::CheckForUpdates => crate::updater::supported() && !self.updater.busy(),
            Cmd::InstallUpdate => matches!(self.updater.state(), crate::updater::State::Ready { .. }),
            Cmd::DownloadUpdate => matches!(self.updater.state(), crate::updater::State::Offered { .. }),
            Cmd::SkipUpdate => self.updater.skippable().is_some(),
            Cmd::PostponeUpdate => self.updater.postponable(),
            Cmd::SaveAs | Cmd::SaveAsSplit => FileIo::can_save_in_place(),
            Cmd::NextPageTab | Cmd::PreviousPageTab | Cmd::ClosePageTab => self.page_tabs.len() > 1,
            Cmd::LayoutDoorInside | Cmd::LayoutDoor | Cmd::LayoutFront => self.panel_ui.view == crate::panel_ui::View::Front && !self.panel_ui.in_room,
            Cmd::LayoutWalls => self.panel_ui.view != crate::panel_ui::View::ThreeD,
            Cmd::LayoutPlanes => self.panel_ui.view != crate::panel_ui::View::ThreeD && !self.panel_ui.in_room,
            Cmd::LayoutBusbar | Cmd::LayoutCutout | Cmd::LayoutRoutingPath | Cmd::LayoutReservation | Cmd::LayoutHeat | Cmd::LayoutNcData => !self.panel_ui.in_room,
            Cmd::LayoutPlatePlane | Cmd::LayoutPartition | Cmd::LayoutSwingFrame => !self.panel_ui.in_room,
            Cmd::LayoutWallPart | Cmd::LayoutInstallation | Cmd::LayoutFloorPart | Cmd::LayoutPipeRun | Cmd::LayoutDrawWalls | Cmd::LayoutInnerWalls | Cmd::LayoutRoomDoor | Cmd::LayoutRoomWindow | Cmd::LayoutRoomPenetration | Cmd::LayoutRoomEntry => self.panel_ui.in_room,
            Cmd::LayoutFloorPlan => self.panel_ui.in_room || self.panel_ui.site,
            Cmd::LayoutRackPart => self.session.prj.layout.enclosures.get(self.panel_ui.enclosure).is_some_and(openecraft_core::panel::is_rack),
            Cmd::LayoutBuilding => self.panel_ui.view == crate::panel_ui::View::ThreeD && self.panel_ui.in_room,
            Cmd::LayoutZones | Cmd::LayoutPaperPlan => self.panel_ui.in_room,
            Cmd::LayoutOpenWalls => self.panel_ui.view == crate::panel_ui::View::ThreeD && self.panel_ui.in_room,
            Cmd::LayoutCoversOff => openecraft_core::panel::fit::covers(&self.session.prj, None) != (0, 0),
            Cmd::LayoutDoorOpen | Cmd::LayoutFramesOpen => self.panel_ui.view == crate::panel_ui::View::ThreeD && !self.panel_ui.in_room,
            Cmd::LayoutLineup | Cmd::LayoutSite | Cmd::LayoutHideFrontWalls | Cmd::LayoutHideCeiling | Cmd::LayoutHidePvModules | Cmd::LayoutSeeThroughPv | Cmd::LayoutOpenDucts => self.panel_ui.view == crate::panel_ui::View::ThreeD,
            Cmd::SimulationPause | Cmd::SimulationReset | Cmd::SimulationExport => self.simulation.sim.running(),
            Cmd::SimulationStep => self.simulation.sim.running() && self.simulation.sim.paused,
            _ => true,
        }
    }

    /// Whether the current page can be edited by this user (no page while the
    /// simulation runs).
    pub(super) fn page_editable(&self) -> bool {
        let page = self.session.page;
        !self.simulation.sim.running() && self.session.may_edit_page(page, self.page_held_by_other(page) || self.remote.viewer())
    }

    /// Whether a toggle is on; `None` for commands that are no toggles.
    pub(super) fn cmd_checked(&self, cmd: Cmd) -> Option<bool> {
        use crate::panel_ui::View;
        if let Some(on) = self.panel_ui.view_setting(cmd) {
            return Some(on);
        }
        let tool = &self.editor.tool;
        let on = match cmd {
            Cmd::AutoConnect => self.editor.autoconnect,
            Cmd::KeepConnections => self.editor.keep_connections,
            Cmd::Route => self.editor.autoroute,
            Cmd::SnapEndpoint => self.editor.snap_kinds.has(SnapKind::Endpoint),
            Cmd::SnapMidpoint => self.editor.snap_kinds.has(SnapKind::Midpoint),
            Cmd::SnapIntersection => self.editor.snap_kinds.has(SnapKind::Intersection),
            Cmd::SnapPerpendicular => self.editor.snap_kinds.has(SnapKind::Perpendicular),
            Cmd::SnapTangent => self.editor.snap_kinds.has(SnapKind::Tangent),
            Cmd::SnapCentre => self.editor.snap_kinds.has(SnapKind::Centre),
            Cmd::Grid => self.editor.show_grid,
            Cmd::ConnectionPoints => self.editor.show_pins,
            Cmd::RevisionMarks => self.editor.show_revision_marks,
            Cmd::MacroBoxes => self.editor.show_macro_boxes,
            Cmd::WireColours => self.session.prj.wire_colors,
            Cmd::WorkspaceSchematic => self.workspace == Workspace::Schematic,
            Cmd::WorkspacePanel => self.workspace == Workspace::Panel,
            Cmd::WorkspaceWiring => self.workspace == Workspace::Wiring,
            Cmd::WorkspaceMounting => self.workspace == Workspace::Mounting,
            Cmd::WorkspaceReview => self.workspace == Workspace::Review,
            Cmd::WorkspacePreplanning => self.workspace == Workspace::Preplanning,
            Cmd::WorkspaceSimulation => self.workspace == Workspace::Simulation,
            Cmd::SimulationRun => self.simulation_wanted(),
            Cmd::SimulationPause => self.simulation.sim.running() && self.simulation.sim.paused,
            Cmd::SelectTool => *tool == Tool::Select,
            Cmd::WireTool => *tool == Tool::Wire,
            Cmd::TextTool => *tool == Tool::Text && self.editor.text_proto.is_none(),
            Cmd::ConnDefTool => *tool == Tool::ConnDef,
            Cmd::CableDefTool => *tool == Tool::CableDef,
            Cmd::StructureBoxTool => *tool == Tool::StructureBox,
            Cmd::JunctionTool => *tool == Tool::Junction(JunctionKind::Tee),
            Cmd::CornerTool => *tool == Tool::Junction(JunctionKind::Corner),
            Cmd::CrossingTool => *tool == Tool::Junction(JunctionKind::Crossing),
            Cmd::BridgeTool => *tool == Tool::Junction(JunctionKind::Bridge),
            Cmd::LineTool => *tool == Tool::Line,
            Cmd::RectTool => *tool == Tool::Rect,
            Cmd::DeviceBoxTool => *tool == Tool::DeviceBox,
            Cmd::DeviceConnectionTool => *tool == Tool::Place(openecraft_core::symbols::DEVICE_POINT),
            Cmd::CircleTool => *tool == Tool::Circle,
            Cmd::EllipseTool => *tool == Tool::Ellipse,
            Cmd::ArcTool => *tool == Tool::Arc,
            Cmd::PolylineTool => *tool == Tool::Polyline,
            Cmd::PolygonTool => *tool == Tool::Polygon,
            Cmd::CommentTool => *tool == Tool::Comment,
            Cmd::DimAligned => *tool == Tool::Dimension(DimKind::Aligned),
            Cmd::DimHorizontal => *tool == Tool::Dimension(DimKind::Horizontal),
            Cmd::DimVertical => *tool == Tool::Dimension(DimKind::Vertical),
            Cmd::LayoutSelect => self.panel_ui.tool == crate::panel_ui::Tool::Select,
            Cmd::LayoutRail => self.panel_ui.tool == crate::panel_ui::Tool::Rail,
            Cmd::LayoutDuct => self.panel_ui.tool == crate::panel_ui::Tool::Duct,
            Cmd::LayoutBusbar => self.panel_ui.tool == crate::panel_ui::Tool::Busbar,
            Cmd::LayoutCutout => self.panel_ui.tool == crate::panel_ui::Tool::Cutout,
            Cmd::LayoutPlatePlane => self.panel_ui.tool == crate::panel_ui::Tool::Plane(openecraft_core::panel::PlaneKind::Plate),
            Cmd::LayoutPartition => self.panel_ui.tool == crate::panel_ui::Tool::Plane(openecraft_core::panel::PlaneKind::Partition),
            Cmd::LayoutSwingFrame => self.panel_ui.tool == crate::panel_ui::Tool::Plane(openecraft_core::panel::PlaneKind::SwingFrame),
            Cmd::LayoutRoutingPath => self.panel_ui.tool == crate::panel_ui::Tool::RoutingPath,
            Cmd::LayoutReservation => self.panel_ui.tool == crate::panel_ui::Tool::Reservation,
            Cmd::LayoutPipeRun => self.panel_ui.tool == crate::panel_ui::Tool::PipeRun,
            Cmd::LayoutFront => self.panel_ui.view == View::Front && self.panel_ui.face == openecraft_core::panel::Face::Plate,
            Cmd::LayoutDoor => self.panel_ui.view == View::Front && self.panel_ui.face == openecraft_core::panel::Face::Door && !self.panel_ui.door_inside,
            Cmd::LayoutDoorInside => self.panel_ui.view == View::Front && self.panel_ui.face == openecraft_core::panel::Face::Door && self.panel_ui.door_inside,
            Cmd::Layout3d => self.panel_ui.view == View::ThreeD,
            Cmd::LayoutFloorPlan => self.panel_ui.view == View::Plan,
            Cmd::LayoutDrawWalls => self.panel_ui.tool == crate::panel_ui::Tool::Walls,
            Cmd::LayoutPlotBoundary => self.panel_ui.site && self.panel_ui.site_tool == crate::panel_ui::SiteTool::Boundary,
            Cmd::LayoutReferencePoint => self.panel_ui.site && self.panel_ui.site_tool == crate::panel_ui::SiteTool::Reference,
            Cmd::LayoutMeasure => self.panel_ui.site && self.panel_ui.site_tool == crate::panel_ui::SiteTool::Measure,
            Cmd::LayoutMoveBuildings => self.panel_ui.site && self.panel_ui.site_tool == crate::panel_ui::SiteTool::Move,
            Cmd::LayoutInnerWalls => self.panel_ui.tool == crate::panel_ui::Tool::InnerWalls,
            Cmd::LayoutRoomDoor => self.panel_ui.tool == crate::panel_ui::Tool::Opening(openecraft_core::panel::Opening::Door),
            Cmd::LayoutRoomWindow => self.panel_ui.tool == crate::panel_ui::Tool::Opening(openecraft_core::panel::Opening::Window),
            Cmd::LayoutRoomPenetration => self.panel_ui.tool == crate::panel_ui::Tool::Opening(openecraft_core::panel::Opening::Penetration),
            Cmd::LayoutRoomEntry => self.panel_ui.tool == crate::panel_ui::Tool::Opening(openecraft_core::panel::Opening::Entry),
            Cmd::LayoutCoversOff => matches!(openecraft_core::panel::fit::covers(&self.session.prj, None), (0, off) if off > 0),
            Cmd::WiringMode => !self.mounting_ui.active,
            Cmd::MountingMode => self.mounting_ui.active,
            Cmd::TabletMode => self.shell.tablet(),
            Cmd::CrossSelect => self.shell.cross_select,
            _ => return None,
        };
        Some(on)
    }

    /// The device tag of the selected symbol.
    pub(super) fn selected_tag(&self) -> Option<String> {
        let page = self.session.prj.pages.get(self.session.page)?;
        page.symbols.iter().find(|s| self.editor.selection.contains(&s.id) && !s.tag.is_empty()).map(|s| s.tag.clone())
    }

    /// Undoes `k` steps and analyses the project again at once: the panes drawn later in
    /// this frame (the circuits of the buildings pane) must not read the netlist of the
    /// state before, whose symbols may be gone. The device index is built by the next
    /// frame: `ui` holds it meanwhile and puts it back at the end of this one.
    pub(super) fn undo(&mut self, k: usize) {
        self.editor.cancel();
        for _ in 0..k {
            self.session.undo();
        }
        self.session.refresh_analysis(&self.plugins);
    }

    /// Redoes a step, analysed at once like [`Self::undo`].
    pub(super) fn redo(&mut self) {
        self.editor.cancel();
        self.session.redo();
        self.session.refresh_analysis(&self.plugins);
    }

    /// Runs a command.
    #[allow(clippy::too_many_lines)]
    pub(super) fn run(&mut self, ctx: &egui::Context, cmd: Cmd) {
        if !self.cmd_enabled(cmd) {
            return;
        }
        // From a docked pane (a context menu): once the panes are back in the dock.
        if self.in_dock {
            self.deferred.push(super::Deferred::Cmd(cmd));
            return;
        }
        let def = commands::def(cmd);
        if let Some(pane) = def.pane {
            self.backstage = None;
            if matches!(pane, Pane::LayoutSpaces | Pane::LayoutView | Pane::LayoutProperties) && self.workspace.is_workshop() {
                self.set_workspace(Workspace::Panel);
            }
            self.show_pane(pane);
            return;
        }
        if commands::acts_in_layout_view(cmd) && !self.workspace.is_workshop() {
            if self.pane_shown(Pane::LayoutView) {
                self.show_pane(Pane::LayoutView);
            } else {
                self.set_workspace(Workspace::Panel);
            }
        }
        if def.kind == Kind::Menu {
            // Menus open in the ribbon; from the command search, a key or a key tip
            // their entries open in a small window.
            self.search.menu = Some(cmd);
            return;
        }
        let replaces = matches!(cmd, Cmd::NewProject | Cmd::CloseProject | Cmd::NewFromTemplateFile | Cmd::OpenDemo | Cmd::Open | Cmd::ImportProject)
            || (cmd == Cmd::OpenExample && self.pending_example.is_some());
        if replaces {
            self.request_replace(ctx, Replace::Cmd(cmd));
        } else {
            self.exec(ctx, cmd);
        }
    }

    /// Runs a command without asking (`run` asked before one that replaces the project).
    #[allow(clippy::too_many_lines)]
    pub(super) fn exec(&mut self, ctx: &egui::Context, cmd: Cmd) {
        if self.panel_ui.toggle_view_setting(cmd) {
            return;
        }
        let page = self.session.page;
        match cmd {
            // ------------------------------------------------------------ file
            Cmd::Backstage => self.backstage = if self.backstage.is_some() { None } else { Some(crate::ribbon::Page::Start) },
            Cmd::StartPage => self.backstage = Some(crate::ribbon::Page::Start),
            Cmd::NewProject => self.replace_project(self.new_project(), None),
            Cmd::CloseProject => self.close_project(),
            Cmd::ProjectWizard => {
                self.backstage = None;
                self.wizard_ui.open(self.session.prj.grid.profiles.clone());
            }
            Cmd::NewFromTemplateFile => self.io.open(ctx, Purpose::ProjectTemplate),
            Cmd::OpenDemo => self.replace_project(sample::demo_project(), None),
            Cmd::OpenExample => match self.pending_example.take().and_then(|key| sample::example(key).map(|prj| (key, prj))) {
                Some((key, prj)) => {
                    self.replace_project(prj, None);
                    self.example = Some(key);
                }
                // Without a chosen example: File › Start lists them.
                None => self.backstage = Some(crate::ribbon::Page::Start),
            },
            Cmd::Open => self.io.open(ctx, Purpose::Project),
            Cmd::ImportProject => self.io.open(ctx, Purpose::ImportProject),
            Cmd::Save => self.save(ctx, false),
            Cmd::SaveAs => self.save(ctx, true),
            Cmd::SaveAsSplit => self.save_split(ctx),
            Cmd::SaveAsProjectTemplate => self.save_as_template(),
            Cmd::ShareLink => self.copy_share_link(ctx),
            Cmd::CheckInVault => self.check_in_project(),
            Cmd::ImportDrawing => self.io.open(ctx, Purpose::Drawing),
            Cmd::ImportKicadBoard => self.io.open(ctx, Purpose::KicadBoard),
            Cmd::ImportSettings => self.io.open(ctx, Purpose::SettingsScheme),
            Cmd::ExportSettings => {
                let json = openecraft_core::settings_scheme::export(&self.session.prj);
                self.export(ctx, "settings_scheme.json".into(), (tr("Settings scheme (JSON)"), "json"), json);
            }
            Cmd::ImportParts => self.io.open(ctx, Purpose::Parts),
            Cmd::ImportMacros => self.io.open(ctx, Purpose::Macros),
            Cmd::ImportSymbols => self.io.open(ctx, Purpose::Symbols),
            Cmd::ImportPageTemplates => self.io.open(ctx, Purpose::PageTemplates),
            Cmd::PrintAll | Cmd::PrintPage => {
                let sel: Vec<usize> = if cmd == Cmd::PrintAll { (0..self.session.prj.pages.len()).collect() } else { vec![page] };
                let html = openecraft_core::svg::print_document_pages(&self.session.prj, &self.session.analysis, &sel);
                if let Err(e) = openecraft_ui::io::print_html(&html) {
                    self.notify_error(ctx, tr_fmt!("Printing failed: {}", e));
                }
            }
            Cmd::ProjectProperties => self.show_project = true,
            Cmd::Settings => self.settings.open(),
            Cmd::Tutorial => self.help_chapter(1),
            Cmd::About => self.help_about(),
            Cmd::VersionHistory => self.help_version(None),
            Cmd::Legal => self.help_legal(),
            Cmd::ReportBug => self.report_bug(),
            Cmd::CheckForUpdates => self.check_for_updates(ctx),
            Cmd::InstallUpdate => self.restart_to_update(ctx),
            Cmd::DownloadUpdate => self.download_update(ctx),
            Cmd::SkipUpdate => self.skip_update(ctx),
            Cmd::PostponeUpdate => self.postpone_update(ctx),
            Cmd::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            // ------------------------------------------------------------ home
            Cmd::Cut if self.active_doc == Pane::LayoutView => self.panel_ui.cut_selection(ctx, &mut self.session.prj),
            Cmd::Copy if self.active_doc == Pane::LayoutView => self.panel_ui.copy_selection(ctx, &self.session.prj),
            Cmd::Paste if self.active_doc == Pane::LayoutView => self.panel_ui.paste(),
            Cmd::Cut | Cmd::Copy => {
                let items = self.editor.items(&self.session.prj, page);
                let mut clip = ops::copy(&self.session.prj.pages[page], &items);
                clip.include_project_data(&self.session.prj);
                ctx.copy_text(clip.to_text());
                self.editor.clip = Some(clip);
                if cmd == Cmd::Cut {
                    ops::delete(&mut self.session.prj.pages[page], &items);
                    self.editor.selection.clear();
                }
            }
            Cmd::Paste => {
                if let Some(clip) = self.editor.clip.clone() {
                    let at = self.editor.paste_point();
                    self.editor.selection = ops::paste(&mut self.session.prj, page, &clip, at);
                    self.editor.set_tool(Tool::Select);
                    let n = self.editor.selection.len();
                    self.notify(ctx, super::counted(n, tr("1 object pasted"), tr_fmt!("{} objects pasted", n)));
                }
            }
            Cmd::MultipleCopy => self.arrange_ui.show_copy = true,
            Cmd::MoveBy => self.arrange_ui.show_move = true,
            Cmd::AlignCoreLabels => self.start_core_label_alignment(),
            Cmd::NewSchematicPage => self.add_page(PageKind::Schematic),
            Cmd::NewSubPage => {
                let at = ops::add_subpage(&mut self.session.prj, page);
                self.goto(at, 0);
            }
            Cmd::NewDocumentPage => {
                self.pages_ui.replace_document = None;
                self.io.open(ctx, Purpose::Document);
            }
            Cmd::NewSection => self.new_section(),
            Cmd::RenumberPages => self.numbering_ui.show_pages = true,
            Cmd::SortPages => {
                let id = self.session.prj.pages[page].id;
                if openecraft_core::page_tree::sort_pages(&mut self.session.prj) {
                    self.session.page = self.session.prj.pages.iter().position(|p| p.id == id).unwrap_or(0);
                    self.notify(ctx, tr("Pages sorted by designation"));
                } else {
                    self.notify(ctx, tr("The pages are already in the order of their designation"));
                }
            }
            Cmd::MovePageUp => self.session.page = ops::move_page(&mut self.session.prj, page, page - 1),
            Cmd::MovePageDown => self.session.page = ops::move_page(&mut self.session.prj, page, page + 1),
            // A page with contents is deleted after the confirmation (`delete_page_window`).
            Cmd::DeletePage if self.session.page_items(page) > 0 => self.confirm_delete_page = Some(self.session.prj.pages[page].id),
            Cmd::DeletePage => self.delete_page(ctx, page),
            Cmd::SavePageAsTemplate => self.open_save_template(),
            Cmd::Undo => self.undo(1),
            Cmd::Redo => self.redo(),
            Cmd::Delete => {
                let items = self.editor.items(&self.session.prj, page);
                ops::delete(&mut self.session.prj.pages[page], &items);
                self.editor.selection.clear();
            }
            Cmd::DeleteCompletely => self.delete_completely(ctx),
            Cmd::Rotate => {
                if matches!(self.editor.tool, Tool::Place(_)) {
                    self.editor.place_rot = (self.editor.place_rot + 1) % 4;
                } else if matches!(self.editor.tool, Tool::Junction(_)) {
                    self.editor.symbol_proto.turn();
                } else {
                    let items = self.editor.items(&self.session.prj, page);
                    routing::rotate(&mut self.session.prj, page, &items);
                }
            }
            Cmd::Mirror => {
                if matches!(self.editor.tool, Tool::Place(_)) {
                    self.editor.place_mirror = !self.editor.place_mirror;
                } else {
                    let items = self.editor.items(&self.session.prj, page);
                    routing::mirror(&mut self.session.prj, page, &items);
                }
            }
            Cmd::Find => self.find_ui.open = true,
            Cmd::CommandSearch => self.search.open(),
            Cmd::CommandLine => self.search.line_focus = true,
            Cmd::SelectAll => {
                let pg = &self.session.prj.pages[page];
                self.editor.selection = ops::all_ids(pg).into_iter().filter(|id| graphics::item_layer(pg, *id).is_none_or(|l| !graphics::locked(&self.session.prj, l))).collect();
            }
            Cmd::SelectTool => self.set_tool(Tool::Select),
            // ------------------------------------------------------------ insert
            Cmd::PathFunctionText => {
                self.set_tool(Tool::Text);
                self.editor.text_proto = Some(TextItem { text: "Function text".into(), path_function: true, ..Default::default() });
            }
            Cmd::WireTool => self.set_tool(Tool::Wire),
            Cmd::TextTool => self.set_tool(Tool::Text),
            Cmd::ConnDefTool => self.set_tool(Tool::ConnDef),
            Cmd::CableDefTool => self.set_tool(Tool::CableDef),
            Cmd::StructureBoxTool => self.set_tool(Tool::StructureBox),
            Cmd::JunctionTool => self.set_tool(Tool::Junction(JunctionKind::Tee)),
            Cmd::CornerTool => self.set_tool(Tool::Junction(JunctionKind::Corner)),
            Cmd::CrossingTool => self.set_tool(Tool::Junction(JunctionKind::Crossing)),
            Cmd::BridgeTool => self.set_tool(Tool::Junction(JunctionKind::Bridge)),
            Cmd::InterruptionPoint => self.set_tool(Tool::Place("intr")),
            Cmd::PotentialPoint => self.set_tool(Tool::Place("pot")),
            Cmd::DeviceBoxTool => self.set_tool(Tool::DeviceBox),
            Cmd::DeviceConnectionTool => self.set_tool(Tool::Place(openecraft_core::symbols::DEVICE_POINT)),
            Cmd::InsertMacro => self.show_pane(Pane::Tool(ToolPane::Macros)),
            Cmd::SaveSelectionAsMacro => self.save_as_macro(false),
            Cmd::SavePageAsMacro => self.save_as_macro(true),
            Cmd::LineTool => self.set_tool(Tool::Line),
            Cmd::RectTool => self.set_tool(Tool::Rect),
            Cmd::CircleTool => self.set_tool(Tool::Circle),
            Cmd::EllipseTool => self.set_tool(Tool::Ellipse),
            Cmd::ArcTool => self.set_tool(Tool::Arc),
            Cmd::PolylineTool => self.set_tool(Tool::Polyline),
            Cmd::PolygonTool => self.set_tool(Tool::Polygon),
            Cmd::InsertImage => self.io.open(ctx, Purpose::Image),
            Cmd::DimAligned => self.set_tool(Tool::Dimension(DimKind::Aligned)),
            Cmd::DimHorizontal => self.set_tool(Tool::Dimension(DimKind::Horizontal)),
            Cmd::DimVertical => self.set_tool(Tool::Dimension(DimKind::Vertical)),
            Cmd::CommentTool => self.set_tool(Tool::Comment),
            // ------------------------------------------------------------ edit
            Cmd::AutoConnect => self.editor.autoconnect = !self.editor.autoconnect,
            Cmd::SnapEndpoint => self.editor.snap_kinds = self.editor.snap_kinds.toggled(SnapKind::Endpoint),
            Cmd::SnapMidpoint => self.editor.snap_kinds = self.editor.snap_kinds.toggled(SnapKind::Midpoint),
            Cmd::SnapIntersection => self.editor.snap_kinds = self.editor.snap_kinds.toggled(SnapKind::Intersection),
            Cmd::SnapPerpendicular => self.editor.snap_kinds = self.editor.snap_kinds.toggled(SnapKind::Perpendicular),
            Cmd::SnapTangent => self.editor.snap_kinds = self.editor.snap_kinds.toggled(SnapKind::Tangent),
            Cmd::SnapCentre => self.editor.snap_kinds = self.editor.snap_kinds.toggled(SnapKind::Centre),
            Cmd::KeepConnections => self.editor.keep_connections = !self.editor.keep_connections,
            Cmd::Route => {
                self.editor.autoroute = !self.editor.autoroute;
                self.editor.cancel();
            }
            Cmd::AutoConnectSelection => {
                let n = routing::apply_autoconnect(&mut self.session.prj, page, &self.editor.selection);
                self.notify(ctx, super::counted(n, tr("1 connection drawn automatically"), tr_fmt!("{} connections drawn automatically", n)));
            }
            Cmd::JoinCollinear => {
                let symbols = self.session.prj.symbol_table();
                let n = routing::merge_collinear(&symbols, &mut self.session.prj.pages[page]);
                self.editor.selection.clear();
                self.notify(ctx, tr_fmt!("{} wire pieces joined", n));
            }
            Cmd::ApplyConnDefs => {
                let n = conndef::apply_all(&mut self.session.prj);
                self.notify(ctx, tr_fmt!("{} wires changed", n));
            }
            Cmd::Properties => self.open_properties(ctx),
            Cmd::RenameCable => {
                if let Some(id) = self.selected_cable() { self.open_cable_rename(id); }
            }
            Cmd::RenameDevice => {
                if let Some(tag) = self.selected_tag() {
                    self.rename_device = Some((tag.clone(), tag));
                }
            }
            Cmd::PartSelection => {
                if let Some(tag) = self.selected_tag() {
                    self.parts_ui.select_for(&tag);
                }
            }
            Cmd::ShowInLayout | Cmd::ShowIn3d => {
                if self.page_pick().is_empty() {
                    if let Some(tag) = self.selected_tag() {
                        self.focus_device(&tag, cmd == Cmd::ShowIn3d);
                    }
                } else {
                    self.show_selection_in_layout(cmd == Cmd::ShowIn3d);
                }
            }
            Cmd::ShowInSchematic => self.show_selection_in_schematic(ctx),
            Cmd::CrossSelect => {
                self.shell.cross_select = !self.shell.cross_select;
                self.notify(ctx, if self.shell.cross_select { tr("Cross-select mode on: the schematic and the panel layout select the same") } else { tr("Cross-select mode off") });
            }
            // ------------------------------------------------------------ view
            Cmd::FitPage => self.editor.fit_pending = true,
            Cmd::ZoomActual => self.editor.zoom_center(crate::editor::ZOOM_ACTUAL / self.editor.zoom),
            Cmd::ZoomIn => self.editor.zoom_center(1.25),
            Cmd::ZoomOut => self.editor.zoom_center(0.8),
            Cmd::PreviousPage => self.goto(page - 1, 0),
            Cmd::NextPage => self.goto(page + 1, 0),
            Cmd::NextPane | Cmd::PreviousPane => self.cycle_pane(cmd == Cmd::NextPane),
            Cmd::NextPageTab | Cmd::PreviousPageTab => self.cycle_page_tab(cmd == Cmd::NextPageTab),
            Cmd::ClosePageTab => {
                if let Some(id) = self.session.prj.pages.get(page).map(|p| p.id) {
                    self.close_page_tab(id);
                }
            }
            Cmd::Grid => self.editor.show_grid = !self.editor.show_grid,
            Cmd::ConnectionPoints => self.editor.show_pins = !self.editor.show_pins,
            Cmd::RevisionMarks => self.editor.show_revision_marks = !self.editor.show_revision_marks,
            Cmd::MacroBoxes => self.editor.show_macro_boxes = !self.editor.show_macro_boxes,
            Cmd::WireColours => self.session.prj.wire_colors = !self.session.prj.wire_colors,
            Cmd::WorkspaceSchematic => self.set_workspace(Workspace::Schematic),
            Cmd::WorkspacePanel => self.set_workspace(Workspace::Panel),
            Cmd::WorkspaceWiring => self.set_workspace(Workspace::Wiring),
            Cmd::WorkspaceMounting => self.set_workspace(Workspace::Mounting),
            Cmd::WorkspaceReview => self.set_workspace(Workspace::Review),
            Cmd::WorkspacePreplanning => self.set_workspace(Workspace::Preplanning),
            Cmd::WorkspaceSimulation => self.set_workspace(Workspace::Simulation),
            Cmd::SaveWorkspace => self.layout_name = Some(String::new()),
            Cmd::ResetLayout => self.reset_layout(),
            Cmd::View3dInWindow => {
                if self.workspace.is_workshop() {
                    self.set_workspace(Workspace::Panel);
                }
                self.panel_ui.view = crate::panel_ui::View::ThreeD;
                self.open_in_window(Pane::LayoutView);
            }
            Cmd::PageBeside3d => {
                if self.workspace.is_workshop() {
                    self.set_workspace(Workspace::Panel);
                }
                self.panel_ui.view = crate::panel_ui::View::ThreeD;
                self.floating.retain(|p| !matches!(p, Pane::Page | Pane::LayoutView));
                self.shell.windows.back(&mut self.dock, Pane::LayoutView);
                crate::dock::side_by_side(&mut self.dock, Pane::Page, Pane::LayoutView);
                self.active_doc = Pane::Page;
            }
            Cmd::GatherWindows => self.gather_windows(ctx),
            Cmd::FullScreen => self.toggle_full_screen(ctx),
            Cmd::MinimizeRibbon => self.shell.ribbon_minimized = !self.shell.ribbon_minimized,
            // ------------------------------------------------------------ engineering
            Cmd::DeviceNumbering => self.numbering_ui.show_devices = true,
            Cmd::WireNumbering => self.settings.open_at(settings_ui::Node::WireNumbering),
            Cmd::UpdateReportBlocks => self.generate_report_blocks(ctx),
            Cmd::CheckSettings => self.settings.open_at(settings_ui::Node::Checks),
            Cmd::CrossReferences => self.settings.open_at(settings_ui::Node::CrossReferences),
            Cmd::WireCrossings => self.settings.open_at(settings_ui::Node::Wires),
            Cmd::Marking => self.settings.open_at(settings_ui::Node::Marking),
            Cmd::Shortcuts => self.settings.open_at(settings_ui::Node::Shortcuts),
            Cmd::CustomizeRibbon => self.settings.open_at(settings_ui::Node::Ribbon),
            // ------------------------------------------------------------ layout space
            Cmd::NewEnclosure => {
                self.set_workspace(Workspace::Panel);
                self.panel_ui.new_enclosure_dialog(&self.session.prj, &self.parts_db);
            }
            Cmd::LayoutFloorPlan => self.panel_ui.floor_plan(),
            Cmd::LayoutDrawWalls => self.panel_ui.choose_tool(crate::panel_ui::Tool::Walls),
            Cmd::LayoutPlotBoundary | Cmd::LayoutReferencePoint | Cmd::LayoutMeasure | Cmd::LayoutMoveBuildings => {
                self.set_workspace(Workspace::Panel);
                let tool = match cmd {
                    Cmd::LayoutPlotBoundary => crate::panel_ui::SiteTool::Boundary,
                    Cmd::LayoutReferencePoint => crate::panel_ui::SiteTool::Reference,
                    Cmd::LayoutMoveBuildings => crate::panel_ui::SiteTool::Move,
                    _ => crate::panel_ui::SiteTool::Measure,
                };
                self.panel_ui.choose_site_tool(tool);
            }
            Cmd::LayoutInnerWalls => self.panel_ui.choose_tool(crate::panel_ui::Tool::InnerWalls),
            Cmd::LayoutRoomDoor => self.panel_ui.choose_tool(crate::panel_ui::Tool::Opening(openecraft_core::panel::Opening::Door)),
            Cmd::LayoutRoomWindow => self.panel_ui.choose_tool(crate::panel_ui::Tool::Opening(openecraft_core::panel::Opening::Window)),
            Cmd::LayoutRoomPenetration => self.panel_ui.choose_tool(crate::panel_ui::Tool::Opening(openecraft_core::panel::Opening::Penetration)),
            Cmd::LayoutRoomEntry => self.panel_ui.choose_tool(crate::panel_ui::Tool::Opening(openecraft_core::panel::Opening::Entry)),
            Cmd::NewRoom => {
                self.set_workspace(Workspace::Panel);
                self.panel_ui.new_room(&mut self.session.prj);
            }
            Cmd::LayoutSelect => self.panel_ui.choose_tool(crate::panel_ui::Tool::Select),
            Cmd::LayoutRail => self.panel_ui.choose_tool(crate::panel_ui::Tool::Rail),
            Cmd::LayoutDuct => self.panel_ui.choose_tool(crate::panel_ui::Tool::Duct),
            Cmd::LayoutBusbar => self.panel_ui.choose_tool(crate::panel_ui::Tool::Busbar),
            Cmd::LayoutCutout => self.panel_ui.choose_tool(crate::panel_ui::Tool::Cutout),
            Cmd::LayoutPlatePlane => self.panel_ui.choose_tool(crate::panel_ui::Tool::Plane(openecraft_core::panel::PlaneKind::Plate)),
            Cmd::LayoutPartition => self.panel_ui.choose_tool(crate::panel_ui::Tool::Plane(openecraft_core::panel::PlaneKind::Partition)),
            Cmd::LayoutSwingFrame => self.panel_ui.choose_tool(crate::panel_ui::Tool::Plane(openecraft_core::panel::PlaneKind::SwingFrame)),
            Cmd::LayoutRoutingPath => self.panel_ui.choose_tool(crate::panel_ui::Tool::RoutingPath),
            Cmd::LayoutReservation => self.panel_ui.choose_tool(crate::panel_ui::Tool::Reservation),
            Cmd::LayoutPipeRun => self.panel_ui.choose_tool(crate::panel_ui::Tool::PipeRun),
            Cmd::LayoutFront => self.panel_ui.front_face(openecraft_core::panel::Face::Plate, false),
            Cmd::LayoutDoor => self.panel_ui.front_face(openecraft_core::panel::Face::Door, false),
            Cmd::LayoutDoorInside => self.panel_ui.front_face(openecraft_core::panel::Face::Door, true),
            Cmd::Layout3d => {
                use crate::panel_ui::View;
                self.panel_ui.view = if self.panel_ui.view == View::ThreeD { View::Front } else { View::ThreeD };
            }
            Cmd::LayoutCoversOff => {
                // All off while one is fitted, otherwise all fitted again.
                let (on, _) = openecraft_core::panel::fit::covers(&self.session.prj, None);
                let n = openecraft_core::panel::fit::set_covers(&mut self.session.prj, None, on == 0);
                self.notify(ctx, if on == 0 { tr_fmt!("{} plastic covers fitted", n) } else { tr_fmt!("{} plastic covers taken off", n) });
            }
            Cmd::LayoutFit => self.panel_ui.fit(),
            Cmd::LayoutReports => {
                self.report_kind = ReportKind::PanelWiring.into();
                self.show_pane(Pane::Tool(ToolPane::Reports));
            }
            Cmd::LayoutMountingPage | Cmd::LayoutDrillingPage => {
                if let Some(e) = self.session.prj.layout.enclosures.get(self.panel_ui.enclosure) {
                    let id = e.id;
                    self.add_page(if cmd == Cmd::LayoutMountingPage { PageKind::Mounting(id) } else { PageKind::Drilling(id) });
                    self.set_workspace(Workspace::Schematic);
                }
            }
            // ------------------------------------------------------------ wiring
            Cmd::WiringMode => {
                self.mounting_ui.active = false;
                if self.workspace == Workspace::Mounting {
                    self.set_workspace(Workspace::Wiring);
                }
            }
            Cmd::MountingMode => {
                self.mounting_ui.active = true;
                if self.workspace == Workspace::Wiring {
                    self.set_workspace(Workspace::Mounting);
                }
            }
            Cmd::WiringExport => {
                if self.mounting_ui.active {
                    self.mounting_ui.export = true;
                } else {
                    self.wiring_ui.export = true;
                }
            }
            Cmd::TabletMode => {
                let on = !self.shell.tablet();
                self.shell.set_tablet(on);
            }
            // ------------------------------------------------------------ simulation
            Cmd::SimulationRun => self.simulation_toggle(),
            Cmd::SimulationPause => self.simulation.sim.paused = !self.simulation.sim.paused,
            Cmd::SimulationStep => self.simulation.sim.step(),
            Cmd::SimulationReset => {
                let paused = self.simulation.sim.paused;
                self.simulation_start();
                self.simulation.sim.paused = paused;
            }
            _ => {}
        }
    }

    /// Deletes page `page` (undo brings it back).
    pub(super) fn delete_page(&mut self, ctx: &egui::Context, page: usize) {
        match ops::delete_page(&mut self.session.prj, page) {
            Ok(_) => {
                self.session.page = page.min(self.session.prj.pages.len() - 1);
                self.editor.selection.clear();
            }
            Err(e) => self.notify_error(ctx, tr(e)),
        }
    }

    /// Sets a tool of the page editor and brings the page to the front.
    pub(super) fn set_tool(&mut self, tool: Tool) {
        let symbol_tool = matches!(tool, Tool::Junction(_));
        self.editor.set_tool(tool);
        if crate::dock::find(&self.dock, Pane::Page).is_some() || self.workspace.is_workshop() {
            self.show_pane(Pane::Page);
        } else {
            self.set_workspace(Workspace::Schematic);
        }
        if symbol_tool {
            self.show_symbol_tool_properties();
        }
        self.backstage = None;
    }

    /// The menu of a menu command (ribbon, context menus).
    #[allow(clippy::too_many_lines)]
    pub(super) fn cmd_menu(&mut self, ui: &mut egui::Ui, cmd: Cmd) {
        let ctx = ui.ctx().clone();
        let page = self.session.page;
        if commands::changes_page(cmd) && !self.page_editable() {
            ui.weak(tr("The page is read only"));
            return;
        }
        match cmd {
            Cmd::SimulationSpeed => self.simulation_speed_menu(ui),
            Cmd::SimulationExport => self.simulation_export_menu(ui),
            Cmd::NewPage => {
                for (label, kind) in [
                    (tr("New schematic page"), PageKind::Schematic),
                    (tr("New cover sheet"), PageKind::Cover),
                    (tr("New overview page"), PageKind::Overview),
                    (tr("New graphics page"), PageKind::Graphic),
                ] {
                    if ui.button(label).clicked() {
                        self.add_page(kind);
                        ui.close();
                    }
                }
                for c in [Cmd::NewSubPage, Cmd::NewDocumentPage] {
                    self.cmd_button(ui, c);
                }
                ui.menu_button(tr("New page from template"), |ui| {
                    for t in openecraft_core::page_templates::all(&self.session.prj) {
                        if ui.button(openecraft_core::page_templates::display_name(&t.name)).on_hover_text(t.kind.label()).clicked() {
                            self.insert_template(&t);
                            ui.close();
                        }
                    }
                });
                ui.menu_button(tr("New report page"), |ui| {
                    for (k, title) in self.report_list("") {
                        if ui.button(title).clicked() {
                            self.add_page(PageKind::Report(k));
                            ui.close();
                        }
                    }
                });
                for (menu, kind) in [(tr("New mounting layout page"), PageKind::Mounting as fn(u64) -> PageKind), (tr("New drilling pattern page"), PageKind::Drilling)] {
                    ui.menu_button(menu, |ui| {
                        let encs: Vec<(u64, String)> = self.session.prj.layout.enclosures.iter().map(|e| (e.id, e.name.clone())).collect();
                        for (id, name) in encs {
                            if ui.button(name).clicked() {
                                self.add_page(kind(id));
                                ui.close();
                            }
                        }
                        if self.session.prj.layout.enclosures.is_empty() {
                            ui.weak(tr("Create an enclosure in the panel layout first."));
                        }
                    });
                }
                // The floor plan of a level of a building as a page: drawn from its rooms,
                // and what is dragged on the page moves in the layout.
                ui.menu_button(tr("New installation plan page"), |ui| {
                    let levels = openecraft_core::installation::plan_levels(&self.session.prj);
                    let mut buildings: Vec<String> = levels.iter().map(|l| l.building.clone()).collect();
                    buildings.dedup();
                    for building in &buildings {
                        let of: Vec<_> = levels.iter().filter(|l| &l.building == building).collect();
                        for l in &of {
                            if ui.button(format!("{} {}", l.building, l.level)).clicked() {
                                self.add_page(PageKind::InstallationPlan(l.id));
                                ui.close();
                            }
                        }
                        if of.len() > 1 && ui.button(tr_fmt!("All levels of {}", building)).on_hover_text(tr("A page for every level that has none yet")).clicked() {
                            self.add_plan_pages(&ctx, building);
                            ui.close();
                        }
                    }
                    if levels.is_empty() {
                        ui.weak(tr("Create a building with rooms in the layout first."));
                    }
                });
            }
            Cmd::Align => {
                for a in Align::ALL {
                    if ui.button(super::arrange_ui::align_title(a)).clicked() {
                        arrange::align(&mut self.session.prj, page, &self.editor.selection, a);
                        ui.close();
                    }
                }
            }
            Cmd::Distribute => {
                for (label, horizontal) in [(tr("Horizontally"), true), (tr("Vertically"), false)] {
                    if ui.button(label).clicked() {
                        arrange::distribute(&mut self.session.prj, page, &self.editor.selection, horizontal);
                        ui.close();
                    }
                }
            }
            Cmd::SpecialText => {
                ui.label(RichText::new(tr("Special text: project and page properties such as {page} or {prop:Name} are filled in when the page is drawn")).weak());
                for (ph, meaning) in openecraft_core::forms::PLACEHOLDERS.iter().filter(|(ph, _)| *ph != "{{ }}") {
                    if ui.button(format!("{}  {}", tr(meaning), ph)).clicked() {
                        self.set_tool(Tool::Text);
                        self.editor.text_proto = Some(TextItem { text: (*ph).to_string(), ..Default::default() });
                        ui.close();
                    }
                }
            }
            Cmd::Markup => {
                let tool = self.editor.tool.clone();
                for pen in [Pen::Red, Pen::Green] {
                    ui.label(RichText::new(pen.title()).color(super::review_ui::pen_color(pen)).strong());
                    for kind in MarkupKind::ALL {
                        let t = Tool::Markup(kind, pen);
                        if ui.selectable_label(tool == t, RichText::new(kind.title()).color(super::review_ui::pen_color(pen))).clicked() {
                            self.review_ui.pen = pen;
                            self.set_tool(t);
                            ui.close();
                        }
                    }
                }
            }
            Cmd::ActiveLayer => {
                ui.selectable_value(&mut self.editor.active_layer, String::new(), tr("(default)"));
                for n in graphics::layer_names(&self.session.prj).into_iter().filter(|n| !n.is_empty()) {
                    let usable = crate::editor::layer_usable(&self.session.prj, &n);
                    ui.add_enabled_ui(usable, |ui| ui.selectable_value(&mut self.editor.active_layer, n.clone(), n))
                        .inner
                        .on_disabled_hover_text(tr("A hidden or locked layer cannot take new items"));
                }
                ui.separator();
                self.cmd_button(ui, Cmd::LayersPane);
            }
            Cmd::GridSize => {
                for g in super::arrange_ui::GRIDS {
                    ui.selectable_value(&mut self.editor.grid, g, format!("{g:.0} mm"));
                }
            }
            Cmd::Panes => {
                // One submenu per area keeps the menu short.
                for (title, panes) in crate::dock::menu_groups() {
                    ui.menu_button(tr(title), |ui| {
                        for pane in panes {
                            let mut shown = self.pane_shown(pane);
                            let title = self.pane_title(pane).text().to_string();
                            // The page is never hidden: its entry only brings it back.
                            let can_hide = pane != Pane::Page;
                            let tip = commands::for_pane(pane).map(|c| tr(commands::def(c).tip)).unwrap_or("");
                            let r = ui.add_enabled(can_hide || !shown, egui::Checkbox::new(&mut shown, title));
                            let r = if tip.is_empty() { r } else { r.on_hover_text(tip) };
                            if r.changed() {
                                if shown {
                                    self.show_pane(pane);
                                } else {
                                    self.floating.retain(|p| *p != pane);
                                    self.shell.windows.remove(pane);
                                    crate::dock::close(&mut self.dock, pane);
                                }
                            }
                        }
                    });
                }
                ui.separator();
                self.cmd_button(ui, Cmd::ResetLayout);
            }
            Cmd::SavedWorkspaces => self.workspaces_menu(ui),
            Cmd::Theme => {
                let mut pref = ctx.options(|o| o.theme_preference);
                for (p, label) in [(egui::ThemePreference::System, tr("System")), (egui::ThemePreference::Light, tr("Light")), (egui::ThemePreference::Dark, tr("Dark"))] {
                    ui.selectable_value(&mut pref, p, label);
                }
                if pref != ctx.options(|o| o.theme_preference) {
                    ctx.set_theme(pref);
                }
            }
            Cmd::UiScale => {
                for s in settings_ui::SCALES {
                    ui.selectable_value(&mut self.shell.ui_scale, s, format!("{:.0} %", s * 100.0));
                }
            }
            Cmd::Language => {
                for l in openecraft_i18n::Lang::ALL {
                    if ui.selectable_label(openecraft_i18n::lang() == l, l.native_name()).clicked() {
                        openecraft_i18n::set_lang(l);
                        openecraft_ui::fonts::follow_language(&ctx);
                    }
                }
            }
            Cmd::PdfInLanguage => {
                for l in self.session.prj.languages.all() {
                    if ui.button(translation::language_name(&l)).clicked() {
                        self.export_pdf_in(&ctx, &l);
                        ui.close();
                    }
                }
            }
            Cmd::LayoutAccessory => self.panel_ui.accessory_menu(ui, &self.session.prj, &self.parts_db),
            Cmd::Layout3dMacro => self.panel_ui.macro_menu(ui, &mut self.session.prj),
            Cmd::LayoutWallPart => self.panel_ui.wall_part_menu(ui, &self.session.prj, &self.parts_db),
            Cmd::LayoutInstallation => self.panel_ui.installation_menu(ui, &mut self.session.prj, &self.parts_db),
            Cmd::LayoutEarthing => {
                self.set_workspace(Workspace::Panel);
                self.panel_ui.earthing_menu(ui, &mut self.session.prj);
            }
            Cmd::LayoutRackPart => self.panel_ui.rack_part_menu(ui, &mut self.session.prj, &self.parts_db),
            Cmd::LayoutFloorPart => self.panel_ui.floor_part_menu(ui, &self.session.prj, &self.parts_db),
            Cmd::LayoutWalls => self.panel_ui.walls_menu(ui, &self.session.prj),
            Cmd::LayoutPlanes => self.panel_ui.planes_menu(ui, &mut self.session.prj),
            Cmd::LayoutNcData => {
                let ei = self.panel_ui.enclosure;
                let face = self.panel_ui.face;
                let formats = [(tr("DXF drawing"), NcFormat::Dxf), ("DWG", NcFormat::Dwg), (tr("Drilling list (CSV)"), NcFormat::Csv)];
                // A door of several leaves: the NC data of each leaf.
                let leaves: Vec<_> = self.session.prj.layout.enclosures.get(ei).map(|e| openecraft_core::production::sheets(e).into_iter().filter(|s| s.face == face && s.leaf.is_some()).map(|s| (s, s.title(e))).collect()).unwrap_or_default();
                if leaves.is_empty() {
                    for (label, format) in formats {
                        if ui.button(label).clicked() {
                            self.panel_ui.export = Some((ei, face.into(), format));
                            ui.close();
                        }
                    }
                }
                for (sheet, title) in leaves {
                    ui.menu_button(title, |ui| {
                        for (label, format) in formats {
                            if ui.button(label).clicked() {
                                self.panel_ui.export = Some((ei, sheet, format));
                                ui.close();
                            }
                        }
                    });
                }
            }
            _ => {}
        }
    }

    /// A button that runs a command (with its shortcut and tooltip).
    pub(super) fn cmd_button(&mut self, ui: &mut egui::Ui, cmd: Cmd) {
        let def = commands::def(cmd);
        let keys = self.editor.shortcuts.cmd_text(cmd);
        let enabled = self.cmd_enabled(cmd);
        let title = tr(def.title);
        let r = match self.cmd_checked(cmd) {
            Some(on) => ui.add_enabled(enabled, egui::Button::selectable(on, title).shortcut_text(keys)),
            None => ui.add_enabled(enabled, egui::Button::new(title).shortcut_text(keys)),
        };
        let tip = self.cmd_tip(cmd);
        let r = if tip.is_empty() { r } else { r.on_hover_text(tip) };
        if r.clicked() {
            let ctx = ui.ctx().clone();
            self.run(&ctx, cmd);
            close_command_menu(ui);
        }
    }

    /// The shortcuts of the commands (outside text fields); keys of the page editor go
    /// to it while it is the active document.
    pub(super) fn command_keys(&mut self, ctx: &egui::Context) {
        // Esc closes the dialog on top first (not while a key is recorded, the key tips
        // are shown or a modal question waits).
        let esc = self.recording.is_none()
            && !self.settings.recording()
            && self.ribbon.tips.is_none()
            && !self.search.is_open()
            && ctx.memory(|m| m.top_modal_layer().is_none())
            && ctx.input(|i| i.key_pressed(Key::Escape) && i.modifiers.is_none());
        let order: Vec<egui::Id> = ctx.memory(|m| m.layer_ids().filter(|l| l.order == egui::Order::Middle).map(|l| l.id).collect());
        if self.dialogs.begin(esc, &order) {
            ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape));
        }
        if self.recording.is_some() {
            self.record_shortcut(ctx);
            return;
        }
        if self.ribbon.tips.is_some() {
            return;
        }
        let page_active = self.active_doc == Pane::Page && self.backstage.is_none();
        self.editor.keys_active = page_active && !self.search.is_open();
        self.panel_ui.keys_active = self.active_doc == Pane::LayoutView;
        self.shortcut_commands(ctx, page_active);
        if self.backstage.is_some() && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.backstage = None;
        }
    }

    /// The keys of the commands pressed in a window of panes (its own input).
    pub(super) fn window_keys(&mut self, ctx: &egui::Context) {
        if self.recording.is_none() && self.ribbon.tips.is_none() {
            self.shortcut_commands(ctx, false);
        }
    }

    /// Runs the commands whose keys were pressed; plain keys act on the page only
    /// (`page_active`).
    fn shortcut_commands(&mut self, ctx: &egui::Context, page_active: bool) {
        let typing = ctx.egui_wants_keyboard_input();
        let sc = self.editor.shortcuts.clone();
        let mut hit = Vec::new();
        ctx.input_mut(|i| {
            for d in commands::ALL.iter().filter(|d| !d.canvas_keys) {
                let keys = sc.keys(d.id);
                if keys.is_empty() {
                    continue;
                }
                // Plain keys only act on the page (and never while typing).
                let plain = keys.iter().all(crate::shortcuts::Shortcut::page_only);
                if (typing && !keys.iter().any(|k| k.command || k.alt)) || (plain && !page_active) {
                    continue;
                }
                if sc.consume(i, d.id) {
                    hit.push(d.cmd);
                }
            }
        });
        for cmd in hit {
            // F1 opens the help of the pane in use; the Help button the general help.
            if cmd == Cmd::Help {
                match super::help_pane::key_help(self.active_pane, self.active_doc) {
                    Some(chapter) => self.help_chapter(chapter),
                    None => self.show_pane(Pane::Tool(ToolPane::Help)),
                }
            } else {
                self.run(ctx, cmd);
            }
        }
    }

    /// F6: the next pane of the workspace becomes the active one.
    fn cycle_pane(&mut self, forward: bool) {
        let panes = crate::dock::visible(&self.dock);
        if panes.is_empty() {
            return;
        }
        let at = self.active_pane.and_then(|p| panes.iter().position(|q| *q == p)).unwrap_or(0);
        let next = if forward { (at + 1) % panes.len() } else { (at + panes.len() - 1) % panes.len() };
        let pane = panes[next];
        self.show_pane(pane);
        self.focus_pane = Some(pane);
    }

    /// Ctrl+Tab: the next page tab.
    fn cycle_page_tab(&mut self, forward: bool) {
        let Some(cur) = self.session.prj.pages.get(self.session.page).map(|p| p.id) else { return };
        let Some(at) = self.page_tabs.iter().position(|id| *id == cur) else { return };
        let n = self.page_tabs.len();
        let next = self.page_tabs[if forward { (at + 1) % n } else { (at + n - 1) % n }];
        if let Some(i) = self.session.prj.pages.iter().position(|p| p.id == next) {
            self.goto(i, 0);
        }
    }

    pub(super) fn close_page_tab(&mut self, id: u64) {
        if self.page_tabs.len() < 2 {
            return;
        }
        let at = self.page_tabs.iter().position(|t| *t == id).unwrap_or(0);
        self.page_tabs.retain(|t| *t != id);
        if self.session.prj.pages.get(self.session.page).map(|p| p.id) == Some(id) {
            let next = self.page_tabs[at.min(self.page_tabs.len() - 1)];
            if let Some(i) = self.session.prj.pages.iter().position(|p| p.id == next) {
                self.goto(i, 0);
            }
        }
    }
}

fn close_command_menu(ui: &egui::Ui) {
    // The same buttons appear in Settings, where close() would collapse the window.
    if egui::containers::menu::is_in_menu(ui) {
        ui.close();
    }
}

#[cfg(test)]
mod tests;
