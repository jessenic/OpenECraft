//! Files of the editor: saving, exports through the registry, imports of the files the
//! user opens (projects, parts, libraries, drawings, tables, …).

use super::*;
use crate::jobs::Job;
use openecraft_ui::part_editor as pe;

/// What an export or import on another thread brings back.
pub(super) enum Done {
    /// The file name, the file type (title and extension) and the content.
    Export { name: String, title: String, extension: String, out: Result<Vec<u8>, String> },
    /// A model file read for the part it was chosen for.
    Model { name: String, model: Result<pe::Model, String> },
    /// Parts read from a parts file; `merge`: EPLAN data (EDZ, parts XML, enclosure
    /// package), merged into the parts already known.
    Parts { list: Result<Vec<parts::Part>, String>, merge: bool, source: openecraft_edz::report::Source },
    /// The sheets of a floor plan for a level (its id).
    FloorPlan { level: u64, name: String, sheets: Result<Vec<openecraft_scan::Sheet>, String> },
}

impl App {
    pub(super) fn suggested_name(&self, ext: &str) -> String {
        let base: String = self
            .session.prj
            .info
            .name
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        format!("{}.{ext}", if base.is_empty() { "project".into() } else { base })
    }

    pub(super) fn save(&mut self, ctx: &egui::Context, save_as: bool) {
        if self.remote.shared.is_some() && !save_as {
            if !self.save_remote(Vec::new()) {
                self.notify_warning(ctx, self.remote.status.clone());
            }
            return;
        }
        // A project opened from the vault (and not saved locally since) goes back to it.
        if self.vault.origin.is_some() && self.vault.signed_in && self.session.file_name.is_none() && !save_as {
            self.check_in_project();
            return;
        }
        // Opened in the browser with a file or folder to write back to.
        if !save_as && self.web_target.is_some() {
            return self.write_back(ctx);
        }
        let filter = (tr("OpenECraft project"), PROJECT_EXT);
        let result = match (&self.session.file_name, save_as) {
            (Some(path), false) if FileIo::can_save_in_place() => io::write_project(&self.io, path, &self.session.prj, &mut self.session.tracked).map(|foreign| Some((path.clone(), foreign))),
            // On the desktop the file name decides: an index file saves a split project.
            _ if FileIo::can_save_in_place() => match self.io.pick_save(&self.save_name(PROJECT_EXT), filter) {
                Some(path) => self.write_project_as(path).map(Some),
                None => Ok(None),
            },
            _ => self.io.save_as(&self.save_name(PROJECT_EXT), filter, &self.session.prj.to_json()).map(|path| path.map(|p| (p, 0))),
        };
        self.saved(ctx, result);
    }

    /// Writes the project back to the file or folder the browser opened it from; the
    /// browser writes in the background ([`App::poll_written`]).
    fn write_back(&mut self, ctx: &egui::Context) {
        let Some(target) = &self.web_target else { return };
        if self.web_saving.is_some() {
            return self.notify_warning(ctx, tr("The project is being saved."));
        }
        let reports = self.plugins.reports().cloned().collect();
        let archive = || {
            let opts = openecraft_core::archive::ArchiveOptions { date: openecraft_ui::io::today(), ..Default::default() };
            openecraft_core::archive::archive_with(&self.session.prj, &opts, reports)
        };
        match target.write(&self.session.prj, archive) {
            Ok((write, files)) => {
                self.web_saving = Some((self.session.history.state(), files));
                self.io.write_back(ctx, target.handle(), write);
            }
            Err(e) => self.notify_error(ctx, tr_fmt!("Saving failed: {}", e)),
        }
    }

    /// A write back of [`App::write_back`] finished.
    pub(super) fn poll_written(&mut self, ctx: &egui::Context) {
        if let Some(e) = self.io.poll_failed() {
            self.notify_error(ctx, e);
        }
        let Some((handle, result)) = self.io.poll_written() else { return };
        if self.web_target.as_ref().map(io::WebTarget::handle) != Some(handle) {
            return;
        }
        let Some((state, files)) = self.web_saving.take() else { return };
        match result {
            Ok(()) => {
                if let (Some(io::WebTarget::Folder { files: known, .. }), Some(files)) = (&mut self.web_target, files) {
                    *known = files;
                }
                self.session.mark_saved_at(state);
                self.recovery = None;
                let name = self.session.file_name.clone().unwrap_or_default();
                self.notify_ok(ctx, tr_fmt!("Saved {}", io::short_name(&name)));
            }
            Err(openecraft_ui::io::WriteError::Changed(changed)) => {
                let dir = match &self.web_target {
                    Some(io::WebTarget::Folder { dir, .. }) => dir.as_str(),
                    _ => "",
                };
                let message = io::folder_changed(dir, &changed);
                self.notify_error(ctx, tr_fmt!("Saving failed: {}", message));
            }
            Err(openecraft_ui::io::WriteError::Failed(e)) => self.notify_error(ctx, tr_fmt!("Saving failed: {}", e)),
        }
    }

    /// The files and folders the browser opened that are still needed: the place
    /// Save writes to and the one a folder picker starts at.
    pub(super) fn release_handles(&self) {
        let keep: Vec<_> = self.web_target.as_ref().map(io::WebTarget::handle).into_iter().chain(self.pick_folder.as_ref().and_then(|(_, start)| *start)).collect();
        openecraft_ui::io::keep_handles(&keep);
    }

