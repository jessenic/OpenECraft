//! The split format on disk: a project folder with the index file (`<name>.oecp`)
//! and the folders `pages`, `data` and `files` next to it. Other files of the folder
//! are left alone; a folder without a `.gitattributes` gets one, so that git leaves
//! the files as they are.
//!
//! A project has thousands of files, so what a save costs is counted in files:
//!
//! - A save writes the files that changed and removes those of deleted pages and
//!   records. A working copy that remembers the files as it read them ([`Tracked`])
//!   neither reads the folder again nor writes a page it did not change, and it
//!   tells its own changes from those of another program (git, another editor).
//! - A save is one step: the changed files are written next to the old ones, a
//!   journal names them, and only then they take their places. A crash before the
//!   journal leaves the project as it was; after it, the next access finishes the
//!   save. (A power failure can still lose what the system had not written yet.)
//! - Files are found with the times and sizes the folder listing gives, and read
//!   and written on all threads.

use super::{join, sha256, split, split_since, Files, EMBEDDED, INDEX, INDEX_EXT};
use crate::archive::Conversion;
use crate::model::Project;
use crate::parallel::par_map;
use openecraft_i18n::{io_error, tr, tr_fmt};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Folders of the format next to the index.
const FOLDERS: [&str; 3] = ["pages", "data", "files"];
const TMP: &str = ".tmp";
/// Names the files of a save that are written but not in their places yet.
pub const JOURNAL: &str = ".oecp-save";
/// Written into a project folder that has none: git must not convert line ends (a
/// saved project would differ from its files, embedded files would be damaged) and
/// merges the JSON files with the merge driver, once it is set up (`merge`).
const ATTRIBUTES_FILE: &str = ".gitattributes";
const ATTRIBUTES: &str = "# OpenECraft split project: no conversion of line ends, merged record by record\n# (git config merge.openecraft.driver, see docs/command-line.md).\n*.oecp -text merge=openecraft\npages/*.json -text merge=openecraft\ndata/**/*.json -text merge=openecraft\nfiles/** binary\n";

/// Written with it: the journal and the temporary files of a save are no part of
/// the project.
const IGNORE_FILE: &str = ".gitignore";
const IGNORE: &str = "# OpenECraft: files of a save in progress\n.oecp-save\n.oecp-save.tmp\n*.tmp\n";

/// The path names the index of a split project.
pub fn is_index(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case(INDEX_EXT))
}

/// Where a split project saved as `chosen` goes: there, if the folder is empty or
/// holds this project already, otherwise into a new folder named like the project (a
/// split project needs a folder of its own).
pub fn place(chosen: &Path) -> PathBuf {
    let mut index = chosen.to_path_buf();
    if !is_index(chosen) {
        index.as_mut_os_string().push(format!(".{INDEX_EXT}"));
    }
    let dir = folder(&index);
    let free = index.is_file() || std::fs::read_dir(dir).map_or(true, |mut entries| entries.next().is_none());
    match (free, index.file_stem(), index.file_name()) {
        (false, Some(stem), Some(name)) => dir.join(stem).join(name),
        _ => index,
    }
}

