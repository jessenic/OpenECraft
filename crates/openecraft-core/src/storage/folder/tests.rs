use super::*;
use crate::storage::INDEX;
use crate::document::Document;
use crate::model::{Page, PageKind};
use crate::sample::demo_project;

/// Empty directory for the files of one test.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openecraft-core-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn with_document() -> Project {
    let mut prj = demo_project();
    let id = prj.new_id();
    let mut doc = Page::new(id, "8", "Data sheet", PageKind::Document);
    doc.document = Some(Document::new("sheet.pdf", b"%PDF-1.4 test"));
    prj.pages.push(doc);
    prj
}

#[test]
fn index_files_are_known_by_their_extension() {
    assert!(is_index(Path::new("plant/plant.oecp")));
    assert!(is_index(Path::new("PLANT.OECP")));
    assert!(!is_index(Path::new("plant.oec")));
    assert!(!is_index(Path::new("plant.oecz")));
    assert!(!is_index(Path::new("oecp")));
}

#[test]
fn projects_round_trip_through_a_folder() {
    let dir = temp_dir("folder-round-trip");
    let index = dir.join("plant").join("Plant.oecp");
    let prj = with_document();
    let written = save(&index, &prj).unwrap();
    assert_eq!(written, split(&prj).unwrap().len());
    assert!(dir.join("plant/pages").join(format!("{}.json", prj.pages[0].id)).is_file());
    assert!(dir.join("plant/data/layout.json").is_file());
    assert_eq!(std::fs::read_dir(dir.join("plant/files")).unwrap().count(), 1);

    let (back, conv) = open(&index).unwrap();
    assert!(back == prj);
    assert!(!conv.converted());
    assert!(read(&index).unwrap() == split(&prj).unwrap());
    // Saving the same project changes no file.
    assert_eq!(save(&index, &back).unwrap(), 0);
    // Git is told to leave the files as they are; a file of the user stays.
    let attributes = dir.join("plant").join(".gitattributes");
    assert!(std::fs::read_to_string(&attributes).unwrap().contains("*.oecp -text merge=openecraft"));
    std::fs::write(&attributes, "# mine\n").unwrap();
    save(&index, &back).unwrap();
    assert_eq!(std::fs::read_to_string(&attributes).unwrap(), "# mine\n");
    assert!(list(&index).unwrap().1.is_empty() && !dir.join("plant").join(JOURNAL).exists());
}

#[test]
fn saving_writes_only_what_changed_and_removes_what_is_gone() {
    let dir = temp_dir("folder-changes");
    let index = dir.join("p.oecp");
    let mut prj = with_document();
    save(&index, &prj).unwrap();
    // Files of others in the folder stay.
    let own = [dir.join("README.md"), dir.join("pages/.gitattributes"), dir.join("files/notes.txt"), dir.join("data/devices/readme.txt")];
    for path in &own {
        std::fs::write(path, "mine").unwrap();
    }
    // Left behind by a crash.
    let tmp = dir.join("pages/1.json.tmp");
    std::fs::write(&tmp, "{").unwrap();

    // One page changed: its file and nothing else.
    prj.pages[0].description = "Changed".into();
    assert_eq!(save(&index, &prj).unwrap(), 1);
    assert!(!tmp.exists());

    // The document page removed: its file and the embedded file go, the index changes.
    let page = prj.pages.pop().unwrap();
    assert_eq!(save(&index, &prj).unwrap(), 3);
    assert!(!dir.join("pages").join(format!("{}.json", page.id)).exists());
    assert!(!dir.join("files").read_dir().unwrap().flatten().any(|e| e.file_name().to_string_lossy().ends_with(".pdf")));
    // No device left: the folder goes too, unless it holds files of others.
    prj.devices.clear();
    prj.strips.clear();
    save(&index, &prj).unwrap();
    assert!(dir.join("data/devices/readme.txt").is_file());
    assert_eq!(dir.join("data/devices").read_dir().unwrap().count(), 1);
    assert!(!dir.join("data/strips").exists());
    for path in &own {
        assert_eq!(std::fs::read_to_string(path).unwrap(), "mine");
    }
    assert!(open(&index).unwrap().0 == prj);
}