    /// Saves the project as a split project: a folder of small files for version
    /// control (desktop only).
    pub(super) fn save_split(&mut self, ctx: &egui::Context) {
        let Some(path) = self.io.pick_save(&self.save_name(io::INDEX_EXT), (tr("OpenECraft split project"), io::INDEX_EXT)) else { return };
        let result = self.write_project_as(std::path::Path::new(&path).with_extension(io::INDEX_EXT).display().to_string());
        self.saved(ctx, result.map(Some));
    }

    /// File name suggested for saving with this extension: the one of the file, or
    /// one made from the project name.
    fn save_name(&self, ext: &str) -> String {
        match self.session.file_name.as_deref().map(io::short_name) {
            Some(name) => std::path::Path::new(name).with_extension(ext).display().to_string(),
            None => self.suggested_name(ext),
        }
    }

    /// Writes the project to a path the user chose; returns where it went (a split
    /// project chosen among other files gets a folder of its own).
    fn write_project_as(&mut self, path: String) -> Result<(String, usize), String> {
        let path = if io::is_split(&path) { openecraft_core::storage::folder::place(std::path::Path::new(&path)).display().to_string() } else { path };
        io::write_project(&self.io, &path, &self.session.prj, &mut self.session.tracked).map(|foreign| (path, foreign))
    }

    /// The project was saved to a file (none: the user cancelled). With files of a
    /// split project that another program changed meanwhile (git), the project is
    /// read again: it then holds their changes next to those just saved.
    fn saved(&mut self, ctx: &egui::Context, result: Result<Option<(String, usize)>, String>) {
        match result {
            Ok(Some((path, foreign))) => {
                self.remember_recent(&path);
                if io::is_split(&path) {
                    // Other copies of the folder may be edited from now on.
                    self.session.prj.scatter_ids();
                }
                self.session.file_name = Some(path.clone());
                self.session.mark_saved();
                // Saved as another file (a download in the browser): Save no longer
                // writes back to the file or folder that was opened.
                self.web_target = None;
                self.web_saving = None;
                self.release_handles();
                // Saved locally: no longer a copy of the server project.
                self.recovery = None;
                if foreign == 0 {
                    self.notify_ok(ctx, tr_fmt!("Saved {}", io::short_name(&path)));
                    return;
                }
                // The files of others are read in; the undo steps keep them.
                let names = self.session.tracked.as_ref().map(|t| t.foreign().clone()).unwrap_or_default();
                match openecraft_core::storage::folder::open_tracked(std::path::Path::new(&path)) {
                    Ok((disk, _, tracked)) => {
                        self.session.take_over(&disk, &names, tracked);
                        self.editor.selection.clear();
                        self.editor.cancel();
                        self.find_ui.clear_results();
                        self.notify_ok(ctx, tr_fmt!("Saved {}. Another program changed files of the project meanwhile ({}): the project was read again with their changes", io::short_name(&path), foreign));
                    }
                    Err(e) => self.notify_error(ctx, tr_fmt!("Saved {}, but the changes of another program could not be read: {}", io::short_name(&path), e)),
                }
            }
            Ok(None) => {}
            Err(e) => self.notify_error(ctx, tr_fmt!("Saving failed: {}", e)),
        }
    }

    pub(super) fn export(&mut self, ctx: &egui::Context, name: String, filter: (&str, &str), content: String) {
        self.export_bytes(ctx, name, filter, content.as_bytes());
    }

    /// Adds title blocks, report schemes and plot frames of a form library (file or
    /// the company library of the parts server).
    fn import_forms(&mut self, ctx: &egui::Context, text: &str) {
        match openecraft_core::forms::FormLibrary::from_json(text) {
            Ok(lib) => {
                let (blocks, schemes) = openecraft_core::forms::merge(&mut self.session.prj, lib);
                self.notify(ctx, tr_fmt!("Imported {} title blocks and {} report schemes", blocks, schemes));
            }
            Err(e) => self.notify_error(ctx, tr_fmt!("Not a title block file: {}", e)),
        }
    }

    pub(super) fn parts_actions(&mut self, ctx: &egui::Context, actions: Vec<PartsAction>) {
        for action in actions {
            match action {
                PartsAction::Import => self.io.open(ctx, Purpose::Parts),
                PartsAction::ImportModel(kind) => self.io.open(ctx, Purpose::Model(kind)),
                PartsAction::Export { name, filter, content } => self.export(ctx, name, filter, content),
                PartsAction::SaveFile { name, data } => {
                    let ext = name.rsplit('.').next().filter(|e| *e != name).unwrap_or("bin").to_string();
                    self.export_bytes(ctx, name.clone(), (tr("File"), &ext), &data);
                }
                PartsAction::ImportMacros(text) => self.import_macros(ctx, &text),
                PartsAction::ImportForms(text) => self.import_forms(ctx, &text),
                PartsAction::Message(m) => self.notify(ctx, m),
            }
        }
    }

    /// Runs an exporter on the project (with its texts in `lang` if given) and saves
    /// the file. Exporters that take a page get the current one.
    /// Runs an export; exports with parameters beyond the page and the file name ask
    /// for them first.
    pub(super) fn run_exporter(&mut self, ctx: &egui::Context, e: &openecraft_api::Exporter, lang: Option<&str>) {
        if e.params.iter().any(|p| p.name != "page" && p.name != "file") {
            let page = self.session.prj.pages[self.session.page].name.clone();
            let harness = self.harness_ui.sel.clone().or_else(|| self.session.prj.harnesses.first().map(|h| h.tag.clone())).unwrap_or_default();
            let texts = e
                .params
                .iter()
                .map(|p| match p.name.as_ref() {
                    "page" => page.clone(),
                    "harness" => harness.clone(),
                    _ => String::new(),
                })
                .collect();
            self.export_form = Some((e.clone(), lang.map(String::from), texts));
            return;
        }
        self.run_exporter_with(ctx, e, lang, Map::new());
    }

