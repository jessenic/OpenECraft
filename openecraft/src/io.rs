//! Files of the editor. Dialogs, the browser file picker and downloads are
//! implemented in `openecraft_ui::io`.

pub use openecraft_ui::io::short_name;
use openecraft_core::archive::{self, Conversion};
use openecraft_core::model::Project;
use openecraft_core::storage::folder::{self, Tracked};
use openecraft_i18n::tr;
use std::path::Path;
use openecraft_ui::io::{FileKind, Guard, Handle, Write};
use openecraft_core::storage::Files;
use openecraft_ui::part_editor::ModelKind;

/// What a file is opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Project,
    /// Import into the parts database.
    Parts,
    /// 2D / 3D model of a part.
    Model(ModelKind),
    /// Macro library (JSON) to merge.
    Macros,
    /// A project file that starts a new project (project template).
    ProjectTemplate,
    /// PLC symbol table (CSV).
    PlcTable,
    /// Symbol library (JSON) to merge into the project.
    Symbols,
    /// Title blocks (JSON) to add to the project.
    Forms,
    /// The project file of another program, opened by an importer.
    ImportProject,
    /// A drawing (DXF, DWG) to import as a page.
    Drawing,
    /// The netlist of a board designed in KiCad, to add the board as a device.
    KicadBoard,
    /// A floor plan on paper (PDF, picture) to put under a level (its id).
    FloorPlan(u64),
    /// A table (CSV) changed in a spreadsheet.
    Table(openecraft_core::tables::TableKind),
    /// Translation dictionary (CSV) of the project texts.
    Dictionary,
    /// Another project that gets report pages of this one.
    OutputTarget,
    /// PLC hardware configuration (AutomationML).
    Aml,
    /// Device descriptions of PLC hardware (GSDML, ESI).
    DeviceDescription,
    /// Structure template (JSON) to apply to the project.
    StructureTemplate,
    /// A file to embed as a document page.
    Document,
    /// A bitmap to place on a page.
    Image,
    /// A bitmap for the selected image element of a title block or report form.
    FormImage,
    /// The fallback image of the part picture selected in the symbol editor.
    SymbolPicture,
    /// The logo of the project.
    Logo,
    /// Page templates (JSON) to add to the project.
    PageTemplates,
    /// A project to compare with.
    Compare,
    /// Change requests (CSV, JSON) of another system.
    ChangeRequests,
    /// A PDF export of the project with comments of a reviewer.
    PdfComments,
    /// Pre-planning segments and devices (CSV, Excel).
    Preplanning,
    /// Check scheme (JSON): checks switched off and message levels.
    CheckScheme,
    /// Settings scheme (JSON) of a project.
    SettingsScheme,
    /// Customer rule sets (JSON) to add to the project.
    RuleSets,
    /// Property library (JSON) to merge into the project.
    PropertyLibrary,
    /// Edited subproject to insert into the project.
    Subproject,
    /// A file of an ERP, PDM, PLM, ECAD, MCAD, procurement system or wiring machine.
    Integration,
    /// Ribbon customisation (JSON) exported before.
    Ribbon,
    /// Favorites of the Insert center (JSON) exported before.
    Favorites,
}

impl FileKind for Purpose {
    fn writable(self) -> bool {
        self == Purpose::Project
    }

