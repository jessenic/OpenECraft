use super::*;
use openecraft_core::sample::demo_project;

/// Empty directory for the files of one test.
fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("openecraft-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn split_projects_can_be_opened_like_project_files() {
    for purpose in [Purpose::Project, Purpose::ProjectTemplate, Purpose::Compare, Purpose::Subproject] {
        assert!(purpose.filter().1.contains(&INDEX_EXT), "{purpose:?}");
    }
    assert!(is_split("plant/plant.oecp") && is_split("PLANT.OECP"));
    assert!(!is_split("plant.oec") && !is_split("plant.oecz"));
}

#[test]
fn projects_are_read_and_written_by_the_kind_of_their_file() {
    let dir = temp_dir("io-projects");
    let io = FileIo::default();
    let prj = demo_project();

    let file = dir.join("demo.oec").display().to_string();
    assert_eq!(write_project(&io, &file, &prj, &mut None), Ok(0));
    let bytes = std::fs::read(&file).unwrap();
    let (back, _, archive) = read_project(&file, &bytes).unwrap();
    assert!(back == prj && !archive);

    // A split project is read from the folder of its index, whatever was loaded.
    let index = dir.join("split").join("demo.oecp").display().to_string();
    let mut tracked = None;
    assert_eq!(write_project(&io, &index, &prj, &mut tracked), Ok(0));
    assert!(dir.join("split").join("pages").is_dir() && tracked.is_some());
    // A file another program changed meanwhile is kept and counted.
    let page = dir.join("split").join("pages").join(format!("{}.json", prj.pages[0].id));
    let mut theirs = prj.clone();
    theirs.pages[0].description = "Theirs".into();
    std::fs::write(&page, &openecraft_core::storage::split(&theirs).unwrap()[&format!("pages/{}.json", prj.pages[0].id)]).unwrap();
    let mut ours = prj.clone();
    ours.info.name = "Ours".into();
    assert_eq!(write_project(&io, &index, &ours, &mut tracked), Ok(1));
    let merged = folder::open(Path::new(&index)).unwrap().0;
    assert_eq!((merged.info.name.as_str(), merged.pages[0].description.as_str()), ("Ours", "Theirs"));
    let prj = merged;
    let (back, conv, archive) = read_project(&index, &std::fs::read(&index).unwrap()).unwrap();
    assert!(back == prj && !archive && !conv.converted());
    assert!(read_project(&dir.join("none.oecp").display().to_string(), b"").is_err());

    let zip = openecraft_core::archive::archive(&prj, &Default::default());
    let (back, _, archive) = read_project("demo.oecz", &zip).unwrap();
    assert!(back == prj && archive);
}

#[test]
fn the_web_page_names_itself_to_search_engines_and_link_previews() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| std::fs::read_to_string(dir.join(path)).unwrap_or_else(|e| panic!("{path}: {e}")).replace("\r\n", "\n");
    let html = read("index.html");
    let content = |tag: &str| html.split(tag).nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_else(|| panic!("no {tag}")).to_string();
    // The editor is drawn on a canvas: the head is all a search engine reads of it.
    let title = html.split("<title>").nth(1).and_then(|rest| rest.split("</title>").next()).unwrap();
    assert!(title.starts_with("OpenECraft ") && title.len() > 30 && title.len() <= 70, "{title}");
    let description = content("<meta name=\"description\" content=\"");
    assert!(description.len() > 80 && description.len() < 180);
    assert_eq!(content("<meta property=\"og:title\" content=\""), title);
    assert_eq!(content("<meta property=\"og:description\" content=\""), description);
    // The tags with the public address are written by the image, between the markers.
    assert!(html.contains("    <!-- site address (installer/docker/website-site.sh) -->\n    <!-- /site address -->\n"));
    assert!(!html.contains("rel=\"canonical\"") && !html.contains("og:image\""));
    for file in ["robots.txt", "../website/social.jpg", "../website/favicon.ico"] {
        assert!(html.contains(&format!("rel=\"copy-file\" href=\"{file}\"")) && dir.join(file).exists(), "{file}");
    }
    assert_eq!(read("robots.txt"), "User-agent: *\nAllow: /\n");
    let dockerfile = read("../installer/docker/Dockerfile");
    let image = dockerfile.split("AS editor-web\n").nth(1).and_then(|rest| rest.split("\nFROM ").next()).unwrap();
    assert!(image.contains("ENV OPENECRAFT_SITE_URL= \\") && image.contains("installer/docker/website-site.sh /docker-entrypoint.d/"));
    let nginx = read("../installer/docker/editor-web.conf");
    assert!(nginx.contains("location = / {\n        rewrite ^ /index.html last;"));
    for file in ["index.html", "robots.txt", "sitemap.xml"] {
        assert!(nginx.contains(&format!("location = /{file} {{\n        alias /tmp/openecraft/{file};")), "editor-web.conf: {file}");
    }
    assert!(read("../installer/docker/check-editor-web.sh").contains("-e OPENECRAFT_SITE_URL="));
}

