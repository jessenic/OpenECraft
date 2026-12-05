use super::*;
use std::path::Path;

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            out.extend(rust_files(&path));
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
    out
}

fn all_rust_files() -> Vec<PathBuf> {
    source_dirs().iter().flat_map(|d| rust_files(d)).collect()
}

fn display(path: &Path) -> String {
    path.strip_prefix(root()).unwrap_or(path).display().to_string().replace('\\', "/")
}

fn is_test_file(path: &Path) -> bool {
    path.file_name().and_then(|n| n.to_str()) == Some("tests.rs")
}

/// Unit tests live in `<crate>/src/<module>/tests.rs`, never inline in the module file.
#[test]
fn unit_tests_are_in_separate_files() {
    let mut violations = Vec::new();
    for path in all_rust_files().into_iter().filter(|p| !is_test_file(p)) {
        let text = std::fs::read_to_string(&path).unwrap();
        let name = display(&path);
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim();
            if t.starts_with("//") {
                continue;
            }
            if t.starts_with("#[test]") || t.starts_with("mod tests {") || t.starts_with("mod tests{") {
                violations.push(format!("{name}:{}: inline test code – move it to {}", i + 1, tests_path(&name)));
            }
            if t == "mod tests;" && (i == 0 || lines[i - 1].trim() != "#[cfg(test)]") {
                violations.push(format!("{name}:{}: `mod tests;` must be preceded by `#[cfg(test)]`", i + 1));
            }
        }
    }
    assert!(violations.is_empty(), "test layout violations (see AGENTS.md):\n{}", violations.join("\n"));
}

/// Every `tests.rs` belongs to a module file next to its directory (`foo.rs` + `foo/tests.rs`).
#[test]
fn test_files_belong_to_a_module() {
    let mut orphans = Vec::new();
    for path in all_rust_files().into_iter().filter(|p| is_test_file(p)) {
        let dir = path.parent().unwrap();
        let module_file = dir.with_extension("rs");
        let declared = std::fs::read_to_string(&module_file)
            .map(|t| t.lines().any(|l| l.trim() == "mod tests;"))
            .unwrap_or(false);
        if !declared {
            orphans.push(format!(
                "{} is not declared via `#[cfg(test)] mod tests;` in {}",
                display(&path),
                display(&module_file)
            ));
        }
    }
    assert!(orphans.is_empty(), "{}", orphans.join("\n"));
}

fn tests_path(module_file: &str) -> String {
    format!("{}/tests.rs", module_file.trim_end_matches(".rs"))
}

#[test]
fn all_workspace_crates_are_checked() {
    let dirs = source_dirs();
    for member in ["openecraft/src", "crates/openecraft-parts/src", "crates/openecraft-ui/src", "parts-server/src", "parts-manager/src"] {
        assert!(dirs.iter().any(|d| d.ends_with(member)), "{member} missing in {dirs:?}");
    }
}

/// UI crates (the others have no user-visible texts of their own).
fn ui_source_files() -> Vec<PathBuf> {
    ["openecraft/src", "crates/openecraft-shell/src", "crates/openecraft-canvas/src", "crates/openecraft-ui/src", "parts-manager/src", "website/src"]
        .iter()
        .flat_map(|d| rust_files(&root().join(d)))
        .filter(|p| !is_test_file(p))
        .collect()
}