#[test]
fn copies_of_a_project_give_new_objects_different_ids() {
    let dir = temp_dir("folder-ids");
    let index = dir.join("p.oecp");
    let prj = demo_project();
    save(&index, &prj).unwrap();
    // Reading does not change how ids are given: the comparison, a template or the
    // project database read projects too.
    let (mut read, _) = open(&index).unwrap();
    assert_eq!(read.new_id(), prj.next_id);
    assert_eq!(crate::project_templates::from_template(&open(&index).unwrap().0, "New", "").id_floor.0, 0);
    // Two people open the same state of the project to edit it and each add objects.
    let (mut a, _) = open(&index).unwrap();
    let (mut b, _) = open(&index).unwrap();
    a.scatter_ids();
    b.scatter_ids();
    assert!(a == prj && a.next_id == prj.next_id, "nothing changes before the first new object");
    // A project made from one that is edited counts on.
    assert_eq!(crate::project_templates::from_template(&a, "New", "").id_floor.0, 0);
    let ids = |p: &mut Project| -> Vec<u64> { (0..100).map(|_| p.new_id()).collect() };
    let (ids_a, ids_b) = (ids(&mut a), ids(&mut b));
    assert!(ids_a[0] >= prj.next_id + crate::model::ID_SLOT && ids_a.windows(2).all(|w| w[1] == w[0] + 1));
    assert!(ids_a.iter().all(|id| !ids_b.contains(id)), "{} / {}", ids_a[0], ids_b[0]);
    // The start stays through undo (a clone taken before) and is not stored.
    let mut undone = open(&index).unwrap().0;
    undone.scatter_ids();
    let before = undone.clone();
    let first = undone.new_id();
    undone = before;
    assert_eq!(undone.new_id(), first);
    assert!(!a.to_json().contains("id_floor"));
    // A project file counts on, and so does a subproject: its ids are reserved.
    let mut file = Project::from_json(&prj.to_json()).unwrap();
    assert_eq!(file.new_id(), prj.next_id);
    let mut sub = prj.clone();
    sub.subprojects.parent = Some(Default::default());
    sub.scatter_ids();
    assert_eq!(sub.new_id(), prj.next_id);
}

/// Changes a file as another program would (also its time, whatever the clock does).
fn change(path: &Path, content: &[u8]) {
    std::fs::write(path, content).unwrap();
    let later = SystemTime::now() + std::time::Duration::from_secs(5);
    std::fs::File::options().write(true).open(path).unwrap().set_modified(later).unwrap();
}