/// The files of a split project among those of a folder the user picked (a browser
/// hands over a folder as paths below it, separated by `/`): the index named like
/// `index` nearest to the top (any index if none is), and the files of the format
/// next to it, each with its name in [`Files`]. Hidden folders (`.git`) are skipped.
/// A folder with the journal of a stopped save ([`JOURNAL`] next to the index) is
/// refused: only the desktop program finishes that save.
pub fn pick(index: &str, paths: &[String]) -> Result<Vec<(usize, String)>, String> {
    let file_name = |path: &str| path.rsplit('/').next().unwrap_or(path).to_string();
    let depth = |at: usize| paths[at].matches('/').count();
    let indexes: Vec<usize> = (0..paths.len()).filter(|&at| is_index(Path::new(&paths[at])) && !paths[at].split('/').any(|part| part.starts_with('.'))).collect();
    let named: Vec<usize> = indexes.iter().copied().filter(|&at| file_name(&paths[at]).eq_ignore_ascii_case(&file_name(index))).collect();
    let candidates = if named.is_empty() { indexes } else { named };
    let Some(top) = candidates.iter().map(|&at| depth(at)).min() else {
        return Err(tr("The folder holds no split project (.oecp file).").to_string());
    };
    let found: Vec<usize> = candidates.into_iter().filter(|&at| depth(at) == top).collect();
    if found.len() > 1 {
        return Err(tr("The folder holds several split projects: choose the folder of one of them.").to_string());
    }
    let at = found[0];
    let dir = paths[at].rsplit_once('/').map(|(dir, _)| format!("{dir}/")).unwrap_or_default();
    if paths.iter().any(|path| path.strip_prefix(&dir) == Some(JOURNAL)) {
        return Err(save_stopped());
    }
    let mut picked = vec![(at, INDEX.to_string())];
    for (i, path) in paths.iter().enumerate() {
        if let Some(name) = path.strip_prefix(&dir).filter(|name| i != at && *name != INDEX && confined(name)) {
            picked.push((i, name.to_string()));
        }
    }
    Ok(picked)
}

/// The project of the files of a picked folder (path and content, see [`pick`]).
pub fn open_picked(index: &str, files: Vec<(String, Vec<u8>)>) -> Result<(Project, Conversion), String> {
    join(&read_picked(index, files)?.1)
}

/// The path of the index among the files of a picked folder and the files of its
/// project (see [`pick`]).
pub fn read_picked(index: &str, files: Vec<(String, Vec<u8>)>) -> Result<(String, Files), String> {
    let paths: Vec<String> = files.iter().map(|(path, _)| path.clone()).collect();
    let names = pick(index, &paths)?;
    let found = names.first().map(|(at, _)| paths[*at].clone()).unwrap_or_default();
    let mut contents: Vec<Option<Vec<u8>>> = files.into_iter().map(|(_, content)| Some(content)).collect();
    Ok((found, names.into_iter().filter_map(|(at, name)| Some((name, contents[at].take()?))).collect()))
}

/// A save of the project in the folder was stopped and has not been finished.
pub fn save_stopped() -> String {
    tr("A save of this project was stopped before it was finished. Open the project once in the desktop program, which finishes the save, then open it here again.").to_string()
}

/// Files that another program changed in the folder and the open project changed too.
pub fn changed_by_both(names: &[&str]) -> String {
    let more = if names.len() > 5 { ", \u{2026}" } else { "" };
    tr_fmt!("Changed in the project folder by another program and also in the open project: {}{}. Save the project under another name, or open it again and repeat the changes", names.iter().take(5).copied().collect::<Vec<_>>().join(", "), more)
}

/// What a save of the files `new` changes in a folder that holds `old`: the names of
/// the files to write (new or changed) and of those to remove.
pub fn changes(old: &Files, new: &Files) -> (Vec<String>, Vec<String>) {
    let writes = new.iter().filter(|(name, content)| old.get(*name) != Some(content)).map(|(name, _)| name.clone()).collect();
    let removes = old.keys().filter(|name| !new.contains_key(*name)).cloned().collect();
    (writes, removes)
}

/// The files of a project folder as a working copy knows them: as they were when it
/// read the project or last saved it, and the project it saved. A save compares the
/// folder and the project with them.
///
/// It can be stored with a session that is restored later (the editor keeps the
/// project between runs): the files may change while the program is closed, and
/// only the stamps of the time the project was read tell that.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tracked {
    index: PathBuf,
    files: BTreeMap<String, Stamp>,
    /// The project of the last save: what equals it needs no writing. None after
    /// reading, as a project that was read may differ from its files (conversions).
    #[serde(skip)]
    last: Option<Project>,
    /// The files another program had changed at the last save.
    #[serde(skip)]
    foreign: BTreeSet<String>,
}

impl Tracked {
    /// For a project whose files were not seen when it was read (a session restored
    /// without its stamps): nothing is known, so a save overwrites no file that
    /// differs from the project, and names those files.
    pub fn unknown(index: &Path) -> Tracked {
        Tracked { index: index.to_path_buf(), ..Default::default() }
    }

