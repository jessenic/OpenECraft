use super::*;
use crate::parts_server::Server;
use openecraft_client::{ehttp, Endpoint, PortalKind};
use crate::testing::{part, run, session_with, temp_dir, FakeServer, URL};
use openecraft_parts::to_csv;

fn server() -> FakeServer {
    let server = FakeServer::default();
    server.parts.borrow_mut().extend([part("ACME.K1", "Contactors"), part("ACME.F1", "Fuses"), part("ACME.K2", "Contactors")]);
    server
}

#[test]
fn search_and_get() {
    let mut s = session_with(&server());
    assert_eq!(run(&mut s, "parts_connect", json!({})).unwrap()["info"]["parts"], 3);
    let hits = run(&mut s, "parts_search", json!({ "group": "Contactors", "limit": 1 })).unwrap();
    assert_eq!(hits["total"], 2);
    assert_eq!(hits["parts"], json!([{ "number": "ACME.K1", "manufacturer": "ACME", "type_number": "", "description": "", "group": "Contactors" }]));
    let full = run(&mut s, "parts_search", json!({ "query": "F1", "full": true })).unwrap();
    assert!(full["parts"][0].get("price").is_some());
    assert_eq!(run(&mut s, "parts_get", json!({ "number": "ACME.F1" })).unwrap()["group"], "Fuses");
    assert_eq!(run(&mut s, "parts_get", json!({ "number": "NOPE" })).unwrap_err(), "Unknown part: NOPE");
}

#[test]
fn save_rename_and_delete() {
    let srv = server();
    let mut s = session_with(&srv);
    run(&mut s, "parts_save", json!({ "part": { "number": "ACME.X1", "description": "New" } })).unwrap();
    assert!(srv.parts.borrow().iter().any(|p| p.number == "ACME.X1" && p.description == "New"));
    assert!(run(&mut s, "parts_save", json!({ "part": { "description": "no number" } })).is_err());
    assert!(run(&mut s, "parts_save", json!({ "part": { "number": "A", "price": "cheap" } })).unwrap_err().starts_with("Not a valid part"));

    assert_eq!(run(&mut s, "parts_rename", json!({ "number": "ACME.X1", "new_number": "ACME.K1" })).unwrap_err(), "Part number already exists");
    run(&mut s, "parts_rename", json!({ "number": "ACME.X1", "new_number": "ACME.X2" })).unwrap();
    let numbers: Vec<String> = srv.parts.borrow().iter().map(|p| p.number.clone()).collect();
    assert!(numbers.contains(&"ACME.X2".to_string()) && !numbers.contains(&"ACME.X1".to_string()));

    run(&mut s, "parts_delete", json!({ "number": "ACME.X2" })).unwrap();
    assert!(run(&mut s, "parts_delete", json!({ "number": "ACME.X2" })).is_err());
}

#[test]
fn changes_need_the_token() {
    let srv = server();
    let mut s = session_with(&srv);
    s.server.endpoint.token = String::new();
    assert_eq!(run(&mut s, "parts_delete", json!({ "number": "ACME.K1" })).unwrap_err(), "invalid token");
    run(&mut s, "parts_connect", json!({ "token": crate::testing::TOKEN })).unwrap();
    run(&mut s, "parts_delete", json!({ "number": "ACME.K1" })).unwrap();
}

#[test]
fn unreachable_server() {
    let mut s = Session::new(Server { endpoint: Endpoint { url: "http://elsewhere".into(), token: String::new() }, kind: PortalKind::OpenECraft, credentials: Box::new(crate::testing::NoCredentials), transport: Box::new(server()) });
    // Without the server the parts of the project and the built-in catalog are searched.
    let hits = run(&mut s, "parts_search", json!({ "query": "CBL 4G1.5" })).unwrap();
    assert_eq!(hits["source"], "local");
    assert!(hits["server_error"].as_str().unwrap().starts_with("connection failed"), "{hits}");
    assert!(hits["parts"].as_array().unwrap().iter().any(|p| p["number"] == "GEN.CBL-4G1.5"), "{hits}");
    assert_eq!(run(&mut s, "parts_get", json!({ "number": "GEN.CBL-4G1.5" })).unwrap()["group"], "Cables");
    assert!(run(&mut s, "parts_get", json!({ "number": "NOPE" })).unwrap_err().starts_with("connection failed"));
    run(&mut s, "parts_connect", json!({ "url": URL })).unwrap();
    assert_eq!(run(&mut s, "parts_search", json!({ "local": true, "query": "ACME" })).unwrap()["total"], 0, "only the project and the catalog");
    assert_eq!(run(&mut s, "parts_search", json!({ "query": "ACME" })).unwrap()["source"], "server");
    // A part the server does not know comes from the built-in catalog.
    assert_eq!(run(&mut s, "parts_get", json!({ "number": "GEN.CBL-4G1.5" })).unwrap()["group"], "Cables");
}