#[test]
fn a_save_keeps_what_another_program_changed() {
    let dir = temp_dir("folder-tracked");
    let index = dir.join("p.oecp");
    let base = with_document();
    let mut tracked = None;
    assert_eq!(save_tracked(&index, &base, &mut tracked).unwrap(), Saved { changed: split(&base).unwrap().len(), foreign: 0 });
    // Nothing changed: nothing is written, and nothing is read but the folder.
    assert_eq!(save_tracked(&index, &base, &mut tracked).unwrap(), Saved::default());

    // A colleague's changes arrive (git pull) while the project is open: a page
    // changed, a page added with its place in the index, a device removed.
    let mut theirs = base.clone();
    theirs.pages[2].description = "Theirs".into();
    let id = theirs.next_id + 5000;
    theirs.pages.push(Page::new(id, "90", "Theirs", PageKind::Schematic));
    theirs.next_id = id + 1;
    let gone = theirs.devices.keys().next().unwrap().clone();
    theirs.devices.remove(&gone);
    let files = split(&theirs).unwrap();
    let page = |p: &Project, i: usize| format!("pages/{}.json", p.pages[i].id);
    for name in [page(&theirs, 2), format!("pages/{id}.json"), "data/next_id.json".to_string()] {
        change(&dir.join(&name), &files[&name]);
    }
    change(&index, &files[INDEX]);
    let device = list(&index).unwrap().0.into_iter().find(|file| file.name.starts_with("data/devices/") && !files.contains_key(&file.name)).unwrap();
    std::fs::remove_file(&device.path).unwrap();

    // We changed another page and removed the document page with its file.
    let mut ours = base.clone();
    ours.pages[1].description = "Ours".into();
    let removed = ours.pages.pop().unwrap();
    let saved = save_tracked(&index, &ours, &mut tracked);
    // The index was changed by both (their page, our removed page): nothing is written.
    let err = saved.unwrap_err();
    assert!(err.contains("p.oecp") || err.contains(INDEX), "{err}");
    assert!(dir.join(format!("pages/{}.json", removed.id)).exists());
    assert!(!String::from_utf8(std::fs::read(dir.join(page(&ours, 1))).unwrap()).unwrap().contains("Ours"));

    // Without the change both made to the index, our changes are written next to theirs.
    let mut ours = base.clone();
    ours.pages[1].description = "Ours".into();
    let saved = save_tracked(&index, &ours, &mut tracked).unwrap();
    assert_eq!(saved, Saved { changed: 1, foreign: 5 });
    let (merged, _) = open(&index).unwrap();
    assert_eq!((merged.pages[1].description.as_str(), merged.pages[2].description.as_str()), ("Ours", "Theirs"));
    assert_eq!(merged.pages.len(), base.pages.len() + 1);
    assert!(!merged.devices.contains_key(&gone));
    // Saving again still leaves their files alone, until the project is read again.
    ours.pages[0].description = "More".into();
    assert_eq!(save_tracked(&index, &ours, &mut tracked).unwrap(), Saved { changed: 1, foreign: 5 });
    assert_eq!(open(&index).unwrap().0.pages.len(), base.pages.len() + 1);
    let mut tracked = Some(track(&index).unwrap());
    let (merged, _) = open(&index).unwrap();
    assert_eq!(save_tracked(&index, &merged, &mut tracked).unwrap(), Saved::default());

    // An embedded file we no longer use stays while files of others are unknown: a
    // page of theirs may use it. Alone we remove it.
    let mut tracked = Some(track(&index).unwrap());
    let mut alone = merged.clone();
    let doc = alone.pages.iter().position(|p| p.document.is_some()).unwrap();
    alone.pages.remove(doc);
    change(&dir.join(page(&merged, 3)), &{
        let mut p = merged.clone();
        p.pages[3].description = "Again".into();
        split(&p).unwrap()[&page(&merged, 3)].clone()
    });
    assert_eq!(save_tracked(&index, &alone, &mut tracked).unwrap().foreign, 1);
    assert_eq!(dir.join("files").read_dir().unwrap().count(), 1);
    let mut tracked = Some(track(&index).unwrap());
    let (now, _) = open(&index).unwrap();
    let mut alone = now.clone();
    alone.info.name = "Alone".into();
    assert_eq!(save_tracked(&index, &alone, &mut tracked).unwrap(), Saved { changed: 2, foreign: 0 });
    assert!(!dir.join("files").exists());

    // Another place is written as a whole.
    let other = dir.join("copy").join("p.oecp");
    assert_eq!(save_tracked(&other, &alone, &mut tracked).unwrap().changed, split(&alone).unwrap().len());
    assert!(open(&other).unwrap().0 == alone);
}