    /// The files are those of the project of this index file.
    pub fn is_for(&self, index: &Path) -> bool {
        self.index == index
    }

    /// The files another program had changed at the last save ([`Saved::foreign`]):
    /// what [`super::take_over`] takes from the project read again.
    pub fn foreign(&self) -> &BTreeSet<String> {
        &self.foreign
    }
}

/// A file as it was seen: unchanged while size and time are the same.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Stamp {
    len: u64,
    modified: Option<SystemTime>,
    /// Hash of the content; none for embedded files, whose name is their hash.
    hash: String,
}

/// What [`save_tracked`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Saved {
    /// Files written or removed.
    pub changed: usize,
    /// Files another program changed since the project was read. They were left as
    /// they are: the project in memory lacks their changes until it is read again.
    pub foreign: usize,
}

/// Reads the project of an index file.
pub fn open(index: &Path) -> Result<(Project, Conversion), String> {
    open_tracked(index).map(|(prj, conv, _)| (prj, conv))
}

/// Reads the project of an index file and remembers its files for [`save_tracked`].
pub fn open_tracked(index: &Path) -> Result<(Project, Conversion, Tracked), String> {
    recover(index)?;
    let (listed, _) = list(index)?;
    let read = par_map(&listed, |file| read_file(&file.path).map(|content| (hash(&file.name, &content), content)));
    let (mut files, mut stamps) = (Files::new(), BTreeMap::new());
    for (file, read) in listed.into_iter().zip(read) {
        let (hash, content) = read?;
        stamps.insert(file.name.clone(), Stamp { len: file.len, modified: file.modified, hash });
        files.insert(file.name, content);
    }
    if !files.contains_key(INDEX) {
        // Missing or unreadable: say why.
        read_file(index)?;
    }
    let (prj, conv) = join(&files)?;
    Ok((prj, conv, Tracked { index: index.to_path_buf(), files: stamps, last: None, foreign: BTreeSet::new() }))
}

/// Writes the project into the folder of the index file. Returns the number of
/// files written or removed (0: the project on disk was the same).
pub fn save(index: &Path, prj: &Project) -> Result<usize, String> {
    write(index, &split(prj)?)
}

/// The files of the project of an index file.
pub fn read(index: &Path) -> Result<Files, String> {
    recover(index)?;
    let (listed, _) = list(index)?;
    let read = par_map(&listed, |file| read_file(&file.path));
    let mut files = Files::new();
    for (file, content) in listed.into_iter().zip(read) {
        files.insert(file.name, content?);
    }
    if !files.contains_key(INDEX) {
        read_file(index)?;
    }
    Ok(files)
}

/// The files of the project folder as they are now.
pub fn track(index: &Path) -> Result<Tracked, String> {
    recover(index)?;
    Ok(Tracked { index: index.to_path_buf(), files: on_disk(index, None)?, last: None, foreign: BTreeSet::new() })
}