#[test]
fn import_and_export_files() {
    let dir = temp_dir("parts-files");
    let srv = server();
    let mut s = session_with(&srv);
    let file = dir.join("new.csv");
    std::fs::write(&file, to_csv(&[part("ACME.N1", "New"), part("ACME.N2", "New")])).unwrap();
    assert_eq!(run(&mut s, "parts_import", json!({ "path": file.to_str().unwrap() })).unwrap()["imported"], 2);
    assert_eq!(srv.parts.borrow().len(), 5);

    let csv = run(&mut s, "parts_export", json!({})).unwrap();
    assert!(csv.as_str().unwrap().contains("ACME.N2"));
    let out = dir.join("all.csv");
    run(&mut s, "parts_export", json!({ "path": out.to_str().unwrap() })).unwrap();
    assert_eq!(openecraft_parts::from_csv(&std::fs::read_to_string(out).unwrap()).unwrap().len(), 5);
}

#[test]
fn edz_files_are_imported_with_their_pictures_and_macros() {
    let dir = temp_dir("parts-edz");
    let srv = server();
    let mut s = session_with(&srv);
    let part = r#"<partsmanagement><part P_ARTICLE_PARTNR="SIE.LOGO" P_ARTICLE_DESCR1="en_US@Logic module;" /></partsmanagement>"#;
    let manifest = r#"<manifest><packages><package type="part" key="SIE.LOGO"><items>
        <item type="partxml" locator="SIE.LOGO.part.xml"/><item type="picture" locator="Siemens\logo.png"/><item type="macro" locator="Siemens\logo.ema"/>
        </items></package></packages></manifest>"#;
    let mut w = sevenz_rust2::ArchiveWriter::new(std::io::Cursor::new(Vec::new())).unwrap();
    for (name, data) in [("manifest.xml", manifest.as_bytes()), ("items/partxml/SIE.LOGO.part.xml", part.as_bytes()), ("items/picture/Siemens/logo.png", b"PNG"), ("items/macro/Siemens/logo.ema", b"<EplanPxfRoot/>")] {
        w.push_archive_entry(sevenz_rust2::ArchiveEntry::new_file(name), Some(data)).unwrap();
    }
    let file = dir.join("logo.edz");
    std::fs::write(&file, w.finish().unwrap().into_inner()).unwrap();
    let r = run(&mut s, "parts_import", json!({ "path": file.to_str().unwrap() })).unwrap();
    assert_eq!(r["imported"], 1);
    assert_eq!(r["attached"], json!([{ "number": "SIE.LOGO", "file": "logo.png" }, { "number": "SIE.LOGO", "file": "logo.ema" }]));
    let parts = srv.parts.borrow();
    let logo = parts.iter().find(|p| p.number == "SIE.LOGO").unwrap();
    assert_eq!(logo.description, "Logic module");
    let files: Vec<(&str, AttachmentKind)> = logo.attachments.iter().map(|a| (a.name.as_str(), a.kind)).collect();
    assert_eq!(files, [("logo.png", AttachmentKind::Image), ("logo.ema", AttachmentKind::Other)]);
}

#[test]
fn search_with_portal_filters_and_facets() {
    let srv = server();
    {
        let mut parts = srv.parts.borrow_mut();
        parts[0].voltage = "24 V DC".into();
        parts[0].catalog = "acme_2026".into();
        parts[2].lifecycle = openecraft_parts::portal::Lifecycle::Discontinued;
        parts[2].successor = "ACME.K1".into();
    }
    let mut s = session_with(&srv);
    let hits = run(&mut s, "parts_search", json!({ "attributes": { "Voltage": "24 V DC" } })).unwrap();
    assert_eq!(hits["total"], 1);
    assert_eq!(hits["parts"][0]["catalog"], "acme_2026");
    let hits = run(&mut s, "parts_search", json!({ "lifecycle": "discontinued" })).unwrap();
    assert_eq!(hits["parts"][0]["successor"], "ACME.K1");
    let hits = run(&mut s, "parts_search", json!({ "sort": "Number", "descending": true, "facets": true })).unwrap();
    assert_eq!(hits["parts"][0]["number"], "ACME.K2");
    assert_eq!(hits["facets"]["group"], json!([["Contactors", 2], ["Fuses", 1]]));
    assert_eq!(hits["attributes"]["Voltage"], json!([["24 V DC", 1]]));
    let err = run(&mut s, "parts_search", json!({ "lifecycle": "old" })).unwrap_err();
    assert!(err.contains("Active, PhaseOut, Discontinued"), "{err}");
}

