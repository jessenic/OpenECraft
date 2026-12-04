use super::*;
use crate::storage::tests::temp_file;
use crate::storage::Store;
use openecraft_parts::api::HistoryRetention;
use openecraft_parts::default_catalog;
use openecraft_parts::portal::Attachment;

#[test]
fn database_file_persists() {
    let path = temp_file("parts.sqlite");
    let mut store = Store::with_backend(Box::new(SqliteBackend::open(&path).unwrap()), default_catalog()).unwrap();
    store.put_parts("u", vec![Part { number: "TEST.1".into(), catalog: "c".into(), ..Default::default() }]).unwrap();
    store.attach("u", "TEST.1", "a.pdf", None, b"data".to_vec()).unwrap();
    let rev = store.revision;
    drop(store);

    let again = Store::with_backend(Box::new(SqliteBackend::open(&path).unwrap()), default_catalog()).unwrap();
    assert_eq!(again.revision, rev);
    assert_eq!(again.count().unwrap(), default_catalog().len() + 1);
    let p = again.get("TEST.1").unwrap().unwrap();
    assert_eq!(again.file(&p.attachments[0].id).unwrap().unwrap().name, "a.pdf");
    drop(again);
    std::fs::remove_dir_all(path.parent().unwrap()).ok();
}

#[test]
fn failed_commits_change_nothing() {
    let mut db = SqliteBackend::in_memory().unwrap();
    db.commit(Change { revision: 1, parts: vec![Part { number: "A".into(), ..Default::default() }], ..Default::default() }).unwrap();
    db.conn.execute_batch("CREATE TRIGGER fail BEFORE INSERT ON catalogs BEGIN SELECT RAISE(ABORT, 'no'); END;").unwrap();
    let change = Change {
        revision: 2,
        parts: vec![Part { number: "B".into(), ..Default::default() }],
        catalogs: vec![Catalog { id: "x".into(), ..Default::default() }],
        ..Default::default()
    };
    assert!(db.commit(change).is_err());
    assert_eq!(db.revision(), 1);
    assert_eq!(db.count().unwrap(), 1);
}

#[test]
fn like_patterns_are_literal() {
    assert_eq!(like("a%b_c\\"), "%a\\%b\\_c\\\\%");
}

#[test]
fn file_refs_read_only_the_files_of_the_part_and_its_history() {
    let mut store = Store::with_backend(Box::new(SqliteBackend::in_memory().unwrap()), Vec::new()).unwrap();
    let variants = vec![serde_json::json!({ "symbol": "a large macro" }).into()];
    store.put_parts("u", vec![Part { number: "A".into(), eplan_variants: variants, ..Default::default() }]).unwrap();
    let old = store.attach("u", "A", "a.pdf", None, b"old".to_vec()).unwrap().unwrap().attachments[0].id.clone();
    store.attach("u", "A", "a.pdf", None, b"new".to_vec()).unwrap();
    store.attach("u", "A", "b.ema", None, b"macro".to_vec()).unwrap();
    store.put_parts("u", vec![Part { number: "B".into(), ..Default::default() }]).unwrap();
    let db = store.into_backend();
    let mut fast = db.file_refs("A").unwrap();
    let current = db.part("A").unwrap().unwrap().attachments;
    let history = db.history("A").unwrap().into_iter().flat_map(|s| s.part.unwrap().attachments);
    let mut all: Vec<String> = current.into_iter().chain(history).map(|a| a.id).collect();
    fast.sort();
    all.sort();
    assert_eq!(fast, all);
    assert!(fast.contains(&old), "an older version's file");
    assert!(db.file_refs("B").unwrap().is_empty());
    assert!(db.file_refs("missing").unwrap().is_empty());
}

#[test]
fn unused_files_are_found_in_one_pass_over_parts_and_history() {
    let mut db = SqliteBackend::in_memory().unwrap();
    let hash = |s: &str| crate::auth::sha256_hex(s.as_bytes());
    let (in_part, in_history, unused) = (hash("part"), hash("history"), hash("unused"));
    // Stored as text inside the data, next to other hex digits.
    let part = Part { number: "A".into(), note: format!("ab{in_part}cd"), ..Default::default() };
    let old = Part { number: "B".into(), note: in_history.clone(), ..Default::default() };
    let history = vec![Snapshot { number: "B".into(), entry: HistoryEntry::default(), part: Some(old) }];
    db.commit(Change { revision: 1, parts: vec![part], history, ..Default::default() }).unwrap();
    let ids = vec![in_part, in_history, unused.clone(), "plain-id".into(), "A".into()];
    // Ids other than content hashes are searched for as text ("A" is the part number).
    assert_eq!(db.unused_files(&ids).unwrap(), vec![unused, "plain-id".to_string()]);
}

