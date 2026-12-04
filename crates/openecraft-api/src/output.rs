//! Tools of every front end that need the plugins besides the project: the project
//! check, reports, exports, new pages (of report kinds of plugins too) and the prompts
//! of the plugins, offered by the command line, the MCP server and the AI assistant
//! of the editor alike. Where a result goes to a file the
//! front end writes it ([`Files`]): the command line to disk, the editor not at all.

use crate::builtin::common::{enclosure_index, page_index, page_json, report_id, section_id};
use crate::params::{self, optional, param, text, Args, Kind, Param};
use crate::{Effect, Export, Plugins};
use openecraft_core::analysis::Analysis;
use openecraft_core::issue::Severity;
use openecraft_core::model::{Page, PageKind, Project, ReportKind};
use openecraft_core::{frame, ops, page_templates, sections, structure};
use openecraft_core::translation;
use openecraft_i18n::{tr, tr_const, tr_fmt};
use serde_json::{json, Map, Value};

/// Where the tools write files.
pub trait Files {
    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), String>;
}

/// A front end that writes no files: the tools return the content instead.
pub struct NoFiles;

impl Files for NoFiles {
    fn write(&mut self, _: &str, _: &[u8]) -> Result<(), String> {
        Err(tr("Files cannot be written here: leave out the path to get the content").to_string())
    }
}

pub type Run = fn(&Plugins, Option<&mut Project>, &Args, &mut dyn Files) -> Result<Value, String>;

pub struct Tool {
    pub name: &'static str,
    pub help: &'static str,
    pub params: &'static [Param],
    pub needs_project: bool,
    /// What the tool may do; a tool with a `path` only reads when it is called without
    /// one ([`effect_of`]).
    pub effect: Effect,
    pub run: Run,
}

pub static TOOLS: &[Tool] = &[
    Tool { name: "check", help: tr_const!("Checks the project (errors, warnings, hints)"), params: &[], needs_project: true, effect: Effect::Read, run: check },
    Tool {
        name: "list_checks",
        help: tr_const!("Lists the checks of the project check (built-in and of plugins) and whether they run"),
        params: &[],
        needs_project: true,
        effect: Effect::Read,
        run: list_checks,
    },
    Tool {
        name: "list_reports",
        help: tr_const!("Lists the reports (built-in and of plugins): name for report and title"),
        params: &[optional("search", Kind::Str, tr_const!("Words to find in the titles, names and search terms (standards such as VDE 0100-600) of the reports"))],
        needs_project: false,
        effect: Effect::Read,
        run: list_reports,
    },
    Tool {
        name: "report",
        help: tr_const!("Generates a report as table"),
        params: &[
            param("kind", Kind::Str, tr_const!("Report name as shown by list_reports")),
            optional("format", Kind::Str, tr_const!("json (default), csv or xlsx (Excel, needs path)")),
            optional("scheme", Kind::Str, tr_const!("Report scheme: its filter, sort order and columns")),
            optional("path", Kind::Str, tr_const!("File to write (xlsx)")),
        ],
        needs_project: true,
        effect: Effect::Change,
        run: report,
    },
    Tool {
        name: "list_exports",
        help: tr_const!("Lists the exports (built-in and of plugins): name for export, title, file extension and parameters"),
        params: &[],
        needs_project: false,
        effect: Effect::Read,
        run: list_exports,
    },
    Tool {
        name: "export",
        help: tr_const!("Exports the project in a format of list_exports; binary formats (dwg, jt) need an output file"),
        params: &[
            param("format", Kind::Str, tr_const!("Export name as shown by list_exports")),
            optional("language", Kind::Str, tr_const!("Language of the project texts and reports (a project language, default the source language)")),
            optional("path", Kind::Str, tr_const!("Output file; without it the content is returned")),
            optional("page", Kind::Str, tr_const!("Page (svg: required, dxf, dwg: default all pages)")),
            optional("options", Kind::Str, tr_const!("Further parameters of the export as name=value, separated by commas (see list_exports), e.g. harness=-WH1")),
        ],
        needs_project: true,
        effect: Effect::Change,
        run: export,
    },
    Tool {
        name: "add_page",
        help: tr_const!("Adds a page"),
        params: &[
            optional("kind", Kind::Str, tr_const!("schematic, overview, graphic, cover, mounting or drilling (with enclosure), installation_plan (with building and level) or a report: table_of_contents, device_list, bill_of_materials, terminal_diagram, terminal_lineup, terminal_strip_overview, terminal_connections, plug_diagram, pin_connections, connection_list, device_connections, plc_assignment, potential_list, panel_wiring, cable_overview, cable_diagram, cable_connections, cable_sizing, revision_overview, harness_data, duct_fill, panel_legend, climate, marking, hose_list, pct_loops, fluid_netlist, hose_configuration, tubing_list, fluid_device_groups, electro_fluid")),
            optional("template", Kind::Str, tr_const!("Page template (list_page_templates) instead of kind")),
            optional("enclosure", Kind::Str, tr_const!("Enclosure of a mounting layout or drilling pattern page")),
            optional("building", Kind::Str, tr_const!("Building of an installation plan page")),
            optional("level", Kind::Str, tr_const!("Level of an installation plan page: its name or number (1 = the lowest)")),
            optional("frame", Kind::Str, tr_const!("Plot frame (list_frames); default: the project's")),
            optional("after", Kind::Str, tr_const!("Insert after this page (default: at the end)")),
            optional("name", Kind::Str, tr_const!("Page name (default: next number)")),
            optional("description", Kind::Str, tr_const!("Description")),
            optional("section", Kind::Str, tr_const!("Section of the page (list_sections; default: that of the page before)")),
            optional("document", Kind::Str, tr_const!("Document kind (&) of the page, e.g. EFS (codes: list_structure); empty: none")),
        ],
        needs_project: true,
        effect: Effect::Change,
        run: add_page,
    },
    Tool { name: "list_prompts", help: tr_const!("Lists the prompts of the plugins: tasks for an AI assistant with their parameters"), params: &[], needs_project: false, effect: Effect::Read, run: list_prompts },
    Tool {
        name: "get_prompt",
        help: tr_const!("Writes the text of a prompt of list_prompts for the project"),
        params: &[param("name", Kind::Str, tr_const!("Name of the prompt")), optional("arguments", Kind::Object, tr_const!("Parameters of the prompt"))],
        needs_project: true,
        effect: Effect::Read,
        run: get_prompt,
    },
];