/// Writes the changes of the project into the folder of the index file: the files
/// that differ from `tracked`. Files another program changed meanwhile stay as they
/// are ([`Saved::foreign`]); a file changed by both is not overwritten: nothing is
/// written and the files are named. Without `tracked` for this index (a new place)
/// the folder is made to hold the project, like [`save`].
pub fn save_tracked(index: &Path, prj: &Project, tracked: &mut Option<Tracked>) -> Result<Saved, String> {
    recover(index)?;
    let Some(base) = tracked.as_ref().filter(|t| t.index == index) else {
        let files = split(prj)?;
        let changed = write(index, &files)?;
        let (listed, _) = list(index)?;
        let stamps = listed.into_iter().filter_map(|file| Some((file.name.clone(), Stamp { len: file.len, modified: file.modified, hash: hash(&file.name, files.get(&file.name)?) }))).collect();
        *tracked = Some(Tracked { index: index.to_path_buf(), files: stamps, last: Some(prj.clone()), foreign: BTreeSet::new() });
        return Ok(Saved { changed, foreign: 0 });
    };
    let dir = folder(index);
    // Only what differs from the project saved before is serialized.
    let (new, kept) = split_since(prj, base.last.as_ref())?;
    let disk = on_disk(index, Some(base))?;
    let names: BTreeSet<&String> = base.files.keys().chain(disk.keys()).chain(new.keys()).collect();
    // What to write (content) or remove (none), files of others, files of both.
    let (mut ours, mut foreign, mut both) = (Vec::new(), BTreeSet::new(), Vec::new());
    let mut files = BTreeMap::new();
    for name in names {
        let was = base.files.get(name).map(|s| &s.hash);
        let is = disk.get(name).map(|s| &s.hash);
        // What was left out is as it was. An embedded file that is new is in the
        // split, although those of the pages left out are not.
        let wanted = match new.get(name) {
            Some(content) => Some(hash(name, content)),
            None if kept.covers(name) => was.cloned(),
            None => None,
        };
        match (wanted.as_ref() != was, is != was) {
            (true, false) => ours.push((name, new.get(name), wanted.clone())),
            (false, true) => {
                foreign.insert(name.clone());
            }
            // Both made the same change.
            (true, true) if wanted.as_ref() == is => {}
            (true, true) => both.push(&name[..]),
            (false, false) => {}
        }
        // Files of others stay unknown, so that the next save leaves them again.
        let stamp = if is != was && wanted.as_ref() != is { base.files.get(name) } else { disk.get(name) };
        if let Some(stamp) = stamp {
            files.insert(name.clone(), stamp.clone());
        }
    }
    if !both.is_empty() {
        return Err(changed_by_both(&both));
    }
    check_folder(dir, index)?;
    let (mut writes, mut removes) = (Vec::new(), Vec::new());
    for (name, content, hash) in ours {
        match content {
            Some(content) => writes.push((name.clone(), content.as_slice(), hash.unwrap_or_default())),
            // An embedded file may be used by a page another program added.
            None if !foreign.is_empty() && embedded(name) => {}
            None => removes.push(name.clone()),
        }
    }
    commit(dir, index, &writes.iter().map(|(name, content, _)| (name.as_str(), *content)).collect::<Vec<_>>(), &removes)?;
    for name in &removes {
        files.remove(name);
    }
    for (name, content, hash) in &writes {
        let path = file_path(dir, index, name);
        let modified = std::fs::metadata(&path).map_err(|e| cannot_read(&path, &e))?.modified().ok();
        files.insert(name.clone(), Stamp { len: content.len() as u64, modified, hash: hash.clone() });
    }
    if !removes.is_empty() {
        tidy(dir);
    }
    write_attributes(dir)?;
    let changed = writes.len() + removes.len();
    let saved = Saved { changed, foreign: foreign.len() };
    *tracked = Some(Tracked { index: index.to_path_buf(), files, last: Some(prj.clone()), foreign });
    Ok(saved)
}

/// Makes the folder of the index file hold exactly `files`. Returns the number of
/// files written or removed.
pub fn write(index: &Path, files: &Files) -> Result<usize, String> {
    let dir = folder(index);
    check_folder(dir, index)?;
    recover(index)?;
    let (listed, left) = list(index)?;
    // Without an index the folder holds no project: files in `pages`, `data` and
    // `files` are someone else's and must neither be replaced nor removed. (Unless
    // a first save of this project was stopped: its journal says so.)
    if !index.exists() && !listed.is_empty() && !first_save_stopped(dir, index) {
        let names: Vec<&str> = listed.iter().take(3).map(|file| file.name.as_str()).collect();
        return Err(tr_fmt!("The folder {} holds files that belong to no project ({}): a split project needs a folder of its own", dir.display(), names.join(", ")));
    }
    for path in left {
        let _ = std::fs::remove_file(path);
    }
    let on_disk: BTreeMap<&str, &Listed> = listed.iter().map(|file| (file.name.as_str(), file)).collect();
    let differs = |(name, content): &(&String, &Vec<u8>)| match on_disk.get(name.as_str()) {
        None => true,
        Some(file) if file.len != content.len() as u64 => true,
        // Embedded files are named by their content.
        Some(_) if embedded(name) => false,
        Some(file) => std::fs::read(&file.path).map_or(true, |old| old != **content),
    };
    let candidates: Vec<(&String, &Vec<u8>)> = files.iter().collect();
    let changed = par_map(&candidates, differs);
    let writes: Vec<(&str, &[u8])> = candidates.iter().zip(changed).filter(|(_, changed)| *changed).map(|((name, content), _)| (name.as_str(), content.as_slice())).collect();
    let removes: Vec<String> = listed.iter().filter(|file| !files.contains_key(&file.name)).map(|file| file.name.clone()).collect();
    commit(dir, index, &writes, &removes)?;
    if !removes.is_empty() {
        tidy(dir);
    }
    write_attributes(dir)?;
    Ok(writes.len() + removes.len())
}

