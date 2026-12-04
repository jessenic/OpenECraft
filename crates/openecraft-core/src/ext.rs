//! Extension points: what a plugin or a built-in area adds to a [`Registry`]. The
//! front ends (editor, command line, MCP server) take commands, checks, reports,
//! exporters, importers, letter code schemes, prompts and device models of the
//! simulation from the registries of `openecraft_api::Plugins`, so an extension is
//! available everywhere at once.

pub use crate::model::structure::LetterScheme;
use crate::model::Project;
use crate::params::{Args, Param, Text};
use crate::analysis::Analysis;
use crate::issue::Issue;
use crate::simulation::Model;
use crate::table::Table;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

pub type CommandFn = dyn Fn(&mut Project, &Args) -> Result<Value, String> + Send + Sync;
pub type CheckFn = dyn Fn(&Project, &Analysis) -> Result<Vec<Issue>, String> + Send + Sync;
pub type ReportFn = dyn Fn(&Project, &Analysis) -> Result<Table, String> + Send + Sync;
pub type ExportFn = dyn Fn(&Project, &Analysis, &Args) -> Result<Export, String> + Send + Sync;
pub type ImportFn = dyn Fn(&[u8], &Args) -> Result<Imported, String> + Send + Sync;
pub type NotesFn = dyn Fn(&[u8]) -> Result<Vec<String>, String> + Send + Sync;
pub type PromptFn = dyn Fn(&Project, &Args) -> Result<String, String> + Send + Sync;

/// What an importer read: a project of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Imported {
    pub project: Project,
    /// What the file holds and the project does not: one sentence each, shown to the
    /// user after the import.
    pub left_out: Vec<String>,
}

/// What an exporter produced: a text file or a binary one.
#[derive(Clone, Debug, PartialEq)]
pub enum Export {
    Text(String),
    Binary(Vec<u8>),
}

impl Export {
    pub fn into_bytes(self) -> Vec<u8> {
        match self {
            Export::Text(t) => t.into_bytes(),
            Export::Binary(b) => b,
        }
    }

    /// The content of a text export; `None` for a binary one.
    pub fn text(self) -> Option<String> {
        match self {
            Export::Text(t) => Some(t),
            Export::Binary(_) => None,
        }
    }
}

/// What a command does, for clients that ask the user before a call (the annotations
/// of the MCP tools). A command that does not say is taken to change the project.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// Only reads: the project, files and servers stay as they are.
    Read,
    /// Only adds to the project: nothing in it is changed, replaced or removed.
    Add,
    /// May change, replace or remove what is there.
    #[default]
    Change,
}

/// Words of command names written in capitals in a title.
const ACRONYMS: [&str; 16] = ["plc", "pdf", "dxf", "dwg", "csv", "aml", "cnc", "pv", "emc", "pct", "ema", "eplan", "xml", "id", "io", "3d"];

/// The title of a command for lists that show one: its name as words (`set_plc_card`:
/// `Set PLC card`).
pub fn title(name: &str) -> String {
    let words: Vec<String> = name.split('_').filter(|w| !w.is_empty()).map(|w| if ACRONYMS.contains(&w) { w.to_uppercase() } else { w.to_string() }).collect();
    let mut title = words.join(" ");
    if let Some(first) = title.get(..1).map(str::to_uppercase) {
        title.replace_range(..1, &first);
    }
    title
}

/// A function on the project with typed parameters. Offered as command of the command
/// line, tool of the MCP server and entry of the editor's Plugins menu; changes of the
/// project become one undo step.
#[derive(Clone)]
pub struct Command {
    pub name: String,
    pub help: Text,
    pub params: Vec<Param>,
    pub effect: Effect,
    pub run: Arc<CommandFn>,
}

/// Adds its issues to the project check.
#[derive(Clone)]
pub struct Check {
    pub name: String,
    pub title: Text,
    pub run: Arc<CheckFn>,
}

/// A table generated from the project (editor: Reports, command line: `report`).
#[derive(Clone)]
pub struct Report {
    pub name: String,
    pub title: Text,
    /// Further search terms besides the title, not translated: the standards the report
    /// follows (`DIN VDE 0100-600`, `IEC 60364-6`), other names of it.
    pub keywords: Vec<String>,
    pub run: Arc<ReportFn>,
}