pub fn find(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|t| t.name == name)
}

/// What a call does: a report or an export only reads unless it writes a file.
pub fn effect_of(tool: &Tool, args: &Map<String, Value>) -> Effect {
    let writes = args.get("path").and_then(Value::as_str).is_some_and(|p| !p.trim().is_empty());
    if tool.params.iter().any(|p| p.name == "path") && !writes {
        Effect::Read
    } else {
        tool.effect
    }
}

fn need(prj: Option<&mut Project>) -> Result<&mut Project, String> {
    prj.ok_or_else(|| tr("No project is open: use open_project or new_project first").to_string())
}

/// The issues of the project check with their counts.
pub fn check_json(plugins: &Plugins, prj: &Project) -> Value {
    let mut an = Analysis::build(prj);
    an.issues = plugins.check(prj, &an);
    an.issues.sort_by_key(|i| (i.accepted, i.severity));
    let issues: Vec<Value> = an
        .issues
        .iter()
        .map(|i| {
            json!({
                "severity": i.severity.key(),
                "message": i.message(),
                "check": i.check,
                "code": i.code(),
                "fingerprint": i.fingerprint(),
                "accepted": i.accepted,
                "key": i.key(),
                "args": i.args(),
                "page": i.target.map(|(pg, _)| prj.pages[pg].name.clone()),
                "id": i.target.map(|(_, id)| id).filter(|id| *id != 0),
            })
        })
        .collect();
    let count = |sev| an.issues.iter().filter(|i| i.severity == sev && !i.accepted).count();
    let accepted = an.issues.iter().filter(|i| i.accepted).count();
    json!({ "errors": count(Severity::Error), "warnings": count(Severity::Warning), "accepted": accepted, "issues": issues })
}

fn check(plugins: &Plugins, prj: Option<&mut Project>, _: &Args, _: &mut dyn Files) -> Result<Value, String> {
    Ok(check_json(plugins, need(prj)?))
}

fn list_checks(plugins: &Plugins, prj: Option<&mut Project>, _: &Args, _: &mut dyn Files) -> Result<Value, String> {
    let prj = need(prj)?;
    let list: Vec<Value> = plugins.checks().map(|c| json!({ "name": c.name, "title": text(&c.title), "enabled": openecraft_core::checks::is_enabled(prj, &c.name) })).collect();
    Ok(Value::Array(list))
}