#[test]
fn sign_in_favorites_and_users() {
    let srv = server();
    let mut s = session_with(&srv);
    s.server.endpoint.token = String::new();
    assert_eq!(run(&mut s, "parts_connect", json!({ "user": "ann", "password": "no" })).unwrap_err(), "wrong user name or password");
    run(&mut s, "parts_connect", json!({ "user": "ann", "password": "pw" })).unwrap();
    assert_eq!(s.server.endpoint.token, crate::testing::TOKEN);
    assert_eq!(run(&mut s, "parts_favorites", json!({ "add": "ACME.K1" })).unwrap(), json!(["ACME.K1"]));
    assert_eq!(run(&mut s, "parts_favorites", json!({ "add": "ACME.K2", "remove": "ACME.K1" })).unwrap(), json!(["ACME.K2"]));
    assert_eq!(run(&mut s, "parts_favorites", json!({})).unwrap(), json!(["ACME.K2"]));

    let u = run(&mut s, "parts_user_save", json!({ "name": "max", "role": "manufacturer", "manufacturer": "ACME", "password": "x" })).unwrap();
    assert_eq!(u["role"], "Manufacturer");
    assert!(run(&mut s, "parts_user_save", json!({ "name": "max", "role": "boss" })).is_err());
    assert_eq!(run(&mut s, "parts_users", json!({})).unwrap()[0]["name"], "max");
    srv.users.borrow_mut()[0].pending = true;
    assert_eq!(run(&mut s, "parts_user_approve", json!({ "name": "max" })).unwrap()["name"], "max");
    assert!(!srv.users.borrow()[0].pending);
    assert!(run(&mut s, "parts_user_approve", json!({ "name": "nobody" })).is_err());
    run(&mut s, "parts_user_delete", json!({ "name": "max" })).unwrap();
    assert!(srv.users.borrow().is_empty());
}

#[test]
fn roles_and_grants() {
    let srv = server();
    let mut s = session_with(&srv);
    let r = run(&mut s, "parts_role", json!({ "name": "buyer", "rights": "read, edit_parts" })).unwrap();
    assert_eq!(r["policy"]["roles"][0]["rights"], json!(["read", "edit_parts"]));
    assert!(run(&mut s, "parts_role", json!({ "name": "x", "rights": "fly" })).unwrap_err().contains("fly"));
    run(&mut s, "parts_grant", json!({ "subject": "group", "name": "corp:Purchasing", "role": "buyer", "scope": "ACME" })).unwrap();
    run(&mut s, "parts_grant", json!({ "subject": "group", "name": "corp:Purchasing", "role": "buyer", "scope": "acme" })).unwrap();
    run(&mut s, "parts_grant", json!({ "subject": "user", "name": "max", "role": "reader", "deny": true })).unwrap();
    assert!(run(&mut s, "parts_grant", json!({ "subject": "team", "name": "x", "role": "reader" })).is_err());
    assert!(run(&mut s, "parts_grant", json!({ "subject": "user", "name": "x", "role": "nobody" })).unwrap_err().contains("nobody"));
    let grants = srv.policy.borrow().grants.clone();
    assert_eq!(grants.len(), 2, "the same grant once");
    assert!(grants[1].deny && grants[1].scope == "*");
    assert!(run(&mut s, "parts_role", json!({ "name": "buyer", "delete": true })).is_err(), "still granted");
    run(&mut s, "parts_grant", json!({ "subject": "group", "name": "corp:Purchasing", "revoke": true })).unwrap();
    assert!(run(&mut s, "parts_grant", json!({ "subject": "group", "name": "corp:Purchasing", "revoke": true })).is_err());
    run(&mut s, "parts_role", json!({ "name": "buyer", "delete": true })).unwrap();
    assert!(run(&mut s, "parts_role", json!({ "name": "buyer", "delete": true })).is_err());
    let shown = run(&mut s, "parts_registration", json!({})).unwrap();
    assert_eq!((shown["enabled"].clone(), shown["approval"].clone()), (json!(false), json!(true)));
    assert_eq!(run(&mut s, "parts_registration", json!({ "enabled": true })).unwrap()["approval"], true, "kept");
    assert_eq!(run(&mut s, "parts_registration", json!({ "approval": false })).unwrap()["enabled"], true, "kept");
    assert!(srv.registration.borrow().enabled && !srv.registration.borrow().approval);
    let done = run(&mut s, "parts_compact", json!({ "keep": 3, "max_age_days": 30 })).unwrap();
    assert_eq!((done["retention"]["keep"].clone(), done["retention"]["max_age_days"].clone(), done["entries"].clone()), (json!(3), json!(30), json!(4)));
    assert_eq!(run(&mut s, "parts_compact", json!({})).unwrap()["retention"]["keep"], 20);
    run(&mut s, "parts_access", json!({ "anonymous": "none" })).unwrap();
    let shown = run(&mut s, "parts_access", json!({})).unwrap();
    assert_eq!(shown["policy"]["grants"].as_array().unwrap().len(), 1);
    assert!(shown["policy"].get("anonymous").is_none());
}