fn folder(index: &Path) -> &Path {
    match index.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    }
}

/// Path of a file of the project (the index has its own name).
fn file_path(dir: &Path, index: &Path, name: &str) -> PathBuf {
    if name == INDEX {
        index.to_path_buf()
    } else {
        dir.join(name)
    }
}

fn tmp_path(path: &Path) -> PathBuf {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(TMP);
    tmp.into()
}

fn cannot_read(path: &Path, e: &std::io::Error) -> String {
    tr_fmt!("Cannot read {}: {}", path.display(), io_error(e))
}

fn cannot_write(path: &Path, e: &std::io::Error) -> String {
    tr_fmt!("Cannot write {}: {}", path.display(), io_error(e))
}

fn read_file(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| cannot_read(path, &e))
}

fn embedded(name: &str) -> bool {
    name.starts_with(EMBEDDED)
}

/// What tells the content of a file: its hash; for an embedded file its name does.
fn hash(name: &str, content: &[u8]) -> String {
    if embedded(name) {
        String::new()
    } else {
        sha256(content)
    }
}

/// A file the format writes (and may remove): JSON files of pages and data,
/// embedded files named by their hash.
fn owned(name: &str) -> bool {
    match name.strip_prefix(EMBEDDED) {
        Some(file) => file.split_once('.').is_some_and(|(hash, ext)| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) && !ext.is_empty() && ext.bytes().all(|b| b.is_ascii_alphanumeric())),
        None => name.ends_with(".json"),
    }
}

/// A file of the project as the folder lists it.
struct Listed {
    /// Name in [`Files`].
    name: String,
    path: PathBuf,
    len: u64,
    modified: Option<SystemTime>,
}

/// The files of the project: the index and the files of the format in its folders,
/// with the size and time of the folder listing (no access to the files), and the
/// temporary files a crash left.
fn list(index: &Path) -> Result<(Vec<Listed>, Vec<PathBuf>), String> {
    let dir = folder(index);
    let (mut files, mut left) = (Vec::new(), Vec::new());
    if let Ok(meta) = std::fs::metadata(index) {
        if meta.is_file() {
            files.push(Listed { name: INDEX.into(), path: index.to_path_buf(), len: meta.len(), modified: meta.modified().ok() });
        }
    }
    let mut dirs: Vec<(String, PathBuf)> = FOLDERS.iter().map(|f| (f.to_string(), dir.join(f))).filter(|(_, path)| path.is_dir()).collect();
    while let Some((folder, path)) = dirs.pop() {
        for entry in std::fs::read_dir(&path).map_err(|e| cannot_read(&path, &e))? {
            let entry = entry.map_err(|e| cannot_read(&path, &e))?;
            let Some(file) = entry.file_name().to_str().map(String::from) else { continue };
            let name = format!("{folder}/{file}");
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                dirs.push((name, entry.path()));
            } else if owned(&name) {
                let meta = entry.metadata().map_err(|e| cannot_read(&entry.path(), &e))?;
                files.push(Listed { name, path: entry.path(), len: meta.len(), modified: meta.modified().ok() });
            } else if name.strip_suffix(TMP).is_some_and(owned) {
                left.push(entry.path());
            }
        }
    }
    Ok((files, left))
}