#[test]
fn a_save_stopped_by_a_crash_is_finished_or_never_happened() {
    let dir = temp_dir("folder-journal");
    let index = dir.join("p.oecp");
    let old = with_document();
    save(&index, &old).unwrap();
    let mut new = old.clone();
    new.pages[0].description = "New".into();
    new.info.name = "New".into();
    let removed = new.pages.pop().unwrap();
    let (was, wanted) = (split(&old).unwrap(), split(&new).unwrap());
    let changed: Vec<&String> = wanted.iter().filter(|(name, content)| was.get(*name) != Some(*content)).map(|(name, _)| name).collect();
    let gone: Vec<String> = was.keys().filter(|name| !wanted.contains_key(*name)).cloned().collect();
    assert!(changed.len() >= 2 && gone.len() == 2, "{changed:?} {gone:?}");
    let stage = || {
        for name in &changed {
            std::fs::write(tmp_path(&file_path(&dir, &index, name)), &wanted[*name]).unwrap();
        }
    };

    // Stopped while the files were written: the project is as it was.
    stage();
    assert!(open(&index).unwrap().0 == old);
    // The next save clears what was left.
    assert_eq!(save(&index, &old).unwrap(), 0);
    assert!(list(&index).unwrap().1.is_empty());

    // Stopped after the journal: the save is finished by the next access, also
    // when some files had taken their places already.
    stage();
    let journal = Journal { index: "p.oecp".into(), new: false, write: changed.iter().map(|name| name.to_string()).collect(), remove: gone.clone() };
    std::fs::write(dir.join(JOURNAL), serde_json::to_vec(&journal).unwrap()).unwrap();
    let first = file_path(&dir, &index, changed[0]);
    std::fs::rename(tmp_path(&first), &first).unwrap();
    assert!(open(&index).unwrap().0 == new);
    assert!(!dir.join(JOURNAL).exists() && list(&index).unwrap().1.is_empty());
    assert!(!dir.join(format!("pages/{}.json", removed.id)).exists());
    assert!(read(&index).unwrap() == wanted);
    // A journal that cannot be read is dropped.
    std::fs::write(dir.join(JOURNAL), "{").unwrap();
    assert!(open(&index).unwrap().0 == new);
    assert!(!dir.join(JOURNAL).exists());
}

#[test]
fn a_tracked_save_serializes_only_what_changed() {
    let dir = temp_dir("folder-incremental");
    let index = dir.join("p.oecp");
    let mut prj = with_document();
    let mut tracked = None;
    save_tracked(&index, &prj, &mut tracked).unwrap();
    assert!(tracked.as_ref().unwrap().last.as_ref() == Some(&prj));
    // A project that was read may differ from its files: its first save compares all.
    let (opened, _, read) = open_tracked(&index).unwrap();
    assert!(read.last.is_none() && read.files == tracked.as_ref().unwrap().files);
    let mut tracked = Some(read);
    assert_eq!(save_tracked(&index, &opened, &mut tracked).unwrap(), Saved::default());
    assert!(tracked.as_ref().unwrap().last.is_some());

    // Later saves look at what differs from the project saved before.
    prj.pages[1].description = "Changed".into();
    let tag = prj.devices.keys().next().unwrap().clone();
    prj.devices.get_mut(&tag).unwrap().description = "Changed".into();
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 2);
    let id = prj.new_id();
    prj.pages.push(Page::new(id, "9", "New", PageKind::Schematic));
    // The page, the order of the pages in the index and the id counter.
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 3);
    // A removed page goes; its embedded file stays until the project is saved as a
    // whole (other pages that were not looked at may use it).
    let doc = prj.pages.iter().position(|p| p.document.is_some()).unwrap();
    prj.pages.remove(doc);
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 2);
    assert_eq!(dir.join("files").read_dir().unwrap().count(), 1);
    assert!(open(&index).unwrap().0 == prj);
    let (opened, _, read) = open_tracked(&index).unwrap();
    assert_eq!(save_tracked(&index, &opened, &mut Some(read)).unwrap().changed, 1);
    assert!(!dir.join("files").exists());
    assert!(open(&index).unwrap().0 == prj);
}

#[test]
fn an_embedded_file_added_after_a_tracked_save_is_written() {
    // Regression: with a project saved before, every embedded file counted as left
    // out, so a new one was never written and the project could not be opened.
    let dir = temp_dir("folder-new-embedded");
    let index = dir.join("p.oecp");
    let mut prj = demo_project();
    let mut tracked = None;
    save_tracked(&index, &prj, &mut tracked).unwrap();
    let id = prj.new_id();
    let mut doc = Page::new(id, "8", "Data sheet", PageKind::Document);
    doc.document = Some(Document::new("sheet.pdf", b"%PDF-1.4 added later"));
    prj.pages.push(doc);
    // The page, the embedded file, the index and the id counter.
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 4);
    assert_eq!(dir.join("files").read_dir().unwrap().count(), 1);
    let (back, _) = open(&index).unwrap();
    assert!(back == prj);
    assert_eq!(back.pages.last().unwrap().document.as_ref().unwrap().bytes().unwrap(), b"%PDF-1.4 added later");
    // An image on a page that was already saved, and a second use of the same file.
    let (first, second) = (prj.new_id(), prj.new_id());
    prj.pages[0].images.push(crate::model::ImageItem { id: first, file: Document::new("photo.png", b"png bytes"), ..Default::default() });
    prj.pages[1].images.push(crate::model::ImageItem { id: second, file: Document::new("copy.pdf", b"%PDF-1.4 added later"), ..Default::default() });
    save_tracked(&index, &prj, &mut tracked).unwrap();
    assert_eq!(dir.join("files").read_dir().unwrap().count(), 2);
    assert!(open(&index).unwrap().0 == prj);
}