#[test]
fn catalogs_files_and_history() {
    let dir = temp_dir("parts-portal");
    let srv = server();
    let mut s = session_with(&srv);
    let c = run(&mut s, "parts_catalog_save", json!({ "catalog": { "name": "ACME 2026", "manufacturer": "ACME" } })).unwrap();
    assert_eq!(c["id"], "acme_2026");
    assert!(run(&mut s, "parts_catalog_save", json!({ "catalog": {} })).is_err());
    assert_eq!(run(&mut s, "parts_catalogs", json!({})).unwrap()[0]["name"], "ACME 2026");
    run(&mut s, "parts_catalog_delete", json!({ "id": "acme_2026" })).unwrap();
    assert!(srv.catalogs.borrow().is_empty());

    let sheet = dir.join("k1 sheet.pdf");
    std::fs::write(&sheet, b"%PDF").unwrap();
    let r = run(&mut s, "parts_attach", json!({ "number": "ACME.K1", "path": sheet.to_str().unwrap() })).unwrap();
    assert_eq!(r["attachments"][0]["name"], "k1 sheet.pdf");
    assert_eq!(r["attachments"][0]["kind"], "Datasheet");
    let id = r["attachments"][0]["id"].as_str().unwrap().to_string();
    let out = dir.join("copy.pdf");
    assert_eq!(run(&mut s, "parts_file", json!({ "id": id, "path": out.to_str().unwrap() })).unwrap()["bytes"], 4);
    assert_eq!(std::fs::read(&out).unwrap(), b"%PDF");
    let r = run(&mut s, "parts_attach", json!({ "number": "ACME.K1", "path": sheet.to_str().unwrap(), "kind": "manual" })).unwrap();
    assert_eq!(r["attachments"][1]["kind"], "Manual");
    let r = run(&mut s, "parts_detach", json!({ "number": "ACME.K1", "id": id })).unwrap();
    assert_eq!(r["attachments"].as_array().unwrap().len(), 1);

    assert_eq!(run(&mut s, "parts_history", json!({ "number": "ACME.K1" })).unwrap()[0]["change"], "Created");
    assert_eq!(run(&mut s, "parts_history", json!({ "number": "ACME.K1", "revision": 1 })).unwrap()["number"], "ACME.K1");
    assert!(run(&mut s, "parts_history", json!({ "number": "ACME.K1", "revision": 7 })).is_err());
}

#[test]
fn project_parts_are_checked_for_updates() {
    let srv = server();
    let mut s = session_with(&srv);
    run(&mut s, "new_project", json!({})).unwrap();
    run(&mut s, "place_symbol", json!({ "page": "1", "symbol": "coil", "x": 100, "y": 100 })).unwrap();
    run(&mut s, "assign_part", json!({ "tag": "-K1", "number": "ACME.K2" })).unwrap();
    assert_eq!(run(&mut s, "parts_check_updates", json!({})).unwrap()["updates"], json!([]));
    {
        let mut parts = srv.parts.borrow_mut();
        let k2 = parts.iter_mut().find(|p| p.number == "ACME.K2").unwrap();
        k2.description = "newer".into();
        k2.lifecycle = openecraft_parts::portal::Lifecycle::PhaseOut;
        k2.successor = "ACME.K1".into();
        k2.revision = 5;
    }
    let r = run(&mut s, "parts_check_updates", json!({})).unwrap();
    assert_eq!(r["updates"][0]["kind"], "PhaseOut");
    assert_eq!(r["updates"][0]["successor"], "ACME.K1");
    assert_eq!(r["applied"], 0);
    assert_eq!(run(&mut s, "parts_check_updates", json!({ "apply": true })).unwrap()["applied"], 1);
    let k2 = s.project().unwrap().parts.iter().find(|p| p.number == "ACME.K2").unwrap().clone();
    assert_eq!(k2.description, "newer");
    assert_eq!(run(&mut s, "parts_check_updates", json!({})).unwrap()["updates"], json!([]));
}

#[test]
fn devices_get_parts_from_the_server() {
    let mut s = session_with(&server());
    run(&mut s, "new_project", json!({})).unwrap();
    run(&mut s, "place_symbol", json!({ "page": "1", "symbol": "coil", "x": 100, "y": 100 })).unwrap();
    run(&mut s, "assign_part", json!({ "tag": "-K1", "number": "ACME.K2" })).unwrap();
    assert!(s.project().unwrap().parts.iter().any(|p| p.number == "ACME.K2"));
    assert_eq!(run(&mut s, "assign_part", json!({ "tag": "-K1", "number": "NOPE" })).unwrap_err(), "Unknown part: NOPE");
}