#[test]
fn attached_files_of_parts_and_their_history_are_kept() {
    let path = temp_file("attached.sqlite");
    let mut store = Store::with_backend(Box::new(SqliteBackend::open(&path).unwrap()), Vec::new()).unwrap();
    store.put_parts("u", vec![Part { number: "A".into(), ..Default::default() }, Part { number: "B".into(), ..Default::default() }]).unwrap();
    store.attach("u", "A", "a.pdf", None, b"current".to_vec()).unwrap();
    store.attach("u", "B", "b.pdf", None, b"old".to_vec()).unwrap();
    let b = store.get("B").unwrap().unwrap();
    let old = b.attachments[0].id.clone();
    // B drops its file; only the history snapshot still names it.
    store.put_parts("u", vec![Part { attachments: Vec::new(), ..b }]).unwrap();
    let current = store.get("A").unwrap().unwrap().attachments[0].id.clone();
    drop(store);
    let db = SqliteBackend::open(&path).unwrap();
    let unused = crate::auth::sha256_hex(b"unused");
    assert_eq!(db.unused_files(&[current, old, unused.clone()]).unwrap(), vec![unused]);
    drop(db);
    std::fs::remove_dir_all(path.parent().unwrap()).ok();
}

#[test]
fn many_files_are_checked_quickly() {
    let mut db = SqliteBackend::in_memory().unwrap();
    let ids: Vec<String> = (0..3000).map(|i| crate::auth::sha256_hex(i.to_string().as_bytes())).collect();
    let parts = (0..3000).map(|i| Part { number: format!("P{i}"), note: ids[i].clone() + &"x".repeat(2000), ..Default::default() }).collect();
    db.commit(Change { revision: 1, parts, ..Default::default() }).unwrap();
    let started = std::time::Instant::now();
    assert!(db.unused_files(&ids).unwrap().is_empty());
    assert!(started.elapsed() < std::time::Duration::from_secs(10), "{:?}", started.elapsed());
}

#[test]
fn trimmed_databases_are_compacted() {
    let path = temp_file("compact.sqlite");
    let mut store = Store::with_backend(Box::new(SqliteBackend::open(&path).unwrap()), Vec::new()).unwrap();
    for i in 0..20 {
        // Text that does not compress, so that the history takes room.
        let note: String = noise(48 * 1024).iter().map(|b| char::from(b'a' + b % 26)).collect();
        store.put_parts("u", vec![Part { number: "A".into(), note: format!("{i}{note}"), ..Default::default() }]).unwrap();
    }
    store.trim_history(HistoryRetention { keep: 1, max_age_days: None }).unwrap();
    let before = store.size().unwrap();
    let compaction = store.compaction().unwrap();
    compaction.copy().unwrap();
    assert!(store.finish_compaction(compaction).unwrap());
    let after = store.size().unwrap();
    assert!(after * 4 < before, "{after} of {before} bytes");
    assert_eq!(copies(&path), 0);
    // The server goes on with the compacted database.
    store.put_parts("u", vec![Part { number: "B".into(), ..Default::default() }]).unwrap();
    assert_eq!(store.history("A").unwrap().len(), 1);
    let rev = store.revision;
    drop(store);
    let again = Store::with_backend(Box::new(SqliteBackend::open(&path).unwrap()), Vec::new()).unwrap();
    assert_eq!((again.revision, again.count().unwrap()), (rev, 2));
    drop(again);
    std::fs::remove_dir_all(path.parent().unwrap()).ok();
}