impl Report {
    /// Whether a search finds the report: every word of `query` is in its title as shown,
    /// its name or one of its keywords (all in one of them), ignoring case, spaces and
    /// punctuation, so that `VDE 0100 600` finds `DIN VDE 0100-600`.
    pub fn matches(&self, title: &str, query: &str) -> bool {
        let words: Vec<String> = query.split_whitespace().map(squeeze).filter(|w| !w.is_empty()).collect();
        words.is_empty()
            || [title, self.name.as_str()].into_iter().chain(self.keywords.iter().map(String::as_str)).map(squeeze).any(|t| words.iter().all(|w| t.contains(w.as_str())))
    }
}

/// Lower case letters and digits of a text, without spaces and punctuation.
fn squeeze(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// A file generated from the project (editor: File › Export, command line: `export`).
/// `params` are what the host may pass (by convention `page`, the name of one page,
/// and `file`, the name the file is written under).
#[derive(Clone)]
pub struct Exporter {
    pub name: String,
    pub title: Text,
    /// File extension without the dot.
    pub extension: String,
    /// The export is binary (it can only be written to a file).
    pub binary: bool,
    pub params: Vec<Param>,
    pub run: Arc<ExportFn>,
}

/// Reads the project file of another program as a new project (editor: File › Open,
/// command line: `import_project`).
#[derive(Clone)]
pub struct Importer {
    pub name: String,
    pub title: Text,
    /// File extensions without the dot, in lower case.
    pub extensions: Vec<String>,
    /// What the user may choose for an import (the editor asks, the command line
    /// takes them as options).
    pub params: Vec<Param>,
    pub run: Arc<ImportFn>,
    /// What to know about a file before it is imported, in sentences: what helps to
    /// choose the parameters (the editor shows them above the parameters, the command
    /// line with `inspect`).
    pub notes: Option<Arc<NotesFn>>,
}

impl Importer {
    /// Whether the importer reads files with this name.
    pub fn reads(&self, file: &str) -> bool {
        let extension = file.rsplit_once('.').map_or("", |(_, e)| e).to_lowercase();
        self.extensions.contains(&extension)
    }

    /// What to know about this file before it is imported; nothing for an importer
    /// that does not say.
    pub fn notes_of(&self, bytes: &[u8]) -> Result<Vec<String>, String> {
        self.notes.as_ref().map_or(Ok(Vec::new()), |notes| notes(bytes))
    }
}

/// A task for an AI assistant: the text of a request, written from the project and the
/// parameters (editor: `/name` in the AI assistant, MCP: `prompts/get`, command line:
/// `get_prompt`). The text is for the model and stays English; the model answers in
/// the language of the user.
#[derive(Clone)]
pub struct Prompt {
    pub name: String,
    pub title: Text,
    /// What the prompt asks for, shown in the lists of prompts.
    pub help: Text,
    pub params: Vec<Param>,
    pub run: Arc<PromptFn>,
}

/// What one plugin adds. Names are snake_case and unique among all plugins (commands
/// also among the built-in commands of the front ends), see `openecraft_api::Plugins::add`.
#[derive(Clone, Default)]
pub struct Registry {
    pub commands: Vec<Command>,
    pub checks: Vec<Check>,
    pub reports: Vec<Report>,
    pub exporters: Vec<Exporter>,
    pub importers: Vec<Importer>,
    /// Letter codes of device tags a project can choose (`crate::letter_codes`).
    pub letter_schemes: Vec<LetterScheme>,
    pub prompts: Vec<Prompt>,
    /// How symbols behave in the simulation (`crate::simulation::models`).
    pub device_models: Vec<Model>,
}

impl Registry {
    pub fn command(&mut self, name: impl Into<String>, help: impl Into<Text>, params: Vec<Param>, run: impl Fn(&mut Project, &Args) -> Result<Value, String> + Send + Sync + 'static) -> &mut Self {
        self.commands.push(Command { name: name.into(), help: help.into(), params, effect: Effect::default(), run: Arc::new(run) });
        self
    }

    /// Says what the command added last does.
    pub fn effect(&mut self, effect: Effect) -> &mut Self {
        if let Some(c) = self.commands.last_mut() {
            c.effect = effect;
        }
        self
    }

    pub fn check(&mut self, name: impl Into<String>, title: impl Into<Text>, run: impl Fn(&Project, &Analysis) -> Result<Vec<Issue>, String> + Send + Sync + 'static) -> &mut Self {
        self.checks.push(Check { name: name.into(), title: title.into(), run: Arc::new(run) });
        self
    }

    pub fn report(&mut self, name: impl Into<String>, title: impl Into<Text>, run: impl Fn(&Project, &Analysis) -> Result<Table, String> + Send + Sync + 'static) -> &mut Self {
        self.reports.push(Report { name: name.into(), title: title.into(), keywords: Vec::new(), run: Arc::new(run) });
        self
    }

    /// Sets the search terms of the report added last ([`Report::keywords`]).
    pub fn keywords<S: Into<String>>(&mut self, words: impl IntoIterator<Item = S>) -> &mut Self {
        if let Some(r) = self.reports.last_mut() {
            r.keywords = words.into_iter().map(Into::into).collect();
        }
        self
    }

    /// A text export without parameters.
    pub fn exporter(&mut self, name: impl Into<String>, title: impl Into<Text>, extension: impl Into<String>, run: impl Fn(&Project) -> Result<String, String> + Send + Sync + 'static) -> &mut Self {
        self.exporter_with(name, title, extension, false, Vec::new(), move |prj, _, _| run(prj).map(Export::Text))
    }

    /// An export with parameters, binary if `binary`.
    pub fn exporter_with(
        &mut self,
        name: impl Into<String>,
        title: impl Into<Text>,
        extension: impl Into<String>,
        binary: bool,
        params: Vec<Param>,
        run: impl Fn(&Project, &Analysis, &Args) -> Result<Export, String> + Send + Sync + 'static,
    ) -> &mut Self {
        self.exporters.push(Exporter { name: name.into(), title: title.into(), extension: extension.into(), binary, params, run: Arc::new(run) });
        self
    }

    /// An importer of the files with these extensions (without the dot).
    pub fn importer(&mut self, name: impl Into<String>, title: impl Into<Text>, extensions: &[&str], run: impl Fn(&[u8]) -> Result<Imported, String> + Send + Sync + 'static) -> &mut Self {
        self.importer_with(name, title, extensions, Vec::new(), move |bytes, _| run(bytes))
    }

    /// An importer with parameters the user may choose.
    pub fn importer_with(
        &mut self,
        name: impl Into<String>,
        title: impl Into<Text>,
        extensions: &[&str],
        params: Vec<Param>,
        run: impl Fn(&[u8], &Args) -> Result<Imported, String> + Send + Sync + 'static,
    ) -> &mut Self {
        let extensions = extensions.iter().map(|e| e.trim_start_matches('.').to_lowercase()).collect();
        self.importers.push(Importer { name: name.into(), title: title.into(), extensions, params, run: Arc::new(run), notes: None });
        self
    }

    /// Lets the importer added last say what to know about a file before it is
    /// imported ([`Importer::notes`]).
    pub fn notes(&mut self, notes: impl Fn(&[u8]) -> Result<Vec<String>, String> + Send + Sync + 'static) -> &mut Self {
        if let Some(i) = self.importers.last_mut() {
            i.notes = Some(Arc::new(notes));
        }
        self
    }

    /// A scheme of letter codes: the code of each object class
    /// (`crate::letter_codes::CLASSES`), alternatives after `|`.
    pub fn letter_scheme(&mut self, scheme: LetterScheme) -> &mut Self {
        self.letter_schemes.push(scheme);
        self
    }

    /// A prompt for AI assistants ([`Prompt`]).
    pub fn prompt(
        &mut self,
        name: impl Into<String>,
        title: impl Into<Text>,
        help: impl Into<Text>,
        params: Vec<Param>,
        run: impl Fn(&Project, &Args) -> Result<String, String> + Send + Sync + 'static,
    ) -> &mut Self {
        self.prompts.push(Prompt { name: name.into(), title: title.into(), help: help.into(), params, run: Arc::new(run) });
        self
    }

    /// A device model of the simulation: what a placed symbol is in the circuit. The
    /// model registered last is asked first.
    pub fn device_model(&mut self, model: Model) -> &mut Self {
        self.device_models.push(model);
        self
    }

    /// Names of everything registered, with the kind (for the uniqueness check).
    pub fn names(&self) -> impl Iterator<Item = (&'static str, &str)> {
        let c = self.commands.iter().map(|x| ("command", x.name.as_str()));
        let k = self.checks.iter().map(|x| ("check", x.name.as_str()));
        let r = self.reports.iter().map(|x| ("report", x.name.as_str()));
        let e = self.exporters.iter().map(|x| ("exporter", x.name.as_str()));
        let i = self.importers.iter().map(|x| ("importer", x.name.as_str()));
        let l = self.letter_schemes.iter().map(|x| ("letter_scheme", x.name.as_str()));
        let p = self.prompts.iter().map(|x| ("prompt", x.name.as_str()));
        let m = self.device_models.iter().map(|x| ("device_model", x.name.as_str()));
        c.chain(k).chain(r).chain(e).chain(i).chain(l).chain(p).chain(m)
    }
}

#[cfg(test)]
mod tests;