#[test]
fn files_of_no_project_are_neither_replaced_nor_removed() {
    let dir = temp_dir("folder-not-free");
    // A folder someone keeps other JSON files in.
    for name in ["data/measurements/a.json", "data/config.json", "pages/notes.json"] {
        std::fs::create_dir_all(dir.join(name).parent().unwrap()).unwrap();
        std::fs::write(dir.join(name), "mine").unwrap();
    }
    let index = dir.join("plant.oecp");
    for result in [save(&index, &demo_project()).map(|_| ()), save_tracked(&index, &demo_project(), &mut None).map(|_| ())] {
        let err = result.unwrap_err();
        assert!(err.contains("belong to no project"), "{err}");
    }
    assert!(!index.exists());
    for name in ["data/measurements/a.json", "data/config.json", "pages/notes.json"] {
        assert_eq!(std::fs::read_to_string(dir.join(name)).unwrap(), "mine");
    }
    // Files of other kinds do not make a folder someone else's.
    let dir = temp_dir("folder-free");
    std::fs::create_dir_all(dir.join("data")).unwrap();
    std::fs::write(dir.join("data/readme.txt"), "mine").unwrap();
    std::fs::write(dir.join("notes.json"), "mine").unwrap();
    save(&dir.join("plant.oecp"), &demo_project()).unwrap();
    assert_eq!(std::fs::read_to_string(dir.join("notes.json")).unwrap(), "mine");

    // A first save that was stopped before its index is finished by the next one.
    let dir = temp_dir("folder-first-save");
    let index = dir.join("plant.oecp");
    let prj = demo_project();
    let files = split(&prj).unwrap();
    let page = files.keys().find(|name| name.starts_with("pages/")).unwrap();
    std::fs::create_dir_all(dir.join("pages")).unwrap();
    std::fs::write(dir.join(page), &files[page]).unwrap();
    std::fs::write(dir.join("pages/999999.json"), "{}").unwrap();
    std::fs::write(dir.join(JOURNAL), serde_json::to_vec(&Journal { index: "plant.oecp".into(), new: true, ..Default::default() }).unwrap()).unwrap();
    assert!(open(&index).is_err(), "no project yet");
    assert!(dir.join(JOURNAL).exists());
    save(&index, &prj).unwrap();
    assert!(open(&index).unwrap().0 == prj);
    assert!(!dir.join(JOURNAL).exists() && !dir.join("pages/999999.json").exists());
}