fn list_reports(plugins: &Plugins, _: Option<&mut Project>, a: &Args, _: &mut dyn Files) -> Result<Value, String> {
    let query = a.str("search").unwrap_or("");
    Ok(Value::Array(
        plugins
            .reports()
            .map(|r| (r, text(&r.title).to_string()))
            .filter(|(r, t)| r.matches(t, query))
            .map(|(r, t)| json!({ "name": r.name, "title": t, "keywords": r.keywords }))
            .collect(),
    ))
}

fn report(plugins: &Plugins, prj: Option<&mut Project>, a: &Args, files: &mut dyn Files) -> Result<Value, String> {
    let id = report_id(plugins, a.req("kind"))?;
    let prj = need(prj)?;
    let mut an = Analysis::build(prj);
    an.set_reports(plugins.reports().cloned());
    let title = plugins.report(id.as_str()).map(|r| text(&r.title).to_string()).unwrap_or_else(|| id.title());
    let mut table = an.report(prj, id).map(|t| (*t).clone()).unwrap_or_default();
    if let Some(name) = a.str("scheme") {
        let scheme = prj.forms.schemes.iter().find(|s| s.kind == id && s.name == name).ok_or_else(|| tr_fmt!("Unknown report scheme: {}", name))?;
        let t = openecraft_core::report_blocks::scheme_table(&table, Some(&scheme.form));
        let cols = openecraft_core::forms::report_columns(Some(&scheme.form), &t.headers);
        table = openecraft_core::reports::Table {
            headers: cols.iter().map(|&c| t.headers[c].clone()).collect(),
            widths: cols.iter().map(|&c| t.widths[c]).collect(),
            rows: t.rows.iter().map(|r| cols.iter().map(|&c| r.get(c).cloned().unwrap_or_default()).collect()).collect(),
            targets: t.targets,
            ..Default::default()
        };
    }
    match a.str("format").unwrap_or("json") {
        "csv" => Ok(Value::String(table.to_csv())),
        "json" => Ok(json!({ "report": id.as_str(), "title": title, "headers": table.header_texts(), "rows": table.rows })),
        "xlsx" => {
            let path = a.str("path").ok_or_else(|| tr("The format xlsx needs a path").to_string())?;
            let bytes = openecraft_core::xlsx::write(&[(title, table.sheet_rows())]);
            files.write(path, &bytes)?;
            Ok(json!({ "path": path, "rows": table.rows.len() }))
        }
        other => Err(tr_fmt!("Unknown format: {}", other)),
    }
}

fn list_exports(plugins: &Plugins, _: Option<&mut Project>, _: &Args, _: &mut dyn Files) -> Result<Value, String> {
    let list: Vec<Value> = plugins
        .exporters()
        .map(|e| json!({ "name": e.name, "title": text(&e.title), "extension": e.extension, "binary": e.binary, "params": e.params.iter().map(|p| p.name.as_ref()).collect::<Vec<_>>() }))
        .collect();
    Ok(Value::Array(list))
}

/// `name=value` pairs separated by commas; a part without `=` continues the value
/// before it, so page lists keep their commas (`pages=1-3, 5`).
pub fn split_options(text: &str) -> Result<Vec<(String, String)>, String> {
    let mut out: Vec<(String, String)> = Vec::new();
    for part in text.split(',').filter(|p| !p.trim().is_empty()) {
        let pair = part.split_once('=').filter(|(k, _)| !k.trim().is_empty() && !k.trim().contains(char::is_whitespace));
        match (pair, out.last_mut()) {
            (Some((k, v)), _) => out.push((k.trim().to_string(), v.to_string())),
            (None, Some((_, v))) => {
                v.push(',');
                v.push_str(part);
            }
            (None, None) => return Err(tr_fmt!("Option {} needs the form name=value", part.trim())),
        }
    }
    Ok(out.into_iter().map(|(k, v)| (k, v.trim().to_string())).collect())
}