#[test]
fn the_worker_of_the_web_page_searches_with_the_module() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| std::fs::read_to_string(dir.join(path)).unwrap_or_else(|e| panic!("{path}: {e}")).replace("\r\n", "\n");
    // The page has the worker beside it, which starts the module of the page and has
    // it search the routing (`openecraft_ui::io::RoutingWorker` sends the jobs).
    assert!(read("index.html").contains("rel=\"copy-file\" href=\"worker.js\""));
    let worker = read("worker.js");
    assert!(worker.contains("api.default({ module_or_path: job.wasm })") && worker.contains("api.search_routing(job.project, job.lang, await built(job))"));
    let module = read("src/main.rs");
    assert!(module.contains("#[wasm_bindgen::prelude::wasm_bindgen]\npub fn search_routing(project: &str, lang: &str, prebuilt: &str)"));
    // In the worker the module only searches: without a window it starts no editor.
    assert!(module.contains("let Some(window) = web_sys::window() else { return };"));
    // The routings of the examples come with a release build of the page.
    assert!(read("Trunk.toml").contains("command_arguments = [\"run\", \"--release\", \"-p\", \"openecraft-core\", \"--example\", \"routings\"]"));
}

#[test]
fn a_folder_picked_in_the_browser_opens_its_split_project() {
    let prj = openecraft_core::sample::demo_project();
    let mut files: Vec<(String, Vec<u8>)> = openecraft_core::storage::split(&prj).unwrap().into_iter()
        .map(|(name, content)| (if name == openecraft_core::storage::INDEX { "plant/plant.oecp".into() } else { format!("plant/{name}") }, content))
        .collect();
    files.push(("plant/report.pdf".into(), b"%PDF".to_vec()));
    let paths: Vec<String> = files.iter().map(|(path, _)| path.clone()).collect();
    let wanted = folder_files("plant.oecp", &paths);
    assert!(!wanted.contains(&(paths.len() - 1)), "other files are not read");
    // Unread files come without content.
    let read: Vec<(String, Vec<u8>)> = files.into_iter().enumerate().map(|(at, (path, content))| (path, if wanted.contains(&at) { content } else { Vec::new() })).collect();
    assert_eq!(open_folder("plant.oecp", read).unwrap().0.pages.len(), prj.pages.len());
    // Without a project only the index files would be read, and opening says why.
    assert!(folder_files("plant.oecp", &["docs/a.txt".into()]).is_empty());
    assert!(open_folder("plant.oecp", vec![("docs/a.txt".into(), Vec::new())]).unwrap_err().contains(".oecp"));
}