#[test]
fn a_journal_touches_only_the_files_of_the_project() {
    let dir = temp_dir("folder-journal-paths");
    let project = dir.join("repo").join("plant");
    let index = project.join("p.oecp");
    let prj = demo_project();
    save(&index, &prj).unwrap();
    // Files outside the project, and one inside that is not a file of the format.
    let outside = dir.join("secret.json");
    let sibling = dir.join("repo").join("other.json");
    let inside = project.join("README.md");
    for path in [&outside, &sibling, &inside] {
        std::fs::write(path, "keep").unwrap();
    }
    let page = format!("pages/{}.json", prj.pages[0].id);
    let absolute = outside.display().to_string();
    let bad: Vec<Journal> = vec![
        Journal { index: "p.oecp".into(), remove: vec!["../../secret.json".into()], ..Default::default() },
        Journal { index: "p.oecp".into(), remove: vec!["pages/../../other.json".into()], ..Default::default() },
        Journal { index: "p.oecp".into(), remove: vec![absolute.clone()], ..Default::default() },
        Journal { index: "p.oecp".into(), remove: vec!["README.md".into()], ..Default::default() },
        Journal { index: "p.oecp".into(), write: vec!["data/../../other.json".into()], ..Default::default() },
        // A good name does not carry a bad one, and the index is a file of this folder.
        Journal { index: "p.oecp".into(), remove: vec![page.clone(), "../other.json".into()], ..Default::default() },
        Journal { index: "../other.oecp".into(), remove: vec![page.clone()], ..Default::default() },
        Journal { index: "README.md".into(), remove: vec![page.clone()], ..Default::default() },
    ];
    for journal in bad {
        std::fs::write(project.join(JOURNAL), serde_json::to_vec(&journal).unwrap()).unwrap();
        std::fs::write(tmp_path(&sibling), "replaced").unwrap();
        assert!(open(&index).unwrap().0 == prj, "{:?} {:?}", journal.write, journal.remove);
        assert!(!project.join(JOURNAL).exists(), "the journal is dropped");
        for path in [&outside, &sibling, &inside] {
            assert_eq!(std::fs::read_to_string(path).unwrap(), "keep");
        }
    }
    for (name, good) in [("p.oecp", false), (INDEX, true), (page.as_str(), true), ("data/devices/a/x.json", true), ("files/x.pdf", false), ("pages/a\\b.json", false), ("C:/x/pages/1.json", false), ("/pages/1.json", false), ("pages//1.json", false)] {
        assert_eq!(confined(name), good, "{name}");
    }
    // Git is told to leave the journal and the temporary files out.
    let ignore = std::fs::read_to_string(project.join(".gitignore")).unwrap();
    assert!(ignore.contains(".oecp-save") && ignore.contains("*.tmp"));
}

#[test]
fn the_files_as_they_were_read_can_be_stored_with_a_session() {
    let dir = temp_dir("folder-stored");
    let index = dir.join("p.oecp");
    let base = demo_project();
    save(&index, &base).unwrap();
    // The editor is closed with the project open ...
    let (mut restored, _, read) = open_tracked(&index).unwrap();
    let stored = serde_json::to_string(&read).unwrap();
    assert!(!stored.contains("\"last\"") && !stored.contains("\"foreign\""));
    restored.pages[0].description = "Unsaved".into();
    // ... a pull changes the folder meanwhile ...
    let mut theirs = base.clone();
    theirs.pages[1].description = "Pulled".into();
    let name = format!("pages/{}.json", theirs.pages[1].id);
    change(&dir.join(&name), &split(&theirs).unwrap()[&name]);
    // ... and the next run saves the restored project: the pulled page stays.
    let mut tracked: Option<Tracked> = Some(serde_json::from_str(&stored).unwrap());
    assert!(tracked.as_ref().unwrap().is_for(&index) && tracked.as_ref().unwrap().files == read.files);
    let saved = save_tracked(&index, &restored, &mut tracked).unwrap();
    assert_eq!(saved, Saved { changed: 1, foreign: 1 });
    assert_eq!(tracked.as_ref().unwrap().foreign().iter().collect::<Vec<_>>(), [&name]);
    let (merged, _) = open(&index).unwrap();
    assert_eq!((merged.pages[0].description.as_str(), merged.pages[1].description.as_str()), ("Unsaved", "Pulled"));
    assert!(crate::storage::take_over(&restored, &merged, tracked.as_ref().unwrap().foreign()) == merged);

    // Without the stamps nothing is known: a file that differs is not overwritten.
    let mut stale = base.clone();
    stale.pages[2].description = "Stale".into();
    let mut unknown = Some(Tracked::unknown(&index));
    let err = save_tracked(&index, &stale, &mut unknown).unwrap_err();
    assert!(err.contains("pages/"), "{err}");
    assert!(open(&index).unwrap().0 == merged);
    // A project that is the same as its files saves, and is known from then on.
    let mut unknown = Some(Tracked::unknown(&index));
    assert_eq!(save_tracked(&index, &merged, &mut unknown).unwrap(), Saved::default());
    let mut next = merged.clone();
    next.pages[2].description = "Next".into();
    assert_eq!(save_tracked(&index, &next, &mut unknown).unwrap(), Saved { changed: 1, foreign: 0 });
}