/// The files of the folder as they are now; those that look as `known` has them
/// are not read.
fn on_disk(index: &Path, known: Option<&Tracked>) -> Result<BTreeMap<String, Stamp>, String> {
    let (listed, left) = list(index)?;
    for path in left {
        let _ = std::fs::remove_file(path);
    }
    let same = |file: &Listed| known.and_then(|t| t.files.get(&file.name)).filter(|s| s.len == file.len && s.modified == file.modified && s.modified.is_some()).cloned();
    let stamps = par_map(&listed, |file| match same(file) {
        Some(stamp) => Ok(stamp),
        None if embedded(&file.name) => Ok(Stamp { len: file.len, modified: file.modified, hash: String::new() }),
        None => Ok(Stamp { len: file.len, modified: file.modified, hash: sha256(&read_file(&file.path)?) }),
    });
    listed.into_iter().zip(stamps).map(|(file, stamp): (Listed, Result<Stamp, String>)| Ok((file.name, stamp?))).collect()
}

/// The files of a save that were written next to their places when it stopped.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Journal {
    /// File name of the index.
    index: String,
    /// The first save into a folder: files are written to their places, there is
    /// no project yet until the index is written.
    new: bool,
    write: Vec<String>,
    remove: Vec<String>,
}

/// Writes and removes files of the project as one step: all of it happens, also
/// after a crash, or nothing. The index takes its place last.
fn commit(dir: &Path, index: &Path, writes: &[(&str, &[u8])], removes: &[String]) -> Result<(), String> {
    if writes.is_empty() && removes.is_empty() {
        return Ok(());
    }
    let folders: BTreeSet<PathBuf> = writes.iter().filter_map(|(name, _)| file_path(dir, index, name).parent().map(Path::to_path_buf)).collect();
    for folder in &folders {
        std::fs::create_dir_all(folder).map_err(|e| cannot_write(folder, &e))?;
    }
    // A folder without an index holds no project yet: there is nothing to keep
    // whole, the files are written to their places and the index last.
    if !index.exists() && removes.is_empty() {
        let started = Journal { index: index.file_name().unwrap_or_default().to_string_lossy().into_owned(), new: true, ..Default::default() };
        let journal = dir.join(JOURNAL);
        std::fs::write(&journal, serde_json::to_vec(&started).unwrap_or_default()).map_err(|e| cannot_write(&journal, &e))?;
        let (last, first): (Vec<_>, Vec<_>) = writes.iter().partition(|(name, _)| *name == INDEX);
        let put = |(name, content): &&(&str, &[u8])| {
            let path = file_path(dir, index, name);
            std::fs::write(&path, content).map_err(|e| cannot_write(&path, &e))
        };
        par_map(&first, put).into_iter().collect::<Result<Vec<()>, String>>()?;
        last.iter().try_for_each(put)?;
        return std::fs::remove_file(&journal).map_err(|e| cannot_write(&journal, &e));
    }
    // Next to their places first: the project stays as it was until all are written.
    let staged = par_map(writes, |(name, content)| {
        let path = file_path(dir, index, name);
        std::fs::write(tmp_path(&path), content).map_err(|e| cannot_write(&path, &e))
    });
    if let Some(error) = staged.into_iter().find_map(Result::err) {
        for (name, _) in writes {
            let _ = std::fs::remove_file(tmp_path(&file_path(dir, index, name)));
        }
        return Err(error);
    }
    // One file needs no journal: it takes its place in one step.
    let journal = (writes.len() + removes.len() > 1).then(|| dir.join(JOURNAL));
    if let Some(path) = &journal {
        let entry = Journal { index: index.file_name().unwrap_or_default().to_string_lossy().into_owned(), new: false, write: writes.iter().map(|(name, _)| name.to_string()).collect(), remove: removes.to_vec() };
        let tmp = tmp_path(path);
        std::fs::write(&tmp, serde_json::to_vec(&entry).unwrap_or_default()).and_then(|()| std::fs::rename(&tmp, path)).map_err(|e| cannot_write(path, &e))?;
    }
    apply(dir, index, &writes.iter().map(|(name, _)| *name).collect::<Vec<_>>(), removes)?;
    if let Some(path) = &journal {
        std::fs::remove_file(path).map_err(|e| cannot_write(path, &e))?;
    }
    Ok(())
}