#[test]
fn compactions_are_dropped_after_changes() {
    let path = temp_file("changed.sqlite");
    let mut store = Store::with_backend(Box::new(SqliteBackend::open(&path).unwrap()), Vec::new()).unwrap();
    let compaction = store.compaction().unwrap();
    compaction.copy().unwrap();
    store.put_parts("u", vec![Part { number: "A".into(), ..Default::default() }]).unwrap();
    assert!(!store.finish_compaction(compaction).unwrap(), "the copy misses part A");
    assert_eq!(copies(&path), 0);
    assert!(store.get("A").unwrap().is_some());
    store.compact().unwrap();
    assert!(store.get("A").unwrap().is_some());
    assert!(SqliteBackend::in_memory().unwrap().compaction().is_none());
    drop(store);
    std::fs::remove_dir_all(path.parent().unwrap()).ok();
}

/// The compacted copies left next to the database.
fn copies(path: &Path) -> usize {
    let name = format!("{}.compact", path.file_name().unwrap().to_string_lossy());
    std::fs::read_dir(path.parent().unwrap()).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().starts_with(&name)).count()
}

#[test]
fn two_compactions_write_copies_of_their_own() {
    let path = temp_file("twice.sqlite");
    let mut store = Store::with_backend(Box::new(SqliteBackend::open(&path).unwrap()), Vec::new()).unwrap();
    for i in 0..3 {
        store.put_parts("u", vec![Part { number: format!("P{i}"), note: "x".repeat(4096), ..Default::default() }]).unwrap();
    }
    let (a, b) = (store.compaction().unwrap(), store.compaction().unwrap());
    assert_ne!(a.target, b.target);
    a.copy().unwrap();
    b.copy().unwrap();
    assert_eq!(copies(&path), 2);
    // A server stopped while compacting leaves its copy, removed at the next start.
    std::fs::copy(&b.target, with_suffix(&path, ".compact-1-2-3")).unwrap();
    assert!(store.finish_compaction(a).unwrap());
    // The second copy is older than the database that took the first one.
    assert!(!store.finish_compaction(b).unwrap());
    assert_eq!(store.count().unwrap(), 3);
    let rev = store.revision;
    assert_eq!(copies(&path), 1);
    drop(store);
    let again = Store::with_backend(Box::new(SqliteBackend::open(&path).unwrap()), Vec::new()).unwrap();
    assert_eq!((again.revision, again.count().unwrap()), (rev, 3));
    assert_eq!(copies(&path), 0);
    drop(again);
    std::fs::remove_dir_all(path.parent().unwrap()).ok();
}

#[cfg(unix)]
#[test]
fn compacted_copies_are_private() {
    use std::os::unix::fs::PermissionsExt;
    let path = temp_file("private.sqlite");
    let store = Store::with_backend(Box::new(SqliteBackend::open(&path).unwrap()), Vec::new()).unwrap();
    let compaction = store.compaction().unwrap();
    compaction.copy().unwrap();
    assert_eq!(std::fs::metadata(&compaction.target).unwrap().permissions().mode() & 0o077, 0);
    compaction.discard();
    drop(store);
    std::fs::remove_dir_all(path.parent().unwrap()).ok();
}

/// Bytes that do not compress.
pub(crate) fn noise(len: usize) -> Vec<u8> {
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 32) as u8
        })
        .collect()
}

/// A part with a macro and a file, as an EPLAN import stores it.
fn macro_part(number: &str) -> Part {
    let variant = serde_json::json!({ "lines": vec![[0.0, 0.0, 4.0, 8.0]; 300], "texts": vec!["-K1"; 50] });
    Part { number: number.into(), description: "Contactor".into(), eplan_variants: vec![openecraft_parts::Shared::new(variant)], ..Default::default() }
}