/// Texts shown to the user go through `tr` / `tr_fmt!` (see AGENTS.md, languages): a
/// widget call with a plain string literal is an untranslated text.
#[test]
fn ui_texts_are_translated() {
    let calls = [
        ".button(\"", ".small_button(\"", ".label(\"", ".heading(\"", ".weak(\"", ".strong(\"", ".link(\"", ".menu_button(\"",
        ".collapsing(\"", ".on_hover_text(\"", ".hint_text(\"", ".selectable_label(", ".selected_text(\"", ".hyperlink_to(\"",
        "Button::new(\"", "RichText::new(\"", "Window::new(\"",
    ];
    let mut violations = Vec::new();
    for path in ui_source_files() {
        let text = std::fs::read_to_string(&path).unwrap();
        for (i, line) in text.lines().enumerate() {
            let t = line.trim();
            if t.starts_with("//") {
                continue;
            }
            for call in calls {
                let mut rest = t;
                while let Some(at) = rest.find(call) {
                    let after = &rest[at + call.len()..];
                    rest = after;
                    if !call.ends_with('"') {
                        continue;
                    }
                    let literal: String = after.chars().take_while(|c| *c != '"').collect();
                    let letters = literal.chars().filter(|c| c.is_alphabetic()).count();
                    if letters >= 3 {
                        violations.push(format!("{}:{}: {t}", display(&path), i + 1));
                    }
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "texts shown in the UI must be translated: wrap them in `tr(\"…\")` / `tr_fmt!(…)` and add them to crates/openecraft-i18n/src/catalog/<area>/required.tsv (English, German, French, Spanish; `cargo run -p openecraft-i18n --example tidy` places and sorts them):\n{}",
        violations.join("\n")
    );
}

/// A `DragValue` with a range clamps the value it shows into the range by default, also
/// when nobody edits it: a stored value outside the range (an imported form, a value set
/// by the command line) is changed by looking at it (#365). Every ranged one says how it
/// treats existing values: `clamp_existing_to_range(false)` for data, `(true)` only for
/// UI state that must stay in the range (e.g. an index).
#[test]
fn drag_values_keep_the_values_they_show() {
    let mut violations = Vec::new();
    for path in all_rust_files().into_iter().filter(|p| !is_test_file(p)) {
        let text = std::fs::read_to_string(&path).unwrap();
        for (line, methods) in drag_value_chains(&text) {
            if methods.iter().any(|m| m == "range") && !methods.iter().any(|m| m == "clamp_existing_to_range") {
                violations.push(format!("{}:{line}", display(&path)));
            }
        }
    }
    assert!(violations.is_empty(), "a DragValue with a range changes the value it shows: add `.clamp_existing_to_range(false)`:\n{}", violations.join("\n"));
}

#[test]
fn drag_value_chains_are_read_across_lines() {
    let text = "let a = ui.add(egui::DragValue::new(&mut v.x).speed(0.5));\n\
        // ui.add(egui::DragValue::new(&mut old).range(0..=1));\n\
        ui.add(egui::DragValue::new(&mut f(\"(\", ')'))\n    .range(lo..=hi.min(9))\n    // the unit\n    .suffix(\" mm)\"))\n\
        .on_hover_text(tr(\"x\"));\n";
    let chains = drag_value_chains(text);
    assert_eq!(chains, vec![(1, vec!["speed".to_string()]), (3, vec!["range".to_string(), "suffix".to_string()])]);
}

/// Dependency rules inside `openecraft-core` (see `docs/architecture.md`): a module may
/// refer only to the modules listed for it, which pins the current graph so that no new
/// edge appears unnoticed. Remove an entry from a list when you take a dependency away;
/// add one only with a reason. The layers are the target order; entries that point
/// upwards are the known exceptions.
const CORE_RULES: &[(&str, &[&str])] = &[
    // 1 foundations
    ("geom", &[]),
    ("xml", &[]),
    ("zip", &[]),
    ("sexpr", &[]),
    ("xlsx", &["xml", "zip"]),
    ("params", &[]),
    ("table", &["params"]),
    ("issue", &[]),
    ("keywords", &[]),
    ("formula", &[]),
    ("ttf", &[]),
    ("parallel", &[]),
    ("qr", &[]),
    ("units", &[]),
    ("raster", &[]),
    ("wallscan", &["raster"]),
    // 2 symbols
    ("symbols", &["geom"]),
    ("symlib", &["geom", "model", "symbols"]),
    // 3 the project file format (data only)
    ("model", &["geom", "symbols", "symlib"]),
    // 4 evaluation of the model
    ("index", &["frame", "geom", "model", "sections", "structure", "symbols"]),
    ("netlist", &["device_boxes", "geom", "harness", "issue", "model", "panel", "potentials", "strips", "symbols", "symlib", "wirenum"]),
    ("structure", &["geom", "model", "ops", "sections"]),
    ("sections", &["model"]),
    ("page_tree", &["model", "sections", "structure"]),
    ("frame", &["geom", "model"]),
    ("text", &["frame", "geom", "model", "symbols"]),
    ("numbering", &["frame", "index", "model", "ops", "sections", "structure"]),
    ("arrange", &["geom", "model", "ops", "routing", "symlib"]),
    ("search", &["model", "symbols"]),
    ("unplaced", &["model", "parts", "plc", "plc_hw", "symbols"]),
    ("mounting", &["model"]),
    ("wirenum", &["frame", "model", "netlist"]),
    ("history", &["model"]),
    ("translation", &["model"]),
    ("options", &["model"]),
    ("potentials", &["model", "netlist", "wirenum"]),
    ("functions", &["model", "parts", "properties", "props", "symbols"]),
    ("properties", &["frame", "functions", "model", "parts", "props", "references", "sections", "sizing", "structure", "symbols"]),
    ("props", &["geom", "model", "properties", "symbols", "symlib"]),
    // 5 feature logic and page editing
    ("ops", &["device_boxes", "electrofluid", "geom", "graphics", "harness", "letter_codes", "model", "plc_hw", "sections", "structure", "symbols", "symlib", "text"]),
    ("letter_codes", &["issue", "model", "ops", "parts", "structure", "symbols"]),
    ("panel", &["climate", "electrofluid", "geom", "harness", "issue", "model", "netlist", "parts", "production", "raster", "strips", "symbols", "wallscan"]),
    ("climate", &["model", "panel", "parts"]),
    ("manufacturing", &["geom", "model", "panel", "parts", "production"]),
    ("routing", &["cabledef", "conndef", "device_boxes", "frame", "geom", "model", "netlist", "ops", "symbols", "symlib"]),
    ("routing3d", &["fluid", "geom", "harness", "model", "netlist", "panel", "parallel", "parts", "plc_hw", "potentials", "production"]),
    ("field", &["geom", "issue", "model", "netlist", "panel", "parts", "production", "render", "routing3d", "structure", "svg", "symbols"]),
    ("strips", &["frame", "model", "netlist", "parts", "symbols", "text"]),
    ("plugs", &["frame", "model", "netlist", "parts", "symbols", "text"]),
    ("pinout", &["geom", "issue", "model", "netlist", "parts", "plugs", "potentials", "render", "structure", "svg", "symbols"]),
    ("harness", &["analysis", "geom", "model", "netlist", "plugs", "production", "symbols"]),
    ("nailboard", &["analysis", "geom", "harness", "model", "render", "svg", "symbols"]),
    ("marking", &["index", "model", "netlist", "panel", "strips", "structure", "xlsx"]),
    ("fluid", &["issue", "model", "netlist", "panel", "symbols", "wirenum"]),
    ("references", &["frame", "index", "model", "netlist", "structure", "symbols"]),
    ("electrofluid", &["fluid", "index", "issue", "model", "references", "structure", "symbols"]),
    ("process", &["index", "model", "symbols"]),
    ("plc", &["frame", "model", "netlist", "plc_hw", "symbols", "symlib", "text"]),
    ("plc_hw", &["devdesc", "issue", "model", "ops", "parts", "plc"]),
    ("devdesc", &["model", "parts", "xml"]),
    ("installation", &["electrical", "frame", "geom", "issue", "letter_codes", "loads", "model", "netlist", "ops", "panel", "parts", "protection", "rules", "shortcircuit", "sizing", "symbols"]),
    ("grid", &["issue", "model", "panel", "parts"]),
    ("electrical", &["model", "netlist", "parts", "potentials", "properties", "protection", "sizing"]),
    ("protection", &["electrical", "model", "parts", "sizing"]),
    ("sizing", &["issue", "model", "netlist", "parts", "potentials", "production", "rules", "symbols", "wirenum"]),
    ("inspection", &["electrical", "model", "netlist", "parts", "production", "properties", "protection", "rules", "shortcircuit", "sizing", "table", "xlsx"]),
    ("shortcircuit", &["electrical", "issue", "loads", "model", "netlist", "parts", "production", "protection", "rules", "sizing"]),
    ("loads", &["electrical", "issue", "model", "netlist", "parts", "potentials", "rules", "sizing", "symbols"]),
    ("emc", &["electrical", "issue", "model", "netlist", "parts", "potentials", "routing3d", "rules"]),
    ("safety", &["issue", "model", "sizing"]),
    ("rules", &["electrical", "issue", "model", "netlist", "potentials", "production", "routing3d", "sizing", "symbols"]),
    ("singleline", &["fluid", "geom", "index", "issue", "model", "netlist", "ops", "structure", "symbols"]),
    ("simulation", &["analysis", "electrical", "functions", "geom", "issue", "loads", "model", "netlist", "params", "parts", "pdf", "plc", "production", "properties", "protection", "render", "sizing", "svg", "symbols", "table", "electrofluid", "fluid", "wirenum"]),
    ("snap_lines", &["geom", "model", "symbols"]),
    ("spatial", &["geom", "graphics", "model", "render"]),
    ("cabledef", &["geom", "issue", "model", "ops", "structure"]),
    ("structure_boxes", &["device_boxes", "geom", "issue", "model", "ops", "structure", "symbols"]),
    ("conndef", &["geom", "issue", "model", "netlist", "wirenum"]),
    ("wiring", &["model", "panel", "production"]),
    ("production", &["dxf", "geom", "model", "netlist", "panel", "parts"]),
    ("parts", &["model", "symbols"]),
    ("tables", &["electrical", "index", "inspection", "model", "netlist", "ops", "panel", "parts", "plc", "plugs", "properties", "sizing", "strips", "symbols", "wirenum"]),
    ("revision", &["compare", "geom", "graphics", "model", "review", "structure"]),
    ("review", &["geom", "model", "render", "structure", "symbols"]),
    ("compare", &["model", "panel", "revision", "structure"]),
    ("config", &["macros", "model"]),
    ("macros", &["device_boxes", "model", "ops", "symbols", "symlib"]),
    ("page_templates", &["model", "ops", "structure"]),
    ("subproject", &["model", "options", "structure", "symlib"]),
    ("graphics", &["document", "geom", "model"]),
    ("grips", &["device_boxes", "geom", "graphics", "model", "symbols"]),
    ("document", &["frame", "geom", "model", "ops", "render", "symbols"]),
    ("forms", &["frame", "geom", "graphics", "model", "params", "properties", "qr", "render", "revision", "structure", "symbols", "table"]),
    ("report_blocks", &["analysis", "ext", "forms", "model", "ops", "reports", "strips", "symbols", "table"]),
    ("testkit", &["analysis", "geom", "model", "parts", "symbols"]),
    // 6 derived data, checks, reports, registry
    ("analysis", &["ext", "field", "index", "issue", "model", "netlist", "panel", "parallel", "production", "revision", "routing3d", "table"]),
    ("cross_select", &["analysis", "model", "netlist", "panel", "symbols"]),
    ("checks", &["analysis", "cabledef", "climate", "conndef", "device_boxes", "electrofluid", "emc", "ext", "fluid", "frame", "grid", "harness", "index", "installation", "integration", "issue", "letter_codes", "loads", "model", "mounting", "netlist", "panel", "parts", "pinout", "plc", "plc_hw", "plugs", "potentials", "preplanning", "process", "production", "reports", "routing3d", "rules", "safety", "shortcircuit", "singleline", "sizing", "strips", "structure", "structure_boxes", "symbols", "translation", "wirenum", "wiring"]),
    ("reports", &["analysis", "checks", "climate", "electrical", "electrofluid", "ext", "field", "fluid", "frame", "geom", "harness", "index", "inspection", "installation", "issue", "loads", "marking", "model", "netlist", "page_tree", "panel", "params", "parts", "plc", "plc_hw", "plugs", "process", "production", "properties", "protection", "revision", "routing3d", "rules", "safety", "shortcircuit", "sizing", "strips", "structure", "symbols", "table", "text"]),
    ("ext", &["analysis", "issue", "model", "params", "simulation", "table"]),
    ("exporters", &["aml", "analysis", "dwg", "dxf", "export3d", "ext", "freecad", "harness", "harness_export", "kbl", "kicad", "marking", "model", "nailboard", "page_select", "params", "pdf", "pinout", "plc", "plugs", "reports", "svg", "translation", "wire_machines", "xlsx"]),
    // 7 output and exchange formats
    ("render", &["analysis", "cabledef", "conndef", "device_boxes", "document", "electrofluid", "forms", "frame", "geom", "graphics", "index", "installation", "macro_boxes", "model", "netlist", "panel", "parts", "potentials", "production", "props", "references", "report_blocks", "review", "revision", "structure", "structure_boxes", "symbols", "text", "wirenum"]),
    ("svg", &["analysis", "frame", "geom", "model", "render", "symbols", "text"]),
    ("pdf", &["analysis", "document", "frame", "geom", "model", "page_tree", "render", "structure", "symbols", "text", "ttf"]),
    ("pdf_comments", &["geom", "model", "review"]),
    ("page_select", &["model", "structure"]),
    ("settings_scheme", &["model"]),
    ("macro_boxes", &["geom", "macros", "model", "ops"]),
    ("device_boxes", &["geom", "model", "ops", "structure", "symbols"]),
    ("preplanning", &["index", "issue", "macros", "model", "structure"]),
    ("dxf", &["analysis", "frame", "geom", "graphics", "model", "render", "symbols", "text"]),
    ("dxf_import", &["frame", "geom", "model", "ops", "symbols"]),
    ("epr", &["frame", "geom", "installation", "model", "panel", "structure", "symbols", "symlib"]),
    ("importers", &["epr", "ext", "params"]),
    ("dwg", &["analysis", "dxf", "dxf_import", "model", "panel", "production"]),
    ("export3d", &["document", "model", "panel", "parts", "solidcraft"]),
    ("kbl", &["analysis", "harness", "model", "netlist", "parts", "plugs", "production", "routing3d", "xml", "zip"]),
    ("harness_export", &["analysis", "export3d", "harness", "model", "plugs", "production"]),
    ("wire_machines", &["analysis", "harness_export", "model", "xml"]),
    ("aml", &["devdesc", "model", "netlist", "parts", "plc", "plc_hw", "xml"]),
    ("kicad", &["analysis", "device_boxes", "frame", "geom", "model", "netlist", "ops", "parts", "sexpr", "symbols", "symlib"]),
    ("freecad", &["export3d", "model", "panel", "xml", "zip"]),
    ("solidcraft", &["zip"]),
    ("integration", &["analysis", "freecad", "issue", "kicad", "model", "netlist", "panel", "parts", "wiring"]),
    // 8 project files, sharing, verification
    ("collab", &["inspection", "model", "report_blocks", "review"]),
    ("archive", &["analysis", "document", "ext", "model", "pdf", "reports", "storage", "zip"]),
    ("storage", &["archive", "document", "model", "parallel"]),
    ("projects", &["archive", "index", "issue", "model", "properties", "storage", "verify"]),
    ("share", &["archive", "model", "parts"]),
    ("project_wizard", &["geom", "grid", "model", "panel", "parts", "potentials", "sample", "sections", "sizing", "structure"]),
    ("project_templates", &["config", "formula", "model", "parts", "potentials", "sample", "structure"]),
    ("verify", &["analysis", "issue", "model", "options", "properties", "structure", "symbols"]),
    ("sample", &["electrofluid", "geom", "harness", "model", "netlist", "ops", "panel", "parts", "pinout", "potentials", "review", "revision", "sections", "simulation", "sizing", "structure", "symbols", "wirenum"]),
];

#[test]
fn core_modules_respect_the_layer_rules() {
    let deps = core_module_dependencies();
    let mut violations = Vec::new();
    for (module, allowed) in CORE_RULES {
        let Some(found) = deps.get(*module) else {
            violations.push(format!("{module}: no such module in openecraft-core (update CORE_RULES)"));
            continue;
        };
        for dep in found {
            if !allowed.contains(&dep.as_str()) {
                violations.push(format!("{module} must not refer to crate::{dep}"));
            }
        }
    }
    assert!(violations.is_empty(), "layer rule violations in openecraft-core (see docs/architecture.md):
{}", violations.join("
"));
}

#[test]
fn crate_references_are_parsed_from_paths_and_lists() {
    let refs = crate_references("use crate::geom::P;
use crate::{model, netlist::Netlist, self};
let x = crate::panel::snap(1.0);");
    let v: Vec<&str> = refs.iter().map(String::as_str).collect();
    assert_eq!(v, ["geom", "model", "netlist", "panel"]);
}

/// The editor names core modules as `openecraft_core::…` instead of re-exporting
/// them as `crate::…`, so that UI code and model code stay distinguishable.
#[test]
fn the_editor_names_core_modules_explicitly() {
    let main = std::fs::read_to_string(root().join("openecraft/src/main.rs")).unwrap();
    let offending: Vec<&str> = main.lines().filter(|l| l.trim_start().starts_with("use openecraft_core::") || l.trim_start().starts_with("pub use openecraft_core::")).collect();
    assert!(offending.is_empty(), "main.rs must not re-export core modules:
{}", offending.join("
"));
}

/// Text files of the repository have no UTF-8 byte order mark: tools reading the
/// manifests or sources (TOML parsers, scripts) need not cope with one.
#[test]
fn text_files_have_no_byte_order_mark() {
    let mut files: Vec<PathBuf> = vec![root().join("Cargo.toml")];
    for dir in source_dirs() {
        let krate = dir.parent().unwrap().to_path_buf();
        files.push(krate.join("Cargo.toml"));
        files.extend(rust_files(&dir));
    }
    for f in ["README.md", "AGENTS.md", ".claude/launch.json"] {
        files.push(root().join(f));
    }
    let marked: Vec<String> = files.iter().filter(|f| std::fs::read(f).is_ok_and(|b| b.starts_with(b"\xef\xbb\xbf"))).map(|f| display(f)).collect();
    assert!(marked.is_empty(), "remove the byte order mark of {marked:?}");
}

/// `mkdir` fails on a directory of the checkout, and a shared one would add its files to
/// the release.
#[test]
fn the_release_workflow_collects_files_in_a_new_directory() {
    let workflow = std::fs::read_to_string(root().join(".github/workflows/release.yml")).unwrap();
    let dirs: Vec<&str> = workflow.lines().filter_map(|l| l.trim().strip_prefix("mkdir ")).collect();
    assert!(!dirs.is_empty(), "no mkdir found in the release workflow");
    for dir in dirs {
        assert!(!root().join(dir).exists(), "{dir} is a directory of the checkout");
    }
}

/// CI compiles the programs once per platform and the pages once; the packages and the
/// Docker images take those builds. The images replace the stages of the Dockerfile
/// that compile with a folder the job `docker` lays out as these stages leave it.
#[test]
fn ci_compiles_once_and_the_images_take_its_builds() {
    let read = |path: &str| std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}")).replace("\r\n", "\n");
    let ci = read(".github/workflows/ci.yml");
    let dockerfile = read("installer/docker/Dockerfile");
    assert!(!ci.contains("cargo build"), "ci.yml compiles through the build scripts");
    for (script, programs) in [
        ("installer\\windows\\build.ps1", "installer\\windows\\build.ps1 -Programs"),
        ("installer/linux/build.sh", "installer/linux/build.sh programs"),
        ("installer/macos/build.sh", "installer/macos/build.sh programs"),
    ] {
        assert_eq!(ci.matches(programs).count(), 1, "ci.yml builds the programs of {script} once");
        assert!(ci.matches(script).count() > 1, "ci.yml packages with {script}");
    }
    let stages = ["build", "web-compressed", "website-build"];
    for stage in stages {
        assert!(dockerfile.contains(&format!(" AS {stage}\n")), "Dockerfile: stage {stage}");
        assert!(ci.contains(&format!("build-contexts: {stage}=${{{{ runner.temp }}}}/docker\n")), "ci.yml replaces {stage}");
    }
    let mut copies = 0;
    for line in dockerfile.lines() {
        let Some((stage, rest)) = line.strip_prefix("COPY --from=").and_then(|rest| rest.split_once(' ')) else { continue };
        if !stages.contains(&stage) {
            continue;
        }
        let source = rest.split(' ').next().unwrap();
        let folder = match source.strip_suffix('/') {
            Some(folder) => folder,
            None => &source[..source.rfind('/').unwrap()],
        };
        assert!(ci.contains(&format!("path: ${{{{ runner.temp }}}}/docker{folder}\n")), "ci.yml lays out {folder} for {line}");
        copies += 1;
    }
    assert_eq!(copies, 6, "the images copy the servers, the licenses and three web folders");
}

/// `snap pack` refuses licenses missing in the list of snapd, which fails the release.
#[test]
fn the_snap_names_only_licenses_snapd_knows() {
    let manifest = std::fs::read_to_string(root().join("installer/linux/snap/snapcraft.yaml")).unwrap();
    let license = manifest.lines().find(|l| l.starts_with("license:")).expect("license of the snap");
    for unknown in ["Ubuntu-font-1.0", "Bitstream-Vera"] {
        assert!(!license.contains(unknown), "snapd does not know {unknown}");
    }
}

/// The legal notice of an operator has the same fields and variables wherever it is
/// set: the website, the web editor, both servers and their Docker images.
#[test]
fn the_legal_notice_is_set_the_same_way_everywhere() {
    let read = |path: &str| std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}")).replace("\r\n", "\n");
    let config = read("openecraft/config.js");
    let website = read("website/src/links.rs");
    let dockerfile = read("installer/docker/Dockerfile");
    let editor_image = dockerfile.split("AS editor-web").nth(1).and_then(|rest| rest.split("\nFROM ").next()).expect("the image of the web editor");
    let compose = read("installer/docker/compose.yaml");
    let examples = [read("parts-server/parts-server.example.toml"), read("project-server/project-server.example.toml")];
    let docs = [read("docs/installation.md"), read("docs/parts-server.md"), read("docs/project-server.md")];
    for (name, variable) in openecraft_parts::legal::FIELDS {
        assert!(config.contains(&format!("\n        {name}: \"")), "openecraft/config.js: {name}");
        assert!(config.contains(variable), "openecraft/config.js names {variable}");
        assert!(website.contains(&format!("(\"{name}\", \"{variable}\")")), "website/src/links.rs: {name}");
        assert!(editor_image.contains(&format!("{variable}=")), "Dockerfile, editor-web: {variable}");
        assert!(compose.contains(&format!("  {variable}: ${{{variable}:-}}")), "compose.yaml: {variable}");
        for example in &examples {
            assert!(example.contains(&format!("\n# {name} = \"")), "example configuration: {name}");
            assert!(example.contains(variable.trim_start_matches("OPENECRAFT_LEGAL")), "example configuration: {variable}");
        }
        for text in &docs {
            assert!(text.contains(variable), "the documentation names {variable}");
        }
    }
    assert_eq!(compose.matches("<<: *legal").count(), 4, "every service of compose.yaml takes the legal notice");
    // The page of the web editor loads the settings before the editor starts; its
    // images write them at every start.
    let page = read("openecraft/index.html");
    assert!(page.contains("rel=\"copy-file\" href=\"config.js\"") && page.contains("<script src=\"config.js\"></script>"));
    let manager = read("parts-manager/index.html");
    assert!(manager.contains("rel=\"copy-file\" href=\"../openecraft/config.js\"") && manager.contains("<script src=\"config.js\"></script>"));
    assert!(editor_image.contains("installer/docker/website-config.sh /docker-entrypoint.d/"));
    assert!(read("installer/docker/editor-web.conf").contains("location = /config.js {\n        alias /tmp/openecraft/config.js;"));
    assert!(read("installer/docker/website.conf").contains("location = /editor/config.js {\n        alias /tmp/openecraft/config.js;"));
}

/// The servers a web editor starts with are set like the legal notice: in config.js
/// beside the page, by the Docker images and in the documentation.
#[test]
fn the_servers_of_a_web_editor_are_set_the_same_way_everywhere() {
    let read = |path: &str| std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}")).replace("\r\n", "\n");
    let writer = read("installer/docker/website-config.sh");
    let dockerfile = read("installer/docker/Dockerfile");
    let editor_image = dockerfile.split("AS editor-web").nth(1).and_then(|rest| rest.split("\nFROM ").next()).expect("the image of the web editor");
    let compose = read("installer/docker/compose.yaml");
    let docs = read("docs/installation.md");
    for (name, variable) in [("partsServer", "OPENECRAFT_PARTS_SERVER_URL"), ("projectServer", "OPENECRAFT_PROJECT_SERVER_URL")] {
        for config in ["openecraft/config.js", "website/config.js"] {
            let text = read(config);
            assert!(text.contains(&format!("\n    {name}: \"")) && text.contains(variable), "{config}: {name}");
        }
        assert!(writer.contains(&format!("setting(\"    \", \"{name}\", \"{variable}\")")), "website-config.sh: {name}");
        assert!(editor_image.contains(&format!("{variable}=")), "Dockerfile, editor-web: {variable}");
        assert!(compose.contains(&format!("{variable}: ${{{variable}:-}}")), "compose.yaml: {variable}");
        assert!(docs.contains(name) && docs.contains(variable), "docs/installation.md: {name}");
    }
}