    fn filter(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Purpose::Project => (tr("OpenECraft project or archive"), &[PROJECT_EXT, "oecz", INDEX_EXT, "json"]),
            Purpose::ProjectTemplate => (tr("OpenECraft project template"), &[PROJECT_EXT, "oecz", INDEX_EXT, "json"]),
            Purpose::Compare | Purpose::Subproject => (tr("OpenECraft project"), &[PROJECT_EXT, INDEX_EXT, "json"]),
            Purpose::OutputTarget => (tr("OpenECraft project"), &[PROJECT_EXT, "json"]),
            Purpose::ChangeRequests => (tr("Change requests (CSV, JSON)"), &["csv", "json", "txt"]),
            Purpose::PdfComments => (tr("PDF with comments"), &["pdf"]),
            Purpose::Preplanning => (tr("Pre-planning (CSV, Excel)"), &["csv", "xlsx", "txt"]),
            Purpose::CheckScheme => (tr("Check scheme (JSON)"), &["json"]),
            Purpose::SettingsScheme => (tr("Settings scheme (JSON)"), &["json"]),
            Purpose::Parts => (tr("Parts (CSV, JSON, BMEcat, EPLAN XML, EDZ, ZIP)"), &["csv", "json", "xml", "txt", "edz", "zip"]),
            Purpose::Model(kind) => kind.filter(),
            Purpose::Macros => (tr("Window macros (JSON, EMA, EDZ)"), &["json", "ema", "edz"]),
            Purpose::PlcTable => ("PLC symbol table (CSV)", &["csv", "txt"]),
            Purpose::Symbols => (tr("Symbol library (JSON, EMA, EDZ, KiCad)"), &["json", "ema", "edz", "kicad_sym"]),
            Purpose::Forms => (tr("OpenECraft title blocks and report schemes (JSON)"), &["json"]),
            Purpose::StructureTemplate => (tr("OpenECraft structure template (JSON)"), &["json"]),
            Purpose::PageTemplates => (tr("OpenECraft page templates (JSON)"), &["json"]),
            Purpose::RuleSets => (tr("OpenECraft rule sets (JSON)"), &["json"]),
            Purpose::PropertyLibrary => (tr("OpenECraft property library (JSON)"), &["json"]),
            Purpose::Image | Purpose::FormImage | Purpose::Logo | Purpose::SymbolPicture => (tr("Images (PNG, JPEG)"), &["png", "jpg", "jpeg"]),
            Purpose::Document => (tr("Documents"), &["pdf", "docx", "doc", "xlsx", "xls", "pptx", "odt", "ods", "png", "jpg", "jpeg", "txt", "*"]),
            Purpose::Table(_) => (tr("CSV or Excel"), &["csv", "txt", "xlsx"]),
            Purpose::Dictionary => ("CSV", &["csv", "txt"]),
            // The importers of plugins read further files.
            Purpose::ImportProject => (tr("Project of another program"), &["epr", "*"]),
            Purpose::Drawing => (tr("Drawing (DXF, DWG)"), &["dxf", "dwg"]),
            Purpose::KicadBoard => (tr("KiCad netlist"), &["net"]),
            Purpose::FloorPlan(_) => (tr("Floor plan (PDF, PNG, JPEG, TIFF)"), &["pdf", "png", "jpg", "jpeg", "tif", "tiff", "gif", "webp", "bmp"]),
            Purpose::Aml => ("AutomationML", &["aml", "xml"]),
            Purpose::Integration => (tr("Files of other systems (CSV, JSON, KiCad, FreeCAD)"), &["csv", "json", "txt", "net", "FCStd", "fcstd"]),
            Purpose::DeviceDescription => (tr("Device description (GSDML, ESI)"), &["xml"]),
            Purpose::Ribbon => (tr("Ribbon (JSON)"), &["json"]),
            Purpose::Favorites => (tr("Favorites (JSON)"), &["json"]),
        }
    }
}

pub type FileIo = openecraft_ui::io::FileIo<Purpose>;
pub type Loaded = openecraft_ui::io::Loaded<Purpose>;

pub const PROJECT_EXT: &str = "oec";
pub use openecraft_core::storage::INDEX_EXT;

/// The path names the index file of a split project.
pub fn is_split(path: &str) -> bool {
    folder::is_index(Path::new(path))
}

/// The project of a file the user opened: a project file or an archive (`true`)
/// from its content, a split project from the folder of its index file.
pub fn read_project(name: &str, bytes: &[u8]) -> Result<(Project, Conversion, bool), String> {
    open_project(name, bytes).map(|(prj, conv, archive, _)| (prj, conv, archive))
}

/// Like [`read_project`], for the project to edit: with the files of a split
/// project as they were read, for saving it.
pub fn open_project(name: &str, bytes: &[u8]) -> Result<(Project, Conversion, bool, Option<Tracked>), String> {
    if !is_split(name) {
        let (prj, conv) = archive::read_project(bytes)?;
        return Ok((prj, conv, archive::is_archive(bytes), None));
    }
    if !openecraft_ui::io::has_file_system() {
        return Err(tr("A split project is a folder of files: the browser cannot open it. Convert it to a project file (.oec) or an archive (.oecz) first.").into());
    }
    let (prj, conv, tracked) = folder::open_tracked(Path::new(name))?;
    Ok((prj, conv, false, Some(tracked)))
}

/// The project of a folder picked in the browser: the split project of the index
/// `index` the user chose as a file (see [`folder::pick`]).
pub fn open_folder(index: &str, files: Vec<(String, Vec<u8>)>) -> Result<(Project, Conversion), String> {
    folder::open_picked(short_name(index), files)
}

/// [`open_folder`] with the place to save it back to (`handle`: the picked folder).
pub fn open_folder_target(index: &str, files: Vec<(String, Vec<u8>)>, handle: Handle) -> Result<(Project, Conversion, WebTarget), String> {
    let (found, files) = folder::read_picked(short_name(index), files)?;
    let (prj, conv) = openecraft_core::storage::join(&files)?;
    // Paths begin with the picked folder; writes go below it.
    let inside = found.split_once('/').map_or("", |(_, rest)| rest);
    let (dir, name) = inside.rsplit_once('/').map_or((String::new(), inside.to_string()), |(dir, name)| (format!("{dir}/"), name.to_string()));
    Ok((prj, conv, WebTarget::Folder { handle, dir, index: name, files }))
}