/// Public metadata accepts any credentials; the download gateway checks the PAT.
struct Portal;

impl crate::parts_server::Transport for Portal {
    fn fetch(&self, request: &ehttp::Request) -> ehttp::Result<ehttp::Response> {
        let public = request.url.starts_with("https://dataportal.eplan.com/api/parts");
        let download = request.url == "https://dataportal.eplan.com/api/token/fileprovider";
        let authorized = request.headers.get("Authorization") == Some("Bearer PAT:secret");
        let (status, body) = match (public, download, authorized) {
            (true, _, _) => (200, r#"{"data":[{"type":"parts","id":"9","attributes":{"part_number":"RIT.1","designation":"Enclosure"}}],"meta":{"total":1}}"#),
            (_, true, true) => {
                assert_eq!(request.method, ehttp::Method::GET);
                assert!(request.body.is_empty());
                (200, r#"{"data":{"attributes":{"token":"provider-fixture"}}}"#)
            }
            (_, true, false) => (401, "{}"),
            _ => (404, "{}"),
        };
        Ok(ehttp::Response { url: request.url.clone(), ok: status == 200, status, status_text: String::new(), headers: ehttp::Headers::default(), bytes: body.as_bytes().to_vec() })
    }
}

#[test]
fn eplan_data_portal() {
    let mut s = Session::new(Server { endpoint: Endpoint { url: URL.into(), token: "admin".into() }, kind: PortalKind::OpenECraft, credentials: Box::new(crate::testing::NoCredentials), transport: Box::new(Portal) });
    assert!(run(&mut s, "parts_connect", json!({ "kind": "Eplan" })).is_err(), "no token");
    let v = run(&mut s, "parts_connect", json!({ "kind": "eplan", "token": "secret" })).unwrap();
    assert_eq!((v["kind"].as_str(), v["url"].as_str(), v["info"]["parts"].as_u64()), (Some("Eplan"), Some("https://dataportal.eplan.com/api"), Some(1)));
    let v = run(&mut s, "parts_search", json!({ "query": "enclosure" })).unwrap();
    assert_eq!((v["total"].as_u64(), v["parts"][0]["number"].as_str()), (Some(1), Some("RIT.1")));
    let v = run(&mut s, "parts_get", json!({ "number": "RIT.1" })).unwrap();
    assert_eq!(v["description"].as_str(), Some("Enclosure"));
    assert!(run(&mut s, "parts_catalogs", json!({})).unwrap_err().contains("EPLAN Data Portal"));
}

#[test]
fn company_forms_are_published_and_added_to_projects() {
    let srv = server();
    let mut s = session_with(&srv);
    run(&mut s, "new_project", json!({})).unwrap();
    assert!(run(&mut s, "parts_company_forms", json!({})).unwrap_err().contains("no form library"));
    assert!(run(&mut s, "parts_company_forms", json!({ "publish": true })).unwrap_err().contains("no title blocks"));
    run(&mut s, "set_title_block", json!({ "name": "Company", "based_on": "Compact" })).unwrap();
    run(&mut s, "set_frame", json!({ "name": "Company A4", "based_on": "A4 portrait" })).unwrap();
    let sent = run(&mut s, "parts_company_forms", json!({ "publish": true })).unwrap();
    assert_eq!((sent["title_blocks"].as_u64(), sent["frames"].as_u64()), (Some(1), Some(1)));
    assert!(srv.libraries.borrow()["forms"].contains("Company A4"));

    run(&mut s, "new_project", json!({ "discard": true })).unwrap();
    let got = run(&mut s, "parts_company_forms", json!({})).unwrap();
    assert_eq!((got["title_blocks"].as_u64(), got["frames"].as_u64()), (Some(1), Some(1)));
    let prj = s.project().unwrap();
    assert_eq!((prj.forms.title_blocks[0].name.as_str(), prj.forms.frames[0].name.as_str()), ("Company", "Company A4"));
}

#[test]
fn grid_operator_profiles_are_shared_on_the_parts_server() {
    let srv = server();
    let mut s = session_with(&srv);
    run(&mut s, "new_project", json!({})).unwrap();
    assert!(run(&mut s, "parts_company_forms", json!({ "library": "grid_operators" })).unwrap_err().contains("no grid operator profiles"));
    assert!(run(&mut s, "parts_company_forms", json!({ "library": "grid_operators", "publish": true })).unwrap_err().contains("no grid operator profiles"));
    let mine = json!([{ "id": "de-local", "name": "Local grid", "country": "DE", "rules": { "apz": false } }]);
    run(&mut s, "import_grid_profiles", json!({ "json": mine.to_string() })).unwrap();
    run(&mut s, "parts_company_forms", json!({ "library": "grid_operators", "publish": true })).unwrap();
    assert!(srv.libraries.borrow()["grid_operators"].contains("de-local"));
    run(&mut s, "new_project", json!({ "discard": true })).unwrap();
    let got = run(&mut s, "parts_company_forms", json!({ "library": "grid_operators" })).unwrap();
    assert_eq!(got["imported"], json!(["de-local"]));
    assert_eq!(s.project().unwrap().grid.profiles[0].name, "Local grid");
}

#[test]
fn eplan_uses_shared_pat_without_caching_it_or_requiring_a_token_argument() {
    struct SharedCredentials(std::sync::Arc<std::sync::Mutex<String>>);
    impl openecraft_client::credentials::CredentialStore for SharedCredentials {
        fn load(&self, url: &str) -> Result<Option<String>, openecraft_client::credentials::CredentialError> {
            assert_eq!(url, "https://dataportal.eplan.com/api");
            let token = self.0.lock().unwrap().clone();
            Ok((!token.is_empty()).then_some(token))
        }
        fn save(&self, _: &str, _: &str) -> Result<bool, openecraft_client::credentials::CredentialError> { panic!("MCP must not save credentials") }
        fn forget(&self, _: &str) -> Result<bool, openecraft_client::credentials::CredentialError> { panic!("MCP must not delete credentials") }
    }
    let saved = std::sync::Arc::new(std::sync::Mutex::new("secret".to_string()));
    let mut s = Session::new(Server { endpoint: Endpoint { url: URL.into(), token: String::new() }, kind: PortalKind::OpenECraft, transport: Box::new(Portal), credentials: Box::new(SharedCredentials(saved.clone())) });
    run(&mut s, "parts_connect", json!({ "kind": "Eplan" })).unwrap();
    assert!(s.server.endpoint.token.is_empty(), "the shared PAT is not cached as an explicit override");
    *saved.lock().unwrap() = "rotated-invalid-pat".into();
    assert!(run(&mut s, "parts_connect", json!({})).is_err());
    *saved.lock().unwrap() = "secret".into();
    run(&mut s, "parts_connect", json!({})).unwrap();
    saved.lock().unwrap().clear();
    assert!(run(&mut s, "parts_connect", json!({})).is_err());
    run(&mut s, "parts_connect", json!({ "token": "secret" })).unwrap();
    assert!(saved.lock().unwrap().is_empty(), "MCP does not persist explicit session credentials");
}

#[test]
fn changes_use_the_sign_in_saved_by_the_editor() {
    struct SavedSignIn;
    impl openecraft_client::credentials::CredentialStore for SavedSignIn {
        fn load(&self, _: &str) -> Result<Option<String>, openecraft_client::credentials::CredentialError> { Ok(None) }
        fn save(&self, _: &str, _: &str) -> Result<bool, openecraft_client::credentials::CredentialError> { Ok(false) }
        fn forget(&self, _: &str) -> Result<bool, openecraft_client::credentials::CredentialError> { Ok(false) }
        fn load_sign_in(&self, url: &str) -> Result<Option<String>, openecraft_client::credentials::CredentialError> {
            assert_eq!(url, URL);
            Ok(Some(crate::testing::TOKEN.into()))
        }
        fn save_sign_in(&self, _: &str, _: &str) -> Result<bool, openecraft_client::credentials::CredentialError> { panic!("MCP must not save credentials") }
    }
    let srv = server();
    let mut s = Session::new(Server { endpoint: Endpoint { url: URL.into(), token: String::new() }, kind: PortalKind::OpenECraft, credentials: Box::new(SavedSignIn), transport: Box::new(srv.clone()) });
    run(&mut s, "parts_save", json!({ "part": { "number": "ACME.X2", "description": "Saved sign-in" } })).unwrap();
    assert!(srv.parts.borrow().iter().any(|p| p.number == "ACME.X2"));
    assert!(s.server.endpoint.token.is_empty(), "the saved sign-in is not cached as an explicit token");
}

#[test]
fn requests_use_the_sign_in_with_cloudflare_access() {
    use openecraft_client::credentials::{CredentialError, CredentialStore};
    #[derive(Default)]
    struct AccessGrant(std::sync::Mutex<Option<String>>);
    impl CredentialStore for AccessGrant {
        fn load(&self, _: &str) -> Result<Option<String>, CredentialError> { Ok(None) }
        fn save(&self, _: &str, _: &str) -> Result<bool, CredentialError> { Ok(false) }
        fn forget(&self, _: &str) -> Result<bool, CredentialError> { Ok(false) }
        fn load_access(&self, _: &str) -> Result<Option<String>, CredentialError> { Ok(self.0.lock().unwrap().clone()) }
        fn forget_access(&self, _: &str) -> Result<bool, CredentialError> { Ok(self.0.lock().unwrap().take().is_some()) }
    }
    let grant = openecraft_client::access::Grant {
        client_id: "client".into(),
        token_endpoint: format!("{URL}/token"),
        resource: URL.into(),
        // Access swaps its token for the user's; the fake server takes it as a session.
        access_token: crate::testing::TOKEN.into(),
        expires_at: openecraft_client::access::now() + 600,
        refresh_token: String::new(),
    };
    let store = AccessGrant(std::sync::Mutex::new(Some(serde_json::to_string(&grant).unwrap())));
    let srv = server();
    // A token of the server itself (OPENECRAFT_TOKEN) gives way to the sign-in.
    let mut s = Session::new(Server { endpoint: Endpoint { url: URL.into(), token: "from-the-environment".into() }, kind: PortalKind::OpenECraft, credentials: Box::new(store), transport: Box::new(srv.clone()) });
    run(&mut s, "parts_save", json!({ "part": { "number": "ACME.X3", "description": "Cloudflare Access" } })).unwrap();
    assert!(srv.parts.borrow().iter().any(|p| p.number == "ACME.X3"));
    assert_eq!(run(&mut s, "parts_sign_out_access", json!({})).unwrap()["removed"], true);
    assert!(run(&mut s, "parts_save", json!({ "part": { "number": "ACME.X4" } })).is_err(), "signed out");
}

#[test]
fn a_refusal_of_cloudflare_access_says_how_to_sign_in() {
    struct Access;
    impl crate::parts_server::Transport for Access {
        fn fetch(&self, request: &ehttp::Request) -> ehttp::Result<ehttp::Response> {
            let mut headers = ehttp::Headers::default();
            headers.insert("WWW-Authenticate", "Bearer error=\"invalid_token\"");
            Ok(ehttp::Response { url: request.url.clone(), ok: false, status: 401, status_text: String::new(), headers, bytes: b"Missing or invalid access token".to_vec() })
        }
    }
    let mut s = Session::new(Server { endpoint: Endpoint { url: URL.into(), token: "from-the-environment".into() }, kind: PortalKind::OpenECraft, credentials: Box::new(crate::testing::NoCredentials), transport: Box::new(Access) });
    let err = run(&mut s, "parts_save", json!({ "part": { "number": "ACME.X5" } })).unwrap_err();
    assert!(err.contains("parts_sign_in_access"), "{err}");
    let found = run(&mut s, "parts_search", json!({ "query": "x" })).unwrap();
    assert!(found["server_error"].as_str().unwrap_or_default().contains("parts_sign_in_access"), "{found}");
}

/// An EPLAN macro of one symbol.
fn ema(name: &str) -> String {
    format!(
        r#"<EplanPxfRoot Name="{name}" Type="WindowMacro"><MacroVariant MacroFuncType="1" VariantId="0" ReferencePoint="0/0/0">
        <ESymLib ID="0" Name="SPECIAL"/><O4><O26>
        <O17 A1261="0" A1262="13" A1263="0" A1381="300" A1382="1" A1383="4" A185="1" A186="U1+"><S61x183 A1061="1"/><P11 P20405="INT" P20407="AI Standard Channel 1.Value"/></O17>
        </O26></O4></MacroVariant></EplanPxfRoot>"#
    )
}

/// A folder with an EPLAN parts XML of several parts, each with its macro (two share
/// one): `known` (order number, manufacturer) is a part of a shipped catalog under
/// another number, one number is listed twice.
fn article(dir: &std::path::Path, known: (&str, &str)) -> std::path::PathBuf {
    for name in ["a", "b", "c"] {
        std::fs::write(dir.join(format!("{name}.ema")), ema(name)).unwrap();
    }
    std::fs::write(dir.join("a.png"), b"PNG").unwrap();
    let part = |number: &str, (order, maker): (&str, &str), macro_file: &str, extra: &str| {
        format!(r#"<part P_ARTICLE_PARTNR="{number}" P_ARTICLE_ORDERNR="{order}" P_ARTICLE_MANUFACTURER="{maker}" P_ARTICLE_DESCR1="en_US@{number};" P_ARTICLE_GROUPSYMBOLMACRO="$(MD_MACROS)\{macro_file}" {extra}/>"#)
    };
    let xml = [
        part("NEW.A", ("ORDER-A1", "ACME"), "a.ema", r#"P_ARTICLE_PICTUREFILE="$(MD_IMG)\a.png""#),
        part("NEW.K1", known, "b.ema", ""),
        part("NEW.B", ("ORDER-B1", "ACME"), "b.ema", ""),
        part("NEW.C", ("ORDER-C1", "ACME"), "c.ema", ""),
        part("NEW.A", ("ORDER-A1", "ACME"), "a.ema", r#"P_ARTICLE_NOTE="en_US@Twice;""#),
    ]
    .concat();
    let file = std::path::absolute(dir.join("Article_Data.xml")).unwrap();
    std::fs::write(&file, format!(r#"<?xml version="1.0" encoding="utf-8"?><EplanPxfRoot><partsmanagement>{xml}</partsmanagement></EplanPxfRoot>"#)).unwrap();
    file
}

#[test]
fn an_article_is_imported_in_pieces_as_it_was_at_once() {
    let shipped: Vec<Part> = openecraft_parts::bundled::all().unwrap().into_iter().flat_map(|b| b.parts).collect();
    let known = shipped.iter().find(|p| p.order_number.chars().filter(char::is_ascii_alphanumeric).count() >= 6 && !p.manufacturer.is_empty()).unwrap();
    // The server has the shipped part with a file of its own.
    let on_server = Part { note: "On the server".into(), ..known.clone() };
    let dir = temp_dir("parts-article");
    let file = article(&dir, (&known.order_number, &known.manufacturer));
    let content = std::fs::read(&file).unwrap();
    let import = |piece: usize| {
        let srv = server();
        srv.parts.borrow_mut().push(on_server.clone());
        let mut s = session_with(&srv);
        let r = import_article(&mut s, openecraft_edz::folder::Article::new(&file, &content).unwrap(), piece).unwrap();
        let all = srv.files.borrow();
        let mut files: Vec<(String, String, Vec<u8>)> = srv
            .parts
            .borrow()
            .iter()
            .flat_map(|p| p.attachments.iter().map(|a| (p.number.clone(), a.name.clone(), all.iter().find(|f| f.0 == a.id).unwrap().2.clone())))
            .collect();
        files.sort();
        let parts: Vec<Part> = srv.parts.borrow().iter().map(|p| Part { attachments: Vec::new(), ..p.clone() }).collect();
        (r, parts, files)
    };
    let (whole, parts, files) = import(usize::MAX);
    assert_eq!(whole["renamed"], json!([{ "imported": "NEW.K1", "number": known.number }]));
    let k = parts.iter().find(|p| p.number == known.number).unwrap();
    assert_eq!(k.note, "On the server");
    assert!(!k.eplan_variants.is_empty(), "the macros are decoded");
    assert!(files.iter().any(|f| f.1 == "a.png") && files.iter().any(|f| f.0 == known.number && f.1 == "b.ema"));
    // As the parts read at once were merged before.
    let edz = openecraft_edz::folder::read_file(&file, &content).unwrap();
    let merged = openecraft_parts::merge::merge_imported(edz.parts, std::iter::once(&on_server).chain(&shipped));
    assert_eq!(whole["imported"], merged.parts.len());
    for expected in &merged.parts {
        assert_eq!(parts.iter().find(|p| p.number == expected.number), Some(expected), "{}", expected.number);
    }
    // One piece for every part: the same parts and files.
    let (pieces, in_pieces, pieces_files) = import(0);
    assert_eq!((&pieces["imported"], &pieces["merged"], &pieces["renamed"]), (&whole["imported"], &whole["merged"], &whole["renamed"]));
    assert_eq!(in_pieces, parts);
    assert_eq!(pieces_files, files);
}

#[test]
fn a_catalog_of_many_small_parts_is_imported_with_few_requests() {
    // A family of parts sharing one macro, as vendor catalogs list them.
    let dir = temp_dir("parts-family");
    // 100 kB: the macros of the family come to more than a piece of the parts.
    std::fs::write(dir.join("family.ema"), ema("family") + &format!("<!--{}-->", "x".repeat(100_000))).unwrap();
    let xml: String = (0..300)
        .map(|i| format!(r#"<part P_ARTICLE_PARTNR="FAM.{i:03}" P_ARTICLE_ORDERNR="FAMILY-{i:03}" P_ARTICLE_MANUFACTURER="ACME" P_ARTICLE_GROUPSYMBOLMACRO="$(MD_MACROS)\family.ema"/>"#))
        .collect();
    let file = std::path::absolute(dir.join("Article_Data.xml")).unwrap();
    std::fs::write(&file, format!(r#"<?xml version="1.0" encoding="utf-8"?><EplanPxfRoot><partsmanagement>{xml}</partsmanagement></EplanPxfRoot>"#)).unwrap();
    let srv = server();
    let mut s = session_with(&srv);
    let article = openecraft_edz::folder::Article::new(&file, &std::fs::read(&file).unwrap()).unwrap();
    let r = import_article(&mut s, article, PIECE).unwrap();
    assert_eq!(r["imported"], 300);
    let requests = srv.requests.borrow();
    let count = |what: &str| requests.iter().filter(|r| r.contains(what)).count();
    // One search for the server's copies, one upload of the parts, a file for each part.
    assert_eq!((count("POST /search"), count("POST /import"), count("GET /parts")), (1, 1, 0), "{requests:?}");
    assert_eq!(count("/attachments"), 300);
    assert_eq!(requests.len(), 302);
}