/// Moves the written files to their places and removes the others (the second part
/// of a save; it may be repeated).
fn apply(dir: &Path, index: &Path, writes: &[&str], removes: &[String]) -> Result<(), String> {
    let place = |name: &&str| {
        let path = file_path(dir, index, name);
        match std::fs::rename(tmp_path(&path), &path) {
            // Moved before the crash.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && path.exists() => Ok(()),
            result => result.map_err(|e| cannot_write(&path, &e)),
        }
    };
    let (last, first): (Vec<&str>, Vec<&str>) = writes.iter().partition(|name| **name == INDEX);
    par_map(&first, place).into_iter().collect::<Result<Vec<()>, String>>()?;
    for name in removes {
        let path = file_path(dir, index, name);
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(cannot_write(&path, &e)),
            _ => {}
        }
    }
    last.iter().try_for_each(place)
}

/// Finishes a save that a crash stopped after its files were written.
///
/// A journal is a file like any other: it can come with a repository. Only the
/// files of the format in this folder are touched, whatever it names; a journal
/// that names anything else is dropped.
fn recover(index: &Path) -> Result<(), String> {
    let dir = folder(index);
    let path = dir.join(JOURNAL);
    let Ok(bytes) = std::fs::read(&path) else { return Ok(()) };
    if let Ok(journal) = serde_json::from_slice::<Journal>(&bytes) {
        let named = dir.join(&journal.index);
        let index_name = Path::new(&journal.index).file_name().is_some_and(|name| name == journal.index.as_str()) && is_index(&named);
        if journal.new {
            // A first save that was stopped: the next save finishes it (`write`).
            if !index_name || !named.exists() {
                return Ok(());
            }
        } else if index_name && journal.write.iter().chain(&journal.remove).all(|name| confined(name)) {
            apply(dir, &named, &journal.write.iter().map(String::as_str).collect::<Vec<_>>(), &journal.remove)?;
        }
    }
    std::fs::remove_file(&path).map_err(|e| cannot_write(&path, &e))
}

/// The name is the index or a file of the format inside the project folder: a
/// relative path through `pages`, `data` or `files` without `..`.
fn confined(name: &str) -> bool {
    let inside = || {
        let mut parts = name.split('/');
        FOLDERS.contains(&parts.next().unwrap_or_default()) && parts.all(|part| !part.is_empty() && part != "." && part != ".." && !part.contains(['\\', ':']))
    };
    name == INDEX || (owned(name) && inside())
}

/// The journal of a first save of this project that did not reach its index.
fn first_save_stopped(dir: &Path, index: &Path) -> bool {
    let journal = std::fs::read(dir.join(JOURNAL)).ok().and_then(|bytes| serde_json::from_slice::<Journal>(&bytes).ok());
    journal.is_some_and(|journal| journal.new && index.file_name().is_some_and(|name| name == journal.index.as_str()))
}

/// Creates the folder; it must not hold another project.
fn check_folder(dir: &Path, index: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| cannot_write(dir, &e))?;
    for entry in std::fs::read_dir(dir).map_err(|e| cannot_read(dir, &e))?.flatten() {
        let other = entry.path();
        if is_index(&other) && other.file_name() != index.file_name() {
            return Err(tr_fmt!("The folder {} already holds the project {}: a split project needs a folder of its own", dir.display(), entry.file_name().to_string_lossy()));
        }
    }
    Ok(())
}

/// Removes folders without records left (not empty ones are kept by the file system).
fn tidy(dir: &Path) {
    let folders = |path: PathBuf| std::fs::read_dir(path).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path());
    for field in folders(dir.join("data")) {
        for part in folders(field.clone()) {
            let _ = std::fs::remove_dir(part);
        }
        let _ = std::fs::remove_dir(field);
    }
    for name in FOLDERS {
        let _ = std::fs::remove_dir(dir.join(name));
    }
}

fn write_attributes(dir: &Path) -> Result<(), String> {
    for (name, content) in [(ATTRIBUTES_FILE, ATTRIBUTES), (IGNORE_FILE, IGNORE)] {
        let path = dir.join(name);
        if !path.exists() {
            std::fs::write(&path, content).map_err(|e| cannot_write(&path, &e))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