#[test]
fn a_folder_holds_one_project() {
    let dir = temp_dir("folder-one");
    save(&dir.join("a.oecp"), &demo_project()).unwrap();
    let err = save(&dir.join("b.oecp"), &demo_project()).unwrap_err();
    assert!(err.contains("a.oecp"), "{err}");
    assert!(!dir.join("b.oecp").exists());
    save(&dir.join("a.oecp"), &Project::default()).unwrap();
}

#[test]
fn a_project_saved_among_other_files_gets_a_folder_of_its_own() {
    let dir = temp_dir("folder-place");
    // An empty or new folder is taken as it is.
    assert_eq!(place(&dir.join("plant.oecp")), dir.join("plant.oecp"));
    assert_eq!(place(&dir.join("new").join("plant.oecp")), dir.join("new").join("plant.oecp"));
    assert_eq!(place(&dir.join("plant.v2")), dir.join("plant.v2.oecp"));
    // So is the folder of the project itself.
    save(&dir.join("plant.oecp"), &demo_project()).unwrap();
    assert_eq!(place(&dir.join("plant.oecp")), dir.join("plant.oecp"));
    // Next to other files the project goes into a folder named like it.
    assert_eq!(place(&dir.join("other.oecp")), dir.join("other").join("other.oecp"));
    assert_eq!(place(&dir.join("other")), dir.join("other").join("other.oecp"));
}

#[test]
fn missing_and_broken_folders_are_reported() {
    let dir = temp_dir("folder-broken");
    assert!(open(&dir.join("none.oecp")).unwrap_err().contains("none.oecp"));
    let index = dir.join("p.oecp");
    let prj = demo_project();
    save(&index, &prj).unwrap();
    let page = dir.join("pages").join(format!("{}.json", prj.pages[0].id));
    std::fs::remove_file(&page).unwrap();
    assert!(open(&index).unwrap_err().contains(&format!("pages/{}.json", prj.pages[0].id)));
}

/// A project of 500 pages, 20 000 devices and 2 000 parts made from the demo.
fn large_project() -> Project {
    let demo = demo_project();
    let mut prj = demo.clone();
    for k in 1..(500 / demo.pages.len() + 1) {
        for pg in &demo.pages {
            let mut pg = pg.clone();
            pg.name = format!("{k}.{}", pg.name);
            prj.pages.push(pg);
        }
    }
    let _ = crate::verify::repair(&mut prj);
    let device = demo.devices.values().next().unwrap().clone();
    for i in 0..20_000 {
        prj.devices.insert(format!("=A{}+S{}-K{i}", i % 40, i % 7), device.clone());
    }
    let part = demo.parts[0].clone();
    for i in 0..2_000 {
        prj.parts.push(crate::model::Part { number: format!("GEN.SYNTH-{i}"), ..part.clone() });
    }
    prj
}

/// Timings of a large project: `cargo test -p openecraft-core --release large_project -- --ignored --nocapture`.
#[test]
#[ignore]
fn large_project_timings() {
    let dir = temp_dir("folder-large");
    let index = dir.join("large.oecp");
    let mut prj = large_project();
    let time = |what: &str, start: std::time::Instant| println!("{what:<44}{:>8.0} ms", start.elapsed().as_secs_f64() * 1000.0);
    let t = std::time::Instant::now();
    let files = split(&prj).unwrap();
    time("split", t);
    println!("{} files, {} MB of JSON, project file {} MB", files.len(), files.values().map(Vec::len).sum::<usize>() >> 20, prj.to_json().len() >> 20);
    let mut tracked = None;
    let t = std::time::Instant::now();
    save_tracked(&index, &prj, &mut tracked).unwrap();
    time("first save (all files written)", t);
    let t = std::time::Instant::now();
    let (opened, _, read) = open_tracked(&index).unwrap();
    time("open", t);
    assert!(opened == prj);
    let mut tracked = Some(read);
    let t = std::time::Instant::now();
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 0);
    time("save, nothing changed (first after open)", t);
    let t = std::time::Instant::now();
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 0);
    time("save, nothing changed", t);
    prj.pages[3].description = "Changed".into();
    let t = std::time::Instant::now();
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 1);
    time("save, one page changed", t);
    let tag = prj.devices.keys().nth(100).unwrap().clone();
    prj.devices.get_mut(&tag).unwrap().description = "Changed".into();
    let t = std::time::Instant::now();
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 1);
    time("save, one device changed", t);
    let t = std::time::Instant::now();
    save(&index, &prj).unwrap();
    time("save without tracking (reads every file)", t);
    let id = prj.new_id();
    prj.pages.push(Page::new(id, "new", "New", PageKind::Schematic));
    let t = std::time::Instant::now();
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 3);
    time("save, a page added (3 files, journal)", t);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The files of a split project as a browser lists a picked folder.