#[test]
fn part_data_history_and_files_are_stored_compressed() {
    let mut db = SqliteBackend::in_memory().unwrap();
    let ema = "<O4 Build=\"1\"><O17 A1=\"0\"/></O4>
".repeat(400).into_bytes();
    let png = noise(4000);
    let attach = |p: Part| Part { attachments: vec![Attachment { id: "ema1".into(), ..Default::default() }], ..p };
    let part = attach(macro_part("K1"));
    let snapshot = Snapshot { number: "K1".into(), entry: HistoryEntry { revision: 1, ..Default::default() }, part: Some(part.clone()) };
    let files = vec![StoredFile { id: "ema1".into(), name: "K1.ema".into(), data: ema.clone() }, StoredFile { id: "png1".into(), name: "K1.png".into(), data: png.clone() }];
    db.commit(Change { revision: 1, parts: vec![part.clone()], history: vec![snapshot], files, ..Default::default() }).unwrap();
    let types: (String, String, String) =
        db.conn.query_row("SELECT typeof(p.data), typeof(p.models), typeof(h.part) FROM parts p, history h", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
    assert_eq!(types, ("blob".into(), "blob".into(), "blob".into()));
    let packed: Vec<(String, bool, usize)> = {
        let mut stmt = db.conn.prepare("SELECT id, packed, length(data) FROM files ORDER BY id").unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? as usize))).unwrap().collect::<Result<_, _>>().unwrap()
    };
    assert!(packed[0].1 && packed[0].2 * 10 < ema.len(), "{packed:?}");
    assert_eq!((packed[1].1, packed[1].2), (false, png.len()), "not compressible: stored as it is");
    // Everything reads back as it was written.
    assert_eq!(db.part("K1").unwrap().unwrap(), part);
    assert_eq!(db.candidates(&["contactor".into()], &[], false).unwrap(), vec![part.clone()]);
    assert_eq!(db.history("K1").unwrap()[0].part.as_ref(), Some(&part));
    assert_eq!(db.file("ema1").unwrap().unwrap().data, ema);
    assert_eq!(db.file("png1").unwrap().unwrap().data, png);
    // The compressed history still refers to its file.
    db.commit(Change { revision: 2, parts: vec![macro_part("K1")], ..Default::default() }).unwrap();
    assert_eq!(db.unused_files(&["ema1".into(), "png1".into()]).unwrap(), ["png1"]);
    let trimmed = db.trim_history(HistoryLimit { keep: 1, before: Some(u64::MAX) }).unwrap();
    assert_eq!(trimmed.entries, 0, "the newest entry stays");
}

#[test]
fn plain_rows_of_earlier_versions_are_read_and_compacted() {
    let path = temp_file("plain.sqlite");
    let part = macro_part("K1");
    let ema = "<O4/>
".repeat(2000).into_bytes();
    {
        // The tables as earlier versions wrote them: JSON text, files without `packed`.
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(&SCHEMA.replace(", packed INTEGER NOT NULL DEFAULT 0", "")).unwrap();
        let (data, models) = crate::storage::split_models(&part);
        let data = serde_json::to_string(&Part { attachments: vec![Attachment { id: "f1".into(), ..Default::default() }], ..data }).unwrap();
        conn.execute("INSERT INTO meta (key, value) VALUES ('revision', '3')", []).unwrap();
        conn.execute("INSERT INTO parts (number, search, catalog, data, models) VALUES ('K1', 'k1', '', ?1, ?2)", params![data, serde_json::to_string(&models).unwrap()]).unwrap();
        conn.execute("INSERT INTO history (number, entry, part) VALUES ('K1', '{}', ?1)", [serde_json::to_string(&part).unwrap()]).unwrap();
        conn.execute("INSERT INTO files (id, name, data) VALUES ('f1', 'K1.ema', ?1)", [&ema]).unwrap();
    }
    let mut store = Store::with_backend(Box::new(SqliteBackend::open(&path).unwrap()), Vec::new()).unwrap();
    assert_eq!(store.get("K1").unwrap().unwrap().eplan_variants, part.eplan_variants);
    assert_eq!(store.file("f1").unwrap().unwrap().data, ema);
    assert_eq!(store.history_part("K1", 0).unwrap().unwrap(), part);
    assert_eq!(store.collect_garbage().unwrap(), 0, "the part refers to the file");
    let compaction = store.compaction().unwrap();
    compaction.copy().unwrap();
    assert!(store.finish_compaction(compaction).unwrap());
    drop(store);
    let db = SqliteBackend::open(&path).unwrap();
    let types: (String, String, bool) =
        db.conn.query_row("SELECT typeof(p.models), typeof(h.part), f.packed FROM parts p, history h, files f", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
    assert_eq!(types, ("blob".into(), "blob".into(), true), "compressed by the compaction");
    assert_eq!(db.part("K1").unwrap().unwrap().eplan_variants, part.eplan_variants);
    assert_eq!(db.file("f1").unwrap().unwrap().data, ema);
    drop(db);
    std::fs::remove_dir_all(path.parent().unwrap()).ok();
}