/// Runs an exporter of the registry: `page` and the file name of `path` are passed
/// on if the exporter takes them; the texts are generated in `language`.
fn export(plugins: &Plugins, prj: Option<&mut Project>, a: &Args, files: &mut dyn Files) -> Result<Value, String> {
    let out = export_content(plugins, need(prj)?, a, a.str("path"))?;
    match a.str("path") {
        Some(path) => {
            let content = out.into_bytes();
            files.write(path, &content)?;
            Ok(json!({ "path": path, "bytes": content.len() }))
        }
        None => out.text().map(Value::String).ok_or_else(|| tr("This format needs an output file (path)").to_string()),
    }
}

/// Runs the exporter `format` with `language`, `page` and `options` of `a`; `file`
/// is the name of the file it goes to.
pub fn export_content(plugins: &Plugins, prj: &Project, a: &Args, file: Option<&str>) -> Result<Export, String> {
    let name = a.req("format");
    let e = plugins.exporter(name).cloned().ok_or_else(|| tr_fmt!("Unknown format: {}", name))?;
    let lang = match a.str("language") {
        Some(l) => {
            let code = translation::normalize_code(l).filter(|c| prj.languages.all().contains(c));
            code.ok_or_else(|| tr_fmt!("{} is not a language of the project", l))?
        }
        None => prj.languages.source.clone(),
    };
    let takes = |n: &str| e.params.iter().any(|p| p.name == n);
    let mut args = Map::new();
    if let Some(page) = a.str("page").filter(|_| takes("page")) {
        args.insert("page".into(), page.into());
    }
    if let Some(path) = file.filter(|_| takes("file")) {
        args.insert("file".into(), path.rsplit(['/', '\\']).next().unwrap_or(path).into());
    }
    for (k, v) in split_options(a.str("options").unwrap_or_default())? {
        let p = e.params.iter().find(|p| p.name == k).ok_or_else(|| tr_fmt!("Unknown parameter: {}", k))?;
        let value = p.kind.parse(&v).ok_or_else(|| tr_fmt!("Parameter {} has the wrong type", k))?;
        args.insert(k, value);
    }
    params::check(&e.params, &args)?;
    translation::with_language(prj, &lang, |prj| {
        let mut an = Analysis::build(prj);
        an.set_reports(plugins.reports().cloned());
        (e.run)(prj, &an, &Args(&args))
    })
}

fn add_page(plugins: &Plugins, prj: Option<&mut Project>, a: &Args, _: &mut dyn Files) -> Result<Value, String> {
    let report = match a.str("kind").map(|k| k.trim().to_ascii_lowercase()) {
        Some(k) if !matches!(k.as_str(), "schematic" | "overview" | "graphic" | "graphics" | "cover" | "mounting" | "drilling" | "installation_plan") => {
            Some(report_id(plugins, &k).map_err(|_| tr_fmt!("Unknown page type: {} (schematic, overview, graphic, cover, mounting, drilling, installation_plan or a report of list_reports)", k))?)
        }
        _ => None,
    };
    let prj = need(prj)?;
    let template = match a.str("template") {
        Some(name) => Some(page_templates::find(prj, name).ok_or_else(|| tr_fmt!("No page template named {}", name))?),
        None => None,
    };
    let kind = match (a.str("kind").map(|k| k.trim().to_ascii_lowercase()), &template) {
        (Some(k), _) => match k.as_str() {
            "schematic" => PageKind::Schematic,
            "overview" => PageKind::Overview,
            "graphic" | "graphics" => PageKind::Graphic,
            "cover" => PageKind::Cover,
            "mounting" | "drilling" => {
                let name = a.str("enclosure").ok_or_else(|| tr("A mounting layout or drilling pattern page needs its enclosure").to_string())?;
                let id = prj.layout.enclosures.get(enclosure_index(prj, name)?).map(|e| e.id).unwrap_or_default();
                if k == "mounting" { PageKind::Mounting(id) } else { PageKind::Drilling(id) }
            }
            "installation_plan" => PageKind::InstallationPlan(plan_level(prj, a)?),
            _ => PageKind::Report(report.unwrap_or(ReportKind::DeviceList.into())),
        },
        (None, Some(t)) => t.kind,
        (None, None) => PageKind::Schematic,
    };
    if let Some(f) = a.str("frame") {
        if !frame::names(prj).iter().any(|n| n == f) {
            return Err(tr_fmt!("No plot frame named {}", f));
        }
    }
    let at = match a.str("after") {
        Some(after) => page_index(prj, after)? + 1,
        None => prj.pages.len(),
    };
    let section = a.str("section").map(|s| section_id(prj, s)).transpose()?;
    let mut codes = Vec::new();
    for kind in structure::PAGE_ASPECTS {
        if let Some(v) = a.str(kind.key) {
            codes.push((kind, structure::check_code(kind, v)?));
        }
    }
    if let Some(name) = a.str("name").map(str::trim) {
        if name.is_empty() {
            return Err(tr("A page needs a name").into());
        }
        let mut like = Page::default();
        like.designation.extend(codes.iter().filter(|(_, c)| !c.is_empty()).map(|(k, c)| (k.key.to_string(), c.clone())));
        if structure::name_taken(prj, None, name, &structure::page_designation(&like)) {
            return Err(tr_fmt!("A page named {} already exists", name));
        }
    }
    let mut i = match template {
        Some(mut t) => {
            t.kind = kind;
            page_templates::insert(prj, &t, at)
        }
        None => ops::add_page(prj, kind, at),
    };
    if let Some(section) = section {
        i = sections::place_new_page(prj, i, section);
    }
    for (kind, code) in &codes {
        structure::set_page_aspect(prj, i, kind, code);
    }
    if !codes.is_empty() && prj.structures.page_numbers == structure::PageNumbers::PerDesignation {
        prj.pages[i].name = sections::next_name_like(prj, i);
    }
    let pg = &mut prj.pages[i];
    if let Some(f) = a.str("frame") {
        pg.frame = f.into();
    }
    if let Some(name) = a.str("name") {
        pg.name = name.into();
    }
    if let Some(d) = a.str("description") {
        pg.description = d.into();
    }
    Ok(page_json(pg))
}