/// Where Save writes a project the browser opened with a [`Handle`].
pub enum WebTarget {
    /// A project file or (`archive`) an archive.
    File { handle: Handle, archive: bool },
    /// The folder of a split project: the folder of the index below the picked one
    /// (`dir`: empty or ending in `/`), the name of the index and the files of the
    /// project as they were read or last saved.
    Folder { handle: Handle, dir: String, index: String, files: Files },
}

impl WebTarget {
    pub fn handle(&self) -> Handle {
        match self {
            WebTarget::File { handle, .. } | WebTarget::Folder { handle, .. } => *handle,
        }
    }

    /// What saving `prj` writes (`archive`: the archive of the project) and, for a
    /// folder, its files after that.
    pub fn write(&self, prj: &Project, archive: impl FnOnce() -> Vec<u8>) -> Result<(Write, Option<Files>), String> {
        match self {
            WebTarget::File { archive: true, .. } => Ok((Write::File(archive()), None)),
            WebTarget::File { .. } => Ok((Write::File(prj.to_json().into_bytes()), None)),
            WebTarget::Folder { dir, index, files, .. } => {
                let new = openecraft_core::storage::split(prj)?;
                let (write, after) = folder_write(dir, index, files, new);
                Ok((write, Some(after)))
            }
        }
    }
}

/// The files to write and remove when a split project in `dir` (index `index`)
/// that holds `old` is saved as `new`, and the files of the folder after that.
///
/// The browser writes file by file, without the journal of the desktop program:
/// the index comes after the pages and records it lists, files of deleted pages
/// are removed after it. Embedded files are not removed: a page that another
/// program added may use them (the desktop program removes those left over). The
/// write is refused while the journal of a stopped save is there, and when another
/// program changed a file that it writes or removes since the project was read
/// (the guards); files others changed and the project did not are left as they are.
fn folder_write(dir: &str, index: &str, old: &Files, new: Files) -> (Write, Files) {
    use openecraft_core::storage::{EMBEDDED, INDEX};
    let path = |name: &str| if name == INDEX { format!("{dir}{index}") } else { format!("{dir}{name}") };
    let (mut writes, removes) = folder::changes(old, &new);
    writes.sort_by_key(|name| name == INDEX);
    let removes: Vec<String> = removes.into_iter().filter(|name| !name.starts_with(EMBEDDED)).collect();
    let mut guards = vec![Guard { path: format!("{dir}{}", folder::JOURNAL), was: None }];
    // An embedded file is named by its content: any file of its name is the same.
    guards.extend(writes.iter().chain(&removes).filter(|name| !name.starts_with(EMBEDDED)).map(|name| Guard { path: path(name), was: old.get(name).cloned() }));
    let write = Write::Folder { writes: writes.iter().map(|name| (path(name), new[name].clone())).collect(), removes: removes.iter().map(|name| path(name)).collect(), guards };
    let mut after = new;
    for (name, content) in old {
        if name.starts_with(EMBEDDED) && !after.contains_key(name) {
            after.insert(name.clone(), content.clone());
        }
    }
    (write, after)
}

/// The message of a write back to a folder that another program changed.
pub fn folder_changed(dir: &str, changed: &[String]) -> String {
    if changed.iter().any(|path| path.strip_prefix(dir) == Some(folder::JOURNAL)) {
        return folder::save_stopped();
    }
    let names: Vec<&str> = changed.iter().map(|path| path.strip_prefix(dir).unwrap_or(path)).collect();
    folder::changed_by_both(&names)
}

/// The files of a picked folder to read for the split project of `index`; all index
/// files when there is none to pick, so that opening says why.
pub fn folder_files(index: &str, paths: &[String]) -> Vec<usize> {
    match folder::pick(short_name(index), paths) {
        Ok(picked) => picked.into_iter().map(|(at, _)| at).collect(),
        Err(_) => (0..paths.len()).filter(|&at| is_split(&paths[at])).collect(),
    }
}

/// Writes the project to `path`: a project file, or for an index file the changes
/// to the folder of a split project (`tracked`: its files as the project was read,
/// see [`folder::save_tracked`]). Returns the number of files of the folder another
/// program changed meanwhile: they were kept and are not in `prj`.
pub fn write_project(io: &FileIo, path: &str, prj: &Project, tracked: &mut Option<Tracked>) -> Result<usize, String> {
    if is_split(path) {
        folder::save_tracked(Path::new(path), prj, tracked).map(|saved| saved.foreign)
    } else {
        io.save_to(path, &prj.to_json()).map(|_| 0)
    }
}

#[cfg(test)]
mod tests;