    /// The window with the parameters of an export.
    pub(super) fn export_form_window(&mut self, ctx: &egui::Context) {
        let Some((e, lang, mut texts)) = self.export_form.take() else { return };
        let (window, esc) = self.dialogs.window(ctx, text(&e.title).to_string(), "export_parameters", None);
        let mut open = !esc;
        let mut run = false;
        let mut cancel = false;
        window.open(&mut open).resizable(false).show(ctx, |ui| {
            egui::Grid::new("export_params").num_columns(2).show(ui, |ui| {
                for (p, t) in e.params.iter().zip(texts.iter_mut()).filter(|(p, _)| p.name != "file") {
                    let name = super::ribbon_ui::humanize(&p.name);
                    let name = if p.required { format!("{name} *") } else { name };
                    ui.label(name).on_hover_text(text(&p.help));
                    if p.kind == openecraft_api::params::Kind::Bool {
                        let mut on = t.trim() == "true";
                        if ui.checkbox(&mut on, "").changed() {
                            *t = on.to_string();
                        }
                    } else {
                        ui.add(egui::TextEdit::singleline(t).hint_text(text(&p.help)).desired_width(320.0));
                    }
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                run = icons::text_button(ui, Icon::Download, tr("Export…")).clicked();
                cancel = ui.button(tr("Cancel")).clicked();
            });
        });
        if run {
            let params: Vec<openecraft_api::params::Param> = e.params.iter().filter(|p| p.name != "file").cloned().collect();
            let shown: Vec<String> = e.params.iter().zip(&texts).filter(|(p, _)| p.name != "file").map(|(_, t)| t.clone()).collect();
            match super::plugins_ui::form_args(&params, &shown) {
                Ok(args) => {
                    self.run_exporter_with(ctx, &e, lang.as_deref(), args);
                    return;
                }
                Err(err) => self.notify_error(ctx, err),
            }
        }
        if open && !cancel {
            self.export_form = Some((e, lang, texts));
        }
    }

    /// Runs an export on another thread (with an analysis of its own, so that the
    /// editor goes on); the file is saved once it is ready.
    pub(super) fn run_exporter_with(&mut self, ctx: &egui::Context, e: &openecraft_api::Exporter, lang: Option<&str>, extra: Map<String, serde_json::Value>) {
        let (title, extension) = (text(&e.title).to_string(), e.extension.clone());
        let (name, args) = self.export_args(e, lang, extra);
        let mut snapshot = self.session.snapshot(&self.plugins);
        let (e, lang) = (e.clone(), lang.map(String::from));
        let label = tr_fmt!("Exporting {}", name);
        self.jobs.push(Job::start(label, ctx, move || {
            let out = match lang.as_deref() {
                Some(l) => export_in(&snapshot.prj, snapshot.reports.clone(), &e, l, &args),
                None => {
                    let an = snapshot.analyse();
                    (e.run)(&snapshot.prj, &an, &Args(&args))
                }
            };
            Done::Export { name, title, extension, out: out.map(|o| o.into_bytes()) }
        }));
    }

    /// File name and content of an export, made at once; exporters that take a page get
    /// the current one.
    pub(super) fn exporter_output(&self, e: &openecraft_api::Exporter, lang: Option<&str>, extra: Map<String, serde_json::Value>) -> Result<(String, Vec<u8>), String> {
        let (name, args) = self.export_args(e, lang, extra);
        let result = match lang {
            Some(l) => export_in(&self.session.prj, self.plugins.reports().cloned().collect(), e, l, &args),
            None => (e.run)(&self.session.prj, &self.session.analysis, &Args(&args)),
        };
        result.map(|out| (name, out.into_bytes()))
    }

    /// The finished exports and imports.
    pub(super) fn poll_jobs(&mut self, ctx: &egui::Context) {
        let mut i = 0;
        while i < self.jobs.len() {
            let Some(done) = self.jobs[i].take() else {
                i += 1;
                continue;
            };
            let job = self.jobs.remove(i);
            match done {
                Ok(Done::Export { name, title, extension, out: Ok(out) }) => self.export_bytes(ctx, name, (&title, &extension), &out),
                Ok(Done::Export { out: Err(err), .. }) => self.notify_error(ctx, tr_fmt!("Export failed: {}", err)),
                Ok(Done::Model { name, model }) => {
                    let msg = match model.and_then(|m| self.parts_ui.assign_model(&name, m, &mut self.parts_db, &mut self.session.prj)) {
                        Ok(m) => m,
                        Err(e) => tr_fmt!("Model import failed: {}", e),
                    };
                    self.notify(ctx, msg);
                }
                Ok(Done::Parts { list, merge, source }) => self.add_parts(ctx, list, merge, source),
                Ok(Done::FloorPlan { level, name, sheets: Ok(sheets) }) => {
                    let msg = self.buildings_ui.floor.read(&mut self.session.prj, level, name, sheets);
                    self.notify(ctx, msg);
                }
                Ok(Done::FloorPlan { sheets: Err(e), .. }) => self.notify_error(ctx, tr_fmt!("Floor plan import failed: {}", e)),
                Err(err) => self.notify_error(ctx, tr_fmt!("{} stopped with an error: {}", job.label, err)),
            }
        }
    }

    /// What runs on another thread, for the status bar.
    pub(super) fn jobs_running(&self) -> Vec<&str> {
        self.jobs.iter().map(|j| j.label.as_str()).collect()
    }

    /// File name and arguments of an export; exporters that take a page get the current
    /// one.
    fn export_args(&self, e: &openecraft_api::Exporter, lang: Option<&str>, extra: Map<String, serde_json::Value>) -> (String, Map<String, serde_json::Value>) {
        let takes = |n: &str| e.params.iter().any(|p| p.name == n);
        let page = self.session.prj.pages[self.session.page].name.clone();
        let base = self.suggested_name("x");
        let base = base.trim_end_matches(".x");
        let mut stem = if takes("page") {
            format!("{base}_page_{page}")
        } else if e.extension == "csv" {
            format!("{base}_{}", e.name)
        } else {
            base.to_string()
        };
        if let Some(l) = lang.filter(|l| *l != self.session.prj.languages.source) {
            stem = format!("{stem}_{l}");
        }
        let name = format!("{stem}.{}", e.extension);
        let mut args = extra;
        if takes("page") && !args.contains_key("page") {
            args.insert("page".into(), page.into());
        }
        if takes("file") {
            args.insert("file".into(), name.clone().into());
        }
        (name, args)
    }

    /// File › Copy share link: the project in the address of this web editor, or of the
    /// public one where the editor is no web page (`openecraft_core::share`).
    pub(super) fn copy_share_link(&mut self, ctx: &egui::Context) {
        let editor = openecraft_ui::io::page_address().unwrap_or_else(|| openecraft_core::share::PUBLIC_EDITOR.to_string());
        let link = openecraft_core::share::link(&editor, &self.session.prj);
        let n = link.len();
        ctx.copy_text(link);
        if n > openecraft_core::share::LONG {
            self.notify_warning(ctx, tr_fmt!("Share link copied ({} characters). Many chats and forums cut addresses this long: send the project file instead.", n));
        } else {
            self.notify_ok(ctx, tr_fmt!("Share link copied ({} characters)", n));
        }
    }

    /// Opens the project of a share link: the code after `#project=` in the address of
    /// the web editor. Unsaved work of the last session is asked about first.
    pub fn open_shared(mut self, ctx: &egui::Context, code: Option<&str>) -> Self {
        match code.map(openecraft_core::share::project) {
            Some(Ok(prj)) => self.request_replace(ctx, Replace::Project(Box::new(prj), None)),
            Some(Err(e)) => self.notify_error(ctx, tr_fmt!("The project of the link could not be opened: {}", e)),
            None => {}
        }
        self
    }

    pub(super) fn export_bytes(&mut self, ctx: &egui::Context, name: String, filter: (&str, &str), content: &[u8]) {
        match self.io.save_bytes_as(&name, filter, content) {
            Ok(Some(path)) => self.notify_ok(ctx, tr_fmt!("Exported {}", io::short_name(&path))),
            Ok(None) => {}
            Err(e) => self.notify_error(ctx, tr_fmt!("Export failed: {}", e)),
        }
    }

    pub(super) fn export_dwg(&mut self, ctx: &egui::Context, name: String, content: Result<Vec<u8>, String>) {
        match content {
            Ok(dwg) => self.export_bytes(ctx, name, (tr("DWG drawing"), "dwg"), &dwg),
            Err(e) => self.notify_error(ctx, e),
        }
    }

    pub(super) fn poll_loaded(&mut self, ctx: &egui::Context) {
        let Some(loaded) = self.io.poll() else { return };
        match loaded.purpose {
            Purpose::Project => {
                let mut loaded = loaded;
                self.open_loaded_project(ctx, &mut loaded);
                self.release_handles();
            }
            Purpose::ProjectTemplate => match io::read_project(&loaded.name, &loaded.bytes) {
                Ok((t, _, _)) => {
                    let prj = openecraft_core::project_templates::from_template(&t, tr("New project"), &openecraft_ui::io::today());
                    self.replace_project(prj, None);
                }
                Err(e) => self.notify_failure(ctx, tr_fmt!("{} is not an OpenECraft project template.", io::short_name(&loaded.name)), e),
            },
            Purpose::Parts => self.import_parts(ctx, &loaded.name, &loaded.bytes),
            Purpose::Model(kind) => {
                // STEP, IGES and Parasolid files are tessellated on another thread.
                let (name, bytes) = (loaded.name.clone(), loaded.bytes.clone());
                let label = tr_fmt!("Reading {}", io::short_name(&name));
                self.jobs.push(Job::start(label, ctx, move || {
                    let model = pe::read_model(kind, &name, &bytes);
                    Done::Model { name, model }
                }));
            }
            Purpose::PlcTable => match openecraft_core::plc::import_symbol_table(&mut self.session.prj, &loaded.text()) {
                Ok(n) => self.notify(ctx, tr_fmt!("{} PLC function texts updated", n)),
                Err(e) => self.notify_error(ctx, tr_fmt!("Symbol table import failed: {}", e)),
            },
            Purpose::Symbols | Purpose::Macros if openecraft_edz::is_edz(&loaded.bytes) => {
                self.import_parts(ctx, &loaded.name, &loaded.bytes);
            }
            Purpose::Symbols | Purpose::Macros if loaded.name.to_ascii_lowercase().ends_with(".ema") => {
                match openecraft_core::symlib::ema::decode_with_library(&openecraft_edz::decode_text(&loaded.bytes), &self.session.prj.symbols) {
                    Ok(variants) => {
                        let n = openecraft_core::symlib::ema::import_project(&mut self.session.prj, &variants);
                        for m in variants.iter().filter_map(openecraft_core::macros::eplan_window) {
                            match self.macro_lib.macros.iter_mut().find(|old| old.name == m.name) {
                                Some(old) if old.clip.symbol_defs.is_empty() => old.clip.symbol_defs = m.clip.symbol_defs,
                                None => self.macro_lib.upsert(m),
                                _ => {}
                            }
                        }
                        let issues = variants.iter().filter(|v| !v.warnings.is_empty()).count();
                        self.symed.open = true;
                        self.notify(ctx, tr_fmt!("Added {} symbols. {} variants have unresolved graphics or functions.", n, issues));
                    }
                    Err(e) => self.notify_error(ctx, tr_fmt!("Not a symbol library: {}", e)),
                }
            }
            Purpose::Macros => self.import_macros(ctx, &loaded.text()),
            Purpose::Symbols if openecraft_core::kicad::is_kind(&loaded.text(), "kicad_symbol_lib") => self.import_kicad_symbols(ctx, &loaded),
            Purpose::Symbols => match openecraft_core::symlib::SymbolLibrary::from_json(&loaded.text()) {
                Ok(lib) => {
                    let (added, replaced) = openecraft_core::symlib::merge(&mut self.session.prj.symbols, lib);
                    self.symed.open = true;
                    self.notify(ctx, tr_fmt!("{} symbols added, {} replaced", added, replaced));
                }
                Err(e) => self.notify_error(ctx, tr_fmt!("Not a symbol library: {}", e)),
            },
            Purpose::Forms => self.import_forms(ctx, &loaded.text()),
            Purpose::ImportProject => self.import_project(ctx, &loaded),
            Purpose::Drawing => self.import_drawing(ctx, &loaded),
            Purpose::KicadBoard => self.import_kicad_board(ctx, &loaded),
            Purpose::FloorPlan(level) => {
                // Large scans take a moment.
                let (name, bytes) = (io::short_name(&loaded.name).to_string(), loaded.bytes.clone());
                let label = tr_fmt!("Reading {}", name);
                self.jobs.push(Job::start(label, ctx, move || {
                    let sheets = openecraft_scan::read(&name, &bytes);
                    Done::FloorPlan { level, name, sheets }
                }));
            }
            Purpose::Table(kind) => {
                let text = if openecraft_core::archive::is_archive(&loaded.bytes) { openecraft_core::xlsx::first_sheet_csv(&loaded.bytes) } else { Ok(loaded.text()) };
                match text {
                    Ok(text) => self.import_table(ctx, kind, &text),
                    Err(e) => self.notify_error(ctx, tr_fmt!("Table import failed: {}", e)),
                }
            }
            Purpose::Dictionary => match translation::from_csv(&mut self.session.prj, &loaded.text()) {
                Ok(n) => self.notify(ctx, tr_fmt!("{} translations imported", n)),
                Err(e) => self.notify_error(ctx, tr_fmt!("Import failed: {}", e)),
            },
            Purpose::OutputTarget => self.output_reports(ctx, &loaded),
            Purpose::Aml | Purpose::DeviceDescription => self.plc_file_loaded(ctx, loaded.purpose, &loaded.name, &loaded.text()),
            Purpose::StructureTemplate => match structure::Structures::from_json(&loaded.text()) {
                Ok(file) => {
                    let n = self.session.prj.structures.merge(&file);
                    self.notify(ctx, tr_fmt!("{} structure identifiers added", n));
                }
                Err(e) => self.notify_error(ctx, e),
            },
            Purpose::Document => self.load_document(ctx, &loaded),
            Purpose::Image => self.load_image(ctx, &loaded),
            Purpose::FormImage | Purpose::Logo | Purpose::SymbolPicture => self.picture_loaded(ctx, &loaded),
            Purpose::PageTemplates => match openecraft_core::page_templates::Library::from_json(&loaded.text()) {
                Ok(lib) => {
                    let n = openecraft_core::page_templates::merge(&mut self.session.prj, lib);
                    self.notify(ctx, tr_fmt!("Imported {} page templates", n));
                }
                Err(e) => self.notify_error(ctx, tr_fmt!("Not a page template file: {}", e)),
            },
            Purpose::Compare => match io::read_project(&loaded.name, &loaded.bytes) {
                Ok((prj, _, _)) => self.compare_ui.set_file(io::short_name(&loaded.name), prj),
                Err(e) => self.notify_error(ctx, e),
            },
            Purpose::ChangeRequests => match openecraft_core::review::import_requests(&mut self.session.prj, &loaded.text()) {
                Ok((added, updated)) => self.notify(ctx, tr_fmt!("{} change requests added, {} updated", added, updated)),
                Err(e) => self.notify_error(ctx, e),
            },
            Purpose::PdfComments => {
                let (user, date) = (self.user_name(), self.today());
                match openecraft_core::pdf_comments::import(&mut self.session.prj, &loaded.bytes, &user, &date) {
                    Ok(r) => {
                        self.editor.review_layer = true;
                        let mut msg = tr_fmt!("{} comments, {} replies and {} markups imported", r.comments, r.replies, r.markups);
                        if r.skipped > 0 {
                            msg = format!("{msg}\n{}", tr_fmt!("{} comments were imported before", r.skipped));
                        }
                        if r.outside > 0 {
                            msg = format!("{msg}\n{}", tr_fmt!("{} comments are on pages the project does not have", r.outside));
                        }
                        self.notify(ctx, msg);
                    }
                    Err(e) => self.notify_error(ctx, e),
                }
            }
            Purpose::Preplanning => self.import_preplanning(ctx, &loaded.bytes),
            Purpose::SettingsScheme => match openecraft_core::settings_scheme::apply(&mut self.session.prj, &loaded.text()) {
                Ok(parts) => {
                    let names: Vec<&str> = parts.iter().map(|p| tr(p)).collect();
                    self.notify(ctx, tr_fmt!("Settings taken over: {}", names.join(", ")));
                }
                Err(e) => self.notify_error(ctx, e),
            },
            Purpose::CheckScheme => match openecraft_core::checks::apply_scheme(&mut self.session.prj, &loaded.text()) {
                Ok(()) => self.notify(ctx, tr("Check scheme taken over")),
                Err(e) => self.notify_error(ctx, e),
            },
            Purpose::RuleSets => self.import_rule_sets(ctx, &loaded.text()),
            Purpose::PropertyLibrary => self.import_property_library(ctx, &loaded.text()),
            Purpose::Subproject => self.insert_subproject(ctx, &loaded),
            Purpose::Integration => self.integration_file_loaded(ctx, &loaded.name, &loaded.bytes),
            Purpose::Ribbon => self.import_ribbon(ctx, &loaded.text()),
            Purpose::Favorites => match self.insert_center.import_favorites(&loaded.text()) {
                Ok(n) => self.notify(ctx, tr_fmt!("{} favorites added", n)),
                Err(e) => self.notify_error(ctx, tr_fmt!("Import failed: {}", e)),
            },
        }
    }

    /// The project file of another program replaces the open project: it is read by
    /// the importer for its file name and is not saved yet. An importer with
    /// parameters asks for them first.
    /// A bitmap chosen for an image of a title block or report form, the project's logo
    /// or the fallback image of a part picture of the symbol editor.
    fn picture_loaded(&mut self, ctx: &egui::Context, loaded: &Loaded) {
        let name = crate::io::short_name(&loaded.name).to_string();
        match openecraft_core::forms::picture(&name, &loaded.bytes) {
            Some(pic) if loaded.purpose == Purpose::Logo => self.session.prj.info.logo = Some(pic),
            Some(pic) if loaded.purpose == Purpose::SymbolPicture => self.symbol_picture_loaded(pic.file),
            Some(pic) => self.forms_ui.picture_loaded(pic),
            None => self.notify(ctx, tr_fmt!("{} is not a PNG or JPEG image", name)),
        }
    }

    pub(super) fn import_project(&mut self, ctx: &egui::Context, loaded: &Loaded) {
        let name = io::short_name(&loaded.name);
        let Some(importer) = self.plugins.importer_for(name).cloned() else {
            return self.notify_error(ctx, tr_fmt!("No importer reads {}", name));
        };
        if importer.params.is_empty() {
            self.run_importer(ctx, &importer, name, &loaded.bytes, Map::new());
        } else {
            let texts = importer.params.iter().map(|_| String::new()).collect();
            // A file the importer cannot read says so when it is imported.
            let notes = importer.notes_of(&loaded.bytes).unwrap_or_default();
            self.import_form = Some(ImportForm { importer, name: name.to_string(), bytes: loaded.bytes.clone(), texts, notes });
        }
    }

    /// The window with the parameters of an import.
    pub(super) fn import_form_window(&mut self, ctx: &egui::Context) {
        let Some(ImportForm { importer, name, bytes, mut texts, notes }) = self.import_form.take() else { return };
        let (window, esc) = self.dialogs.window(ctx, text(&importer.title).to_string(), "import_parameters", None);
        let mut open = !esc;
        let mut run = false;
        let mut cancel = false;
        window.open(&mut open).resizable(false).show(ctx, |ui| {
            ui.label(name.as_str());
            // What the importer says about the file: sentences, each with its details.
            for (i, note) in notes.iter().enumerate() {
                let mut lines = note.lines();
                ui.label(lines.next().unwrap_or_default());
                let details: Vec<&str> = lines.collect();
                if !details.is_empty() {
                    egui::ScrollArea::vertical().id_salt(("import_notes", i)).max_height(90.0).show(ui, |ui| {
                        for line in details {
                            ui.weak(line);
                        }
                    });
                }
            }
            if !notes.is_empty() {
                ui.separator();
            }
            for (p, t) in importer.params.iter().zip(texts.iter_mut()) {
                if p.kind == openecraft_api::params::Kind::Bool {
                    let mut on = t.trim() == "true";
                    if ui.checkbox(&mut on, text(&p.help)).changed() {
                        *t = on.to_string();
                    }
                } else {
                    ui.horizontal(|ui| {
                        ui.label(super::ribbon_ui::humanize(&p.name)).on_hover_text(text(&p.help));
                        ui.add(egui::TextEdit::singleline(t).hint_text(text(&p.help)).desired_width(320.0));
                    });
                }
            }
            ui.horizontal(|ui| {
                run = icons::text_button(ui, Icon::Download, tr("Import")).clicked();
                cancel = ui.button(tr("Cancel")).clicked();
            });
        });
        if run {
            match super::plugins_ui::form_args(&importer.params, &texts) {
                Ok(args) => return self.run_importer(ctx, &importer, &name, &bytes, args),
                Err(err) => self.notify_error(ctx, err),
            }
        }
        if open && !cancel {
            self.import_form = Some(ImportForm { importer, name, bytes, texts, notes });
        }
    }

    fn run_importer(&mut self, ctx: &egui::Context, importer: &openecraft_api::Importer, name: &str, bytes: &[u8], args: Map<String, serde_json::Value>) {
        match (importer.run)(bytes, &Args(&args)) {
            Ok(got) => {
                self.opened = None;
                self.replace_project(got.project, None);
                let note = if got.left_out.is_empty() { tr_fmt!("Imported {}", name) } else { tr_fmt!("Imported {}. Not imported: {}", name, got.left_out.join("; ")) };
                self.notify_ok(ctx, note);
            }
            Err(e) => self.notify_failure(ctx, tr_fmt!("{} could not be imported.", name), e),
        }
    }

    /// A project file or archive replaces the open project; the file of another
    /// program an importer reads is imported.
    pub(super) fn open_loaded_project(&mut self, ctx: &egui::Context, loaded: &mut Loaded) {
        if self.plugins.importer_for(io::short_name(&loaded.name)).is_some() {
            return self.import_project(ctx, loaded);
        }
        if let Some(files) = loaded.folder.take() {
            let opened = match loaded.handle {
                Some(handle) => io::open_folder_target(&loaded.name, files, handle).map(|(prj, conv, target)| (prj, conv, Some(target))),
                // Without a handle the browser cannot write the folder: saving downloads a project file.
                None => io::open_folder(&loaded.name, files).map(|(prj, conv)| (prj, conv, None)),
            };
            return match opened {
                Ok((prj, conv, target)) => {
                    self.opened = None;
                    self.replace_project(prj, None);
                    if target.is_some() {
                        self.session.file_name = Some(io::short_name(&loaded.name).to_string());
                        self.session.prj.scatter_ids();
                        self.session.mark_saved();
                    }
                    self.web_target = target;
                    let note = conv.message().unwrap_or_else(|| tr_fmt!("Opened {}", io::short_name(&loaded.name)));
                    self.notify_ok(ctx, note);
                }
                Err(e) => self.notify_failure(ctx, tr_fmt!("{} could not be opened as an OpenECraft project.", io::short_name(&loaded.name)), e),
            };
        }
        if io::is_split(&loaded.name) && !openecraft_ui::io::has_file_system() && openecraft_ui::io::can_open_folder() {
            self.pick_folder = Some((loaded.name.clone(), loaded.handle));
            return;
        }
        match io::open_project(&loaded.name, &loaded.bytes) {
            Ok((prj, conv, is_archive, tracked)) => {
                self.opened = tracked;
                // An archive is opened like a new project: saving writes a project file.
                // Opened in the browser with a handle, saving writes it back.
                let file = (!is_archive).then(|| loaded.name.clone());
                self.replace_project(prj, file);
                if let Some(handle) = loaded.handle {
                    self.session.file_name = Some(loaded.name.clone());
                    self.web_target = Some(io::WebTarget::File { handle, archive: is_archive });
                }
                let note = conv.message().unwrap_or_else(|| tr_fmt!("Opened {}", io::short_name(&loaded.name)));
                self.notify_ok(ctx, note);
            }
            Err(e) => self.notify_failure(ctx, tr_fmt!("{} could not be opened as an OpenECraft project.", io::short_name(&loaded.name)), e),
        }
    }

    /// Imports a parts file (CSV, JSON, BMEcat, EPLAN XML, EDZ or the ZIP package of an
    /// enclosure configurator) into the database; it is read on another thread.
    pub(super) fn import_parts(&mut self, ctx: &egui::Context, name: &str, data: &[u8]) {
        let bytes = data.to_vec();
        let path = name.to_owned();
        let mappings: Vec<_> = self.session.prj.symbols.iter().filter(|s| s.key.starts_with("user:eplan-lib:")).cloned().collect();
        self.jobs.push(Job::start(tr("Reading the parts file").to_string(), ctx, move || {
            let source = openecraft_edz::report::Source::read(&path, &bytes);
            // A reader that stops on a file is a failed import its dialog reports.
            let package = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if openecraft_edz::package::is_zip(&bytes) {
                    openecraft_edz::package::read(&bytes, Some(openecraft_step::parse_step_without))
                } else {
                    openecraft_edz::folder::read_with_library(std::path::Path::new(&path), &bytes, &mappings)
                }
            }))
            .unwrap_or_else(|panic| {
                let text = panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                Err(format!("the reader stopped with an error: {text}"))
            });
            let merge = openecraft_edz::is_edz(&bytes) || openecraft_edz::package::is_zip(&bytes) || parts::is_eplan_xml(&openecraft_edz::decode_text(&bytes));
            Done::Parts { list: package.map(|package| package.parts), merge, source }
        }));
    }

    /// Adds the parts read from a parts file to the database; EPLAN data (`merge`)
    /// merged into the parts of the database and of the shipped catalogs they are
    /// ([`parts::merge`]). The dialog of the import tells what each part got.
    pub(super) fn add_parts(&mut self, ctx: &egui::Context, list: Result<Vec<parts::Part>, String>, merge: bool, source: openecraft_edz::report::Source) {
        use openecraft_edz::report::{PartFacts, Report};
        match list.and_then(|list| if list.is_empty() { Err("the file contains no parts".to_string()) } else { Ok(list) }) {
            Ok(list) => {
                let merged = if merge {
                    let shipped: Vec<parts::Part> = parts::bundled::all().unwrap_or_default().into_iter().flat_map(|b| b.parts).collect();
                    parts::merge::merge_imported(list, self.parts_db.parts.iter().chain(&shipped))
                } else {
                    parts::merge::Merged { parts: list, ..Default::default() }
                };
                let list = merged.parts;
                let front_views = openecraft_core::symlib::front_views();
                let facts = list.iter().map(|p| PartFacts::of(p, source.kind, &front_views)).collect();
                for p in list {
                    // A part the project has already takes what the import brings.
                    parts::refresh_in_project(&mut self.session.prj, &p);
                    self.parts_db.upsert(p);
                }
                self.parts_db.sort();
                parts::link_unassigned_plc_parts(&mut self.session.prj, &self.parts_db, None);
                self.session.prj.refresh_rail_mounts();
                self.show_parts_import(ctx, Report { source, outcome: Ok(facts), merged: merged.merged });
            }
            Err(e) => self.show_parts_import(ctx, Report::failed(source, e)),
        }
    }

    /// Merges a macro library file into the macro library.
    pub(super) fn import_macros(&mut self, ctx: &egui::Context, text: &str) {
        match openecraft_core::macros::MacroLibrary::from_json(text) {
            Ok(lib) => {
                let n = self.macro_lib.merge(lib);
                self.notify(ctx, tr_fmt!("Imported {} macros", n));
            }
            Err(e) => self.notify_error(ctx, tr_fmt!("Not a macro file: {}", e)),
        }
    }

    /// A DXF / DWG drawing becomes a new page after the current one.
    pub(super) fn import_drawing(&mut self, ctx: &egui::Context, loaded: &Loaded) {
        let name = io::short_name(&loaded.name);
        let description = name.rsplit_once('.').map(|x| x.0).unwrap_or(name).to_string();
        let is_dwg = openecraft_core::dwg::is_dwg(&loaded.bytes);
        match openecraft_core::dwg::import_drawing(&mut self.session.prj, &loaded.bytes, &description, self.session.page, Default::default()) {
            Ok(r) => {
                self.goto(r.page, 0);
                let page = self.session.prj.pages[r.page].name.clone();
                let msg = match (is_dwg, r.skipped.is_empty()) {
                    (false, true) => tr_fmt!("DXF imported as page {}: {} lines, {} texts", page, r.lines, r.texts),
                    (false, false) => tr_fmt!("DXF imported as page {}: {} lines, {} texts (not imported: {})", page, r.lines, r.texts, r.skipped.join(", ")),
                    (true, true) => tr_fmt!("DWG imported as page {}: {} lines, {} texts", page, r.lines, r.texts),
                    (true, false) => tr_fmt!("DWG imported as page {}: {} lines, {} texts (not imported: {})", page, r.lines, r.texts, r.skipped.join(", ")),
                };
                self.notify(ctx, msg);
            }
            Err(e) if is_dwg => self.notify_error(ctx, tr_fmt!("DWG import failed: {}", e)),
            Err(e) => self.notify_error(ctx, tr_fmt!("DXF import failed: {}", e)),
        }
    }

    /// A KiCad symbol library as user symbols; the library is named after its file, as
    /// in KiCad.
    fn import_kicad_symbols(&mut self, ctx: &egui::Context, loaded: &Loaded) {
        let file = io::short_name(&loaded.name);
        match openecraft_core::kicad::sym::import(&loaded.text(), file.rsplit_once('.').map_or(file, |x| x.0)) {
            Ok(symbols) => {
                let (added, replaced) = openecraft_core::symlib::merge(&mut self.session.prj.symbols, openecraft_core::symlib::SymbolLibrary { symbols });
                self.symed.open = true;
                self.notify(ctx, tr_fmt!("{} symbols added, {} replaced", added, replaced));
            }
            Err(e) => self.notify_error(ctx, tr_fmt!("Not a symbol library: {}", e)),
        }
    }

    /// The board of a KiCad netlist as a device on a new page after the current one.
    pub(super) fn import_kicad_board(&mut self, ctx: &egui::Context, loaded: &Loaded) {
        let opts = openecraft_core::kicad::board::Options { after: self.session.page, ..Default::default() };
        match openecraft_core::kicad::net::read(&loaded.text()).and_then(|netlist| openecraft_core::kicad::board::import(&mut self.session.prj, &netlist, &opts)) {
            Ok(r) => {
                self.goto(r.page, 0);
                let page = self.session.prj.pages[r.page].name.clone();
                self.notify(ctx, tr_fmt!("KiCad board imported as device {} on page {}: {} connection points", r.tag, page, r.points));
            }
            Err(e) => self.notify_error(ctx, tr_fmt!("KiCad import failed: {}", e)),
        }
    }
}

/// Runs the exporter `e` on the project with its texts in `lang` (and an analysis in
/// that language).
fn export_in(prj: &Project, reports: Vec<openecraft_api::Report>, e: &openecraft_api::Exporter, lang: &str, args: &Map<String, serde_json::Value>) -> Result<openecraft_api::Export, String> {
    translation::with_language(prj, lang, |prj| {
        let mut an = Analysis::build(prj);
        an.set_reports(reports);
        (e.run)(prj, &an, &Args(args))
    })
}