/// The level of an installation plan page: `building` and `level`; the only building
/// may be left out.
fn plan_level(prj: &Project, a: &Args) -> Result<u64, String> {
    use openecraft_core::panel::buildings as bld;
    let bi = match a.str("building") {
        Some(name) => bld::building_index(&prj.layout, name).ok_or_else(|| tr_fmt!("No building named {}", name))?,
        None if prj.layout.buildings.len() == 1 => 0,
        None => return Err(tr("An installation plan page needs its building and level").into()),
    };
    let b = &prj.layout.buildings[bi];
    let key = a.str("level").ok_or_else(|| tr("An installation plan page needs its building and level").to_string())?;
    bld::level_index(b, key).map(|li| b.levels[li].id).ok_or_else(|| tr_fmt!("No level {} in {}", key, b.name))
}

/// The prompts of the plugins as a list (MCP `prompts/list`, `list_prompts`).
pub fn prompts_json(plugins: &Plugins) -> Value {
    let list: Vec<Value> = plugins
        .prompts()
        .map(|p| {
            let params: Vec<Value> = p.params.iter().map(|a| json!({ "name": a.name, "description": a.help, "required": a.required })).collect();
            json!({ "name": p.name, "title": p.title, "description": p.help, "arguments": params })
        })
        .collect();
    Value::Array(list)
}

fn list_prompts(plugins: &Plugins, _: Option<&mut Project>, _: &Args, _: &mut dyn Files) -> Result<Value, String> {
    Ok(prompts_json(plugins))
}

/// The text of the prompt `name` for the project; arguments given as text (MCP sends
/// strings) take the type of their parameter.
pub fn prompt_text(plugins: &Plugins, prj: &Project, name: &str, args: &Map<String, Value>) -> Result<String, String> {
    let prompt = plugins.prompt(name).ok_or_else(|| tr_fmt!("Unknown prompt: {}", name))?;
    let mut typed = Map::new();
    for (k, v) in args {
        let kind = prompt.params.iter().find(|p| p.name == k.as_str()).map(|p| p.kind);
        let value = match (kind, v) {
            (Some(kind), Value::String(s)) if kind != Kind::Str => kind.parse(s).unwrap_or_else(|| v.clone()),
            _ => v.clone(),
        };
        typed.insert(k.clone(), value);
    }
    plugins.prompt_text(prompt, prj, &typed)
}

fn get_prompt(plugins: &Plugins, prj: Option<&mut Project>, a: &Args, _: &mut dyn Files) -> Result<Value, String> {
    let args = a.value("arguments").and_then(Value::as_object).cloned().unwrap_or_default();
    prompt_text(plugins, need(prj)?, a.req("name"), &args).map(Value::String)
}

#[cfg(test)]
mod tests;