#[test]
fn a_folder_opened_in_the_browser_is_saved_back_file_by_file() {
    let prj = openecraft_core::sample::demo_project();
    let files: Vec<(String, Vec<u8>)> = openecraft_core::storage::split(&prj).unwrap().into_iter()
        .map(|(name, content)| (if name == openecraft_core::storage::INDEX { "repo/plant/plant.oecp".into() } else { format!("repo/plant/{name}") }, content))
        .collect();
    let handle = openecraft_ui::io::Handle::default();
    let (opened, _, target) = open_folder_target("plant.oecp", files, handle).unwrap();
    assert!(matches!(&target, WebTarget::Folder { dir, index, .. } if dir == "plant/" && index == "plant.oecp"));
    // Unchanged: nothing to write.
    let (write, _) = target.write(&opened, Vec::new).unwrap();
    assert!(matches!(&write, Write::Folder { writes, removes, .. } if writes.is_empty() && removes.is_empty()));
    let mut edited = opened.clone();
    edited.info.description = "Saved back".into();
    edited.pages.pop();
    let (write, after) = target.write(&edited, Vec::new).unwrap();
    let Write::Folder { writes, removes, guards } = &write else { panic!("a folder is written file by file") };
    // The index under its own name, after the files it lists.
    assert_eq!(writes.last().map(|(path, _)| path.as_str()), Some("plant/plant.oecp"));
    assert!(writes.iter().all(|(path, _)| path.starts_with("plant/")) && !removes.is_empty() && removes.iter().all(|path| path.starts_with("plant/pages/")), "{removes:?}");
    assert_eq!(after.unwrap(), openecraft_core::storage::split(&edited).unwrap());
    // Every file written or removed is checked first, and the journal of a stopped save.
    assert_eq!(guards[0], openecraft_ui::io::Guard { path: "plant/.oecp-save".into(), was: None });
    assert!(writes.iter().map(|(path, _)| path).chain(removes).all(|path| guards.iter().any(|g| &g.path == path)));
    let WebTarget::Folder { files: known, .. } = &target else { unreachable!() };
    assert!(guards.iter().skip(1).all(|g| g.was.as_ref() == known.get(g.path.trim_start_matches("plant/").replace("plant.oecp", openecraft_core::storage::INDEX).as_str())));
    // Another program changed a page the project removes, or left a stopped save.
    let disk: Vec<(String, Option<Vec<u8>>)> = guards.iter().map(|g| (g.path.clone(), g.was.clone())).collect();
    assert!(openecraft_ui::io::changed_files(&write, &disk).is_empty());
    let mut pulled = disk.clone();
    let page = removes[0].clone();
    pulled.iter_mut().find(|(path, _)| *path == page).unwrap().1 = Some(b"{}".to_vec());
    let changed = openecraft_ui::io::changed_files(&write, &pulled);
    assert_eq!(changed, std::slice::from_ref(&page));
    assert!(folder_changed("plant/", &changed).contains(page.trim_start_matches("plant/")));
    assert!(!folder_changed("plant/", &changed).contains("plant/pages"), "names below the project folder");
    assert_eq!(folder_changed("plant/", &["plant/.oecp-save".into()]), openecraft_core::storage::folder::save_stopped());
    // A project file is written whole, an archive as an archive.
    let file = WebTarget::File { handle, archive: false };
    assert!(matches!(file.write(&edited, Vec::new).unwrap(), (Write::File(bytes), None) if bytes == edited.to_json().into_bytes()));
    let archive = WebTarget::File { handle, archive: true };
    assert!(matches!(archive.write(&edited, || b"PK".to_vec()).unwrap(), (Write::File(bytes), None) if bytes == b"PK"));
}

#[test]
fn embedded_files_stay_when_a_folder_is_saved_back_from_the_browser() {
    let old: Files = [("pages/a.json", b"a".to_vec()), ("files/x.pdf", b"x".to_vec())].into_iter().map(|(n, c)| (n.to_string(), c)).collect();
    let new: Files = [("pages/a.json".to_string(), b"b".to_vec())].into_iter().collect();
    let (write, after) = folder_write("", "p.oecp", &old, new);
    let Write::Folder { writes, removes, guards } = write else { unreachable!() };
    assert_eq!(writes, [("pages/a.json".to_string(), b"b".to_vec())]);
    // A page another program added may use it.
    assert!(removes.is_empty() && !guards.iter().any(|g| g.path.starts_with("files/")));
    assert!(after.contains_key("files/x.pdf"), "known as before, so that the next save leaves it too");
}
