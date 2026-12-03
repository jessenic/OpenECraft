use super::*;
use crate::storage::tests::temp_file;
use crate::storage::Store;
use openecraft_parts::default_catalog;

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