fn picked_folder(prefix: &str, prj: &Project) -> Vec<(String, Vec<u8>)> {
    split(prj).unwrap().into_iter().map(|(name, content)| (if name == INDEX { format!("{prefix}plant.oecp") } else { format!("{prefix}{name}") }, content)).collect()
}

#[test]
fn a_picked_folder_opens_its_split_project() {
    let prj = with_document();
    let mut files = picked_folder("plant/", &prj);
    files.push(("plant/readme.md".into(), b"notes".to_vec()));
    files.push(("plant/.git/x/y.oecp".into(), b"{}".to_vec()));
    files.push(("plant/backup/plant.oecp".into(), b"{}".to_vec()));
    let (opened, _) = open_picked("plant.oecp", files.clone()).unwrap();
    assert_eq!(opened.pages.len(), prj.pages.len());
    assert_eq!(opened.to_json(), prj.to_json());

    // Only the files of the project are read.
    let paths: Vec<String> = files.iter().map(|(path, _)| path.clone()).collect();
    let picked = pick("plant.oecp", &paths).unwrap();
    assert_eq!(picked.len(), split(&prj).unwrap().len());
    assert!(picked.iter().all(|(at, _)| !paths[*at].contains("readme") && !paths[*at].contains(".git") && !paths[*at].contains("backup")));

    // The project picked as a file is the one opened, else any at the top.
    let mut two = picked_folder("all/a/", &prj);
    two.extend(picked_folder("all/b/", &demo_project()).into_iter().map(|(path, content)| (path.replace("plant.oecp", "other.oecp"), content)));
    assert_eq!(open_picked("other.oecp", two.clone()).unwrap().0.pages.len(), demo_project().pages.len());
    let err = open_picked("third.oecp", two).unwrap_err();
    assert!(err.contains("several"), "{err}");
    let err = open_picked("plant.oecp", vec![("docs/readme.md".into(), Vec::new())]).unwrap_err();
    assert!(err.contains(".oecp"), "{err}");
}

#[test]
fn a_picked_folder_with_a_stopped_save_is_refused() {
    let mut files = picked_folder("plant/", &with_document());
    files.push((format!("plant/sub/{JOURNAL}"), b"{}".to_vec()));
    assert!(open_picked("plant.oecp", files.clone()).is_ok(), "a journal of another folder");
    files.push((format!("plant/{JOURNAL}"), b"{}".to_vec()));
    assert_eq!(open_picked("plant.oecp", files).unwrap_err(), save_stopped());
}

#[test]
fn a_save_writes_the_changed_files_and_removes_the_gone_ones() {
    let prj = with_document();
    let (index, files) = read_picked("plant.oecp", picked_folder("plant/", &prj)).unwrap();
    assert_eq!(index, "plant/plant.oecp");
    assert_eq!(files, split(&prj).unwrap());
    assert_eq!(changes(&files, &files), (Vec::new(), Vec::new()));
    let mut edited = prj.clone();
    edited.info.description = "Changed".into();
    edited.pages.pop();
    let (writes, removes) = changes(&files, &split(&edited).unwrap());
    assert!(writes.contains(&INDEX.to_string()), "{writes:?}");
    assert!(!writes.iter().any(|name| name.starts_with("pages/")), "unchanged pages are not written: {writes:?}");
    assert!(!removes.is_empty() && removes.iter().all(|name| !split(&edited).unwrap().contains_key(name)), "{removes:?}");
}
