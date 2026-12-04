use super::*;
use crate::{Args, Origin, Plugins};
use openecraft_core::sample::demo_project;
use serde_json::Map;

#[test]
fn a_title_block_taller_than_its_frame_keeps_is_reported_once() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = openecraft_core::model::Project::default();
    let warned = |p: &Plugins, prj: &openecraft_core::model::Project| p.check(prj, &Analysis::build(prj)).into_iter().filter(|i| i.message().contains("keeps")).count();
    assert_eq!(warned(&p, &prj), 0);
    let run = |prj: &mut openecraft_core::model::Project, name: &str, args: serde_json::Value| p.run(p.command(name).unwrap(), prj, args.as_object().unwrap());
    run(&mut prj, "set_frame", serde_json::json!({ "name": "Low", "title_height": 16.0 })).unwrap();
    run(&mut prj, "set_default_frame", serde_json::json!({ "name": "Low" })).unwrap();
    prj.pages.push(openecraft_core::model::Page { id: 99, name: "2".into(), ..Default::default() });
    // The standard title block is 32 mm high: one message for both pages.
    let issues: Vec<String> = p.check(&prj, &Analysis::build(&prj)).into_iter().map(|i| i.message()).filter(|m| m.contains("keeps")).collect();
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert!(issues[0].contains("32 mm") && issues[0].contains("16 mm"));
    let list = run(&mut prj, "list_title_blocks", serde_json::json!({})).unwrap();
    assert_eq!(list["frame_title_heights"]["Low"].as_f64(), Some(16.0));
    assert_eq!(list["title_blocks"].as_array().unwrap().iter().find(|t| t["name"] == "Standard").unwrap()["height"].as_f64(), Some(32.0));
    // A one-row title block that fits the 16 mm is not reported.
    let row = serde_json::json!({ "items": [{ "type": "Line", "a": { "x": 0.0, "y": 16.0 }, "b": { "x": 400.0, "y": 16.0 }, "width": 0.35 }] });
    run(&mut prj, "set_title_block", serde_json::json!({ "name": "One row", "items": row })).unwrap();
    run(&mut prj, "set_frame", serde_json::json!({ "name": "Low", "title_block": "One row" })).unwrap();
    assert_eq!(warned(&p, &prj), 0);
}

#[test]
fn title_blocks_are_listed_created_chosen_and_deleted() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = demo_project();
    let pages = prj.pages.len() as u64;
    let mut run = |name: &str, args: serde_json::Value| p.run(p.command(name).unwrap(), &mut prj, args.as_object().unwrap());
    let list = run("list_title_blocks", serde_json::json!({})).unwrap();
    assert_eq!(list["default"], "Standard");
    assert!(list["placeholders"].as_array().unwrap().iter().any(|v| v["placeholder"] == "{page.next}"));
    let standard = &list["title_blocks"][0];
    assert_eq!((standard["name"].as_str(), standard["builtin"].as_bool()), (Some("Standard"), Some(true)));

    assert!(run("set_title_block", serde_json::json!({ "name": "Compact", "items": { "items": [] } })).unwrap_err().contains("built-in"));
    assert!(run("set_title_block", serde_json::json!({ "name": "Mine", "based_on": "Nothing" })).unwrap_err().contains("No title block"));
    let items = serde_json::json!([
        { "type": "Text", "pos": { "x": 5.0, "y": 5.0 }, "text": "{project}", "size": 3.0, "anchor": "Left", "bold": true, "angle": 90.0 },
        { "type": "Image", "a": { "x": 300.0, "y": 2.0 }, "b": { "x": 390.0, "y": 28.0 } },
    ]);
    let t = run("set_title_block", serde_json::json!({ "name": "Mine", "items": { "items": items } })).unwrap();
    assert_eq!((t["builtin"].as_bool(), t["items"][1]["type"].as_str(), t["pages"].as_u64()), (Some(false), Some("Image"), Some(0)));
    assert!(run("set_title_block", serde_json::json!({ "name": "Mine", "items": { "items": [{ "type": "Circle" }] } })).unwrap_err().contains("Invalid"));
    // A copy of a built-in one keeps its elements.
    let copy = run("set_title_block", serde_json::json!({ "name": "Copy", "based_on": "Compact" })).unwrap();
    assert!(copy["items"].as_array().unwrap().len() > 5);

    run("set_page", serde_json::json!({ "page": "2", "title_block": "Copy" })).unwrap();
    assert!(run("set_page", serde_json::json!({ "page": "2", "title_block": "Nothing" })).unwrap_err().contains("No title block"));
    let d = run("set_default_title_block", serde_json::json!({ "name": "Mine" })).unwrap();
    assert_eq!(d["pages"].as_u64(), Some(pages - 1));
    let d = run("delete_title_block", serde_json::json!({ "name": "Copy" })).unwrap();
    assert_eq!(d["pages"], 1);
    assert!(run("delete_title_block", serde_json::json!({ "name": "Standard" })).is_err());
    run("set_default_title_block", serde_json::json!({ "name": "Standard" })).unwrap();
    assert_eq!(run("list_title_blocks", serde_json::json!({})).unwrap()["default"], "Standard");
    assert!(prj.forms.default_title_block.is_empty());
    assert!(prj.pages.iter().all(|pg| pg.title_block.is_empty()));
    assert!(matches!(&prj.forms.title_blocks[0].items[0], openecraft_core::forms::FormItem::Text { bold: true, angle: 90.0, .. }));
}

#[test]
fn the_cover_logo_is_placed_by_command() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = demo_project();
    let mut run = |args: serde_json::Value| p.run(p.command("set_cover_logo").unwrap(), &mut prj, args.as_object().unwrap());
    let auto = run(serde_json::json!({})).unwrap();
    assert_eq!((auto["automatic"].as_bool(), auto["width"].as_f64()), (Some(true), Some(120.0)));
    let own = run(serde_json::json!({ "x": 20.0, "height": 30.0 })).unwrap();
    assert_eq!((own["automatic"].as_bool(), own["x"].as_f64(), own["y"].clone(), own["width"].as_f64(), own["height"].as_f64()), (Some(false), Some(20.0), auto["y"].clone(), Some(120.0), Some(30.0)));
    assert!(run(serde_json::json!({ "width": 0.0 })).is_err());
    assert_eq!(run(serde_json::json!({ "automatic": true })).unwrap()["automatic"], true);
    assert!(prj.info.cover_logo.is_none());
}

#[test]
fn stamp_and_title_blocks_by_page_type_and_frame() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = demo_project();
    let mut run = |name: &str, args: serde_json::Value| p.run(p.command(name).unwrap(), &mut prj, args.as_object().unwrap());
    let s = run("set_stamp", serde_json::json!({})).unwrap();
    assert_eq!((s["draft"].as_str(), s["shown"].is_null()), (Some(""), true));
    let s = run("set_stamp", serde_json::json!({ "draft": "DRAFT", "released": "AS BUILT", "angle": 45.0, "color": "#FF8000" })).unwrap();
    assert_eq!((s["shown"].as_str(), s["angle"].as_f64(), s["color"].as_str()), (Some("DRAFT"), Some(45.0), Some("#FF8000")));
    assert!(run("set_stamp", serde_json::json!({ "color": "orange" })).unwrap_err().contains("#RRGGBB"));

    let t = run("set_default_title_block", serde_json::json!({ "name": "Compact", "page_type": "Report" })).unwrap();
    assert_eq!(t["page_type"], "report");
    assert!(run("set_default_title_block", serde_json::json!({ "name": "Compact", "page_type": "plan" })).unwrap_err().contains("Unknown page type"));
    assert_eq!(run("list_title_blocks", serde_json::json!({})).unwrap()["page_types"]["report"], "Compact");
    let f = run("set_frame", serde_json::json!({ "name": "Portrait", "based_on": "A4 portrait", "title_block": "None" })).unwrap();
    assert_eq!((f["title_block"].as_str(), f["title_height"].as_f64()), (Some("None"), Some(32.0)));
    assert!(run("set_frame", serde_json::json!({ "name": "Portrait", "title_block": "Nothing" })).unwrap_err().contains("No title block"));
    let low = run("set_frame", serde_json::json!({ "name": "Low", "title_height": 16.0 })).unwrap();
    assert_eq!(low["title_height"].as_f64(), Some(16.0));
    assert!(run("set_frame", serde_json::json!({ "name": "Low", "title_height": 120.0 })).is_err());
    run("set_page", serde_json::json!({ "page": "2", "frame": "Portrait" })).unwrap();
    let removed = run("set_default_title_block", serde_json::json!({ "name": "", "page_type": "report" })).unwrap();
    assert_eq!(removed["removed"], true);
    assert!(prj.forms.page_type_title_blocks.is_empty());
    let page = prj.pages.iter().position(|pg| pg.name == "2").unwrap();
    assert_eq!(openecraft_core::forms::title_block_name(&prj, page), "None");
    assert_eq!(prj.forms.stamp.color, [255, 128, 0]);
}

#[test]
fn a_page_gets_a_drawing_scale() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = demo_project();
    let mut run = |name: &str, args: serde_json::Value| p.run(p.command(name).unwrap(), &mut prj, args.as_object().unwrap());
    assert_eq!(run("set_page", serde_json::json!({ "page": "2", "scale": 50.0 })).unwrap()["scale"], 50.0);
    assert!(run("set_page", serde_json::json!({ "page": "2", "scale": 0.0 })).is_err());
    assert_eq!(run("get_page", serde_json::json!({ "page": "2" })).unwrap()["scale"], 50.0);
    let page = prj.pages.iter().find(|pg| pg.name == "2").unwrap();
    assert_eq!(openecraft_core::graphics::scale_text(page.scale), "1 : 50");
}

#[test]
fn registered_frame_commands_round_trip_artwork_and_can_restore_generated_frames() {
    let plugins=Plugins::new(Vec::<String>::new());let mut project=Project::default();
    let artwork=serde_json::json!([{"Text":{"pos":{"x":10,"y":20},"text":"Company","size":3,"anchor":"Left"}}]);
    let args=serde_json::json!({"name":"Authored","artwork":{"items":artwork}});
    plugins.run(plugins.command("set_frame").unwrap(),&mut project,args.as_object().unwrap()).unwrap();
    let result=plugins.run(plugins.command("list_frames").unwrap(),&mut project,&Map::new()).unwrap();
    assert_eq!(result["frames"][0]["artwork"][0]["Text"]["text"],"Company");
    let reopened:Project=serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();
    assert_eq!(reopened.forms.frames[0].artwork,project.forms.frames[0].artwork);
    let args=serde_json::json!({"name":"Authored","artwork":{"items":[]}});
    plugins.run(plugins.command("set_frame").unwrap(),&mut project,args.as_object().unwrap()).unwrap();
    assert!(project.forms.frames[0].artwork.is_empty());
}

#[test]
fn registered_cable_rename_keeps_explicit_marker_and_shared_device_separate() {
    use openecraft_core::model::{Cable,ConnDef,SymbolInst};
    let p=Plugins::new(Vec::<String>::new());let mut prj=Project::default();
    prj.cables.push(Cable {id:10,tag:"-Shared".into(),..Default::default()});
    prj.pages[0].symbols=vec![SymbolInst {id:11,sym:"coil".into(),tag:"-Shared".into(),..Default::default()},
                            SymbolInst {id:12,sym:"coil".into(),tag:"-Shared".into(),..Default::default()}];
    prj.pages[0].conn_defs.push(ConnDef {id:13,cable:"-Shared".into(),core:"BN".into(),..Default::default()});
    for (command,args) in [("set_properties",serde_json::json!({"object":"function:11","values":{"function.cable":"-Shared"}})),
        ("table_set",serde_json::json!({"table":"cables","key":"10","column":"Cable","value":"-W20"}))] {
        p.run(p.command(command).unwrap(),&mut prj,args.as_object().unwrap()).unwrap();
    }
    assert_eq!(prj.pages[0].symbols[0].tag,"-W20");assert_eq!(prj.pages[0].symbols[0].values["function.cable"],"-W20");
    assert_eq!(prj.pages[0].symbols[1].tag,"-Shared");assert_eq!(prj.pages[0].conn_defs[0].cable,"-W20");
    let reopened:Project=serde_json::from_str(&serde_json::to_string(&prj).unwrap()).unwrap();
    assert_eq!(reopened.pages[0].symbols[0].values["function.cable"],"-W20");
    prj.cables.push(Cable {id:20,tag:"-W2".into(),..Default::default()});let before=prj.clone();
    for value in ["","-W2","without-prefix"] {
        let args=serde_json::json!({"table":"cables","key":"10","column":"Cable","value":value});
        assert!(p.run(p.command("table_set").unwrap(),&mut prj,args.as_object().unwrap()).is_err());assert_eq!(prj,before);
    }
}

#[test]
fn statistics_counts_the_demo_project() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = demo_project();
    let out = p.run(p.command("project_statistics").unwrap(), &mut prj, &Map::new()).unwrap();
    assert_eq!(out["pages"], prj.pages.len());
    assert_eq!(out["errors"], 0);
    let table = (p.report("project_statistics").unwrap().run)(&prj, &Analysis::checked(&prj)).unwrap();
    assert_eq!(table.rows.len(), 8);
    let tags = (p.exporter("device_tags").unwrap().run)(&prj, &Analysis::build(&prj), &Args(&Map::new())).unwrap().text().unwrap();
    assert_eq!(tags.lines().count(), openecraft_core::structure::device_tags(&prj).len());
    assert!(p.exporter("pdf").is_some() && p.exporter("dwg").is_some_and(|e| e.binary), "built-in exports are offered");
    assert!(p.list().iter().any(|l| l.info.id == "statistics" && l.origin == Origin::BuiltIn));
}

#[test]
fn project_checks_are_a_built_in_plugin() {
    let p = Plugins::new(Vec::<String>::new());
    let prj = demo_project();
    let an = Analysis::build(&prj);
    assert!(an.issues.is_empty(), "build leaves the issues to the checks");
    let names: Vec<&str> = p.checks().map(|c| c.name.as_str()).collect();
    assert!(names.contains(&"devices") && names.contains(&"panel_layout"), "{names:?}");
    let issues = p.check(&prj, &an);
    assert!(issues.len() >= Analysis::checked(&prj).issues.len());
    assert!(p.list().iter().any(|l| l.info.id == "project_checks"));
}

#[test]
fn macro_boxes_are_listed() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = demo_project();
    assert_eq!(p.run(p.command("list_macro_boxes").unwrap(), &mut prj, &Map::new()).unwrap(), serde_json::json!([]));
    let sel: std::collections::BTreeSet<u64> = [prj.pages[1].symbols[0].id].into();
    let m = openecraft_core::macros::from_selection(&prj.pages[1], &sel, "One");
    let values = [("NAME".to_string(), "X".to_string())].into();
    openecraft_core::macro_boxes::place(&mut prj, 1, &m, &values, openecraft_core::geom::p(200.0, 150.0));
    let list = p.run(p.command("list_macro_boxes").unwrap(), &mut prj, &Map::new()).unwrap();
    assert_eq!(list[0]["macro"], "One");
    assert_eq!(list[0]["items"], 1);
    assert_eq!(list[0]["values"]["NAME"], "X");
}

#[test]
fn a_failed_command_changes_nothing_and_old_parameter_names_work() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = demo_project();
    let before = prj.clone();
    // set_potential checks the cross-section after creating the definition.
    let args = serde_json::json!({ "name": "+99V", "cross_section": "thick" });
    assert!(p.run(p.command("set_potential").unwrap(), &mut prj, args.as_object().unwrap()).is_err());
    assert_eq!(prj, before);
    // rename_device: tag / new_tag, also old / new.
    let args = serde_json::json!({ "old": "-S4", "new": "-S9" });
    assert_eq!(p.run(p.command("rename_device").unwrap(), &mut prj, args.as_object().unwrap()).unwrap()["new"], "-S9");
    let args = serde_json::json!({ "tag": "-S9", "new_tag": "-S4" });
    assert_eq!(p.run(p.command("rename_device").unwrap(), &mut prj, args.as_object().unwrap()).unwrap()["new"], "-S4");
    assert_eq!(renamed_param("replace_text", "with"), Some("replace"));
    assert_eq!(renamed_param("replace_text", "kinds"), None);
}

#[test]
fn accessories_are_listed_and_added() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = demo_project();
    let mut run = |name: &str, args: serde_json::Value| p.run(p.command(name).unwrap(), &mut prj, args.as_object().unwrap());
    // The Hager signal contact fits two RCCBs of the bundled catalog.
    let cz = run("list_accessories", serde_json::json!({ "part": "HAG.CZ001" })).unwrap();
    assert_eq!((cz["accessory"].as_bool(), cz["mount"].as_str()), (Some(true), Some("left")));
    assert!(cz["fits"].as_array().unwrap().iter().any(|f| f["number"] == "HAG.CCA216D"));
    let cda = run("list_accessories", serde_json::json!({ "part": "HAG.CDA440D" })).unwrap();
    assert_eq!(cda["accessories"][0]["number"], "HAG.CZ001");
    // The contactor -K1 of the demo takes the auxiliary contact block it does not have yet.
    let k1 = run("list_accessories", serde_json::json!({ "tag": "-K1" })).unwrap();
    assert!(k1["accessories"].as_array().unwrap().iter().any(|a| a["accessory"]["number"] == "GEN.AUX-1NO1NC" && a["fits"] == "GEN.CT-9A-24DC"), "{k1}");
    let added = run("add_accessory", serde_json::json!({ "tag": "-K1", "part": "GEN.AUX-1NO1NC" })).unwrap();
    assert_eq!(added["fits"], "GEN.CT-9A-24DC");
    assert!(run("add_accessory", serde_json::json!({ "tag": "-K1", "part": "HAG.CZ001" })).unwrap_err().contains("fits none"));
    assert!(run("list_accessories", serde_json::json!({})).is_err());
    let devices = run("list_devices", serde_json::json!({})).unwrap();
    let k1 = devices.as_array().unwrap().iter().find(|d| d["tag"] == "-K1").unwrap();
    assert!(k1["parts"].as_array().unwrap().iter().any(|r| r["number"] == "GEN.AUX-1NO1NC" && r["accessory_of"] == "GEN.CT-9A-24DC"), "{k1}");
}

#[test]
fn values_out_of_range_are_refused_not_corrected() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = demo_project();
    let mut run = |name: &str, args: serde_json::Value| p.run(p.command(name).unwrap(), &mut prj, args.as_object().unwrap());
    assert_eq!(run("set_frame", serde_json::json!({ "name": "Tiny", "columns": 0 })).unwrap_err(), "columns must be between 1 and 60");
    assert_eq!(run("set_wire_numbering", serde_json::json!({ "start": -5 })).unwrap_err(), "start must not be negative");
    assert_eq!(run("set_wire_numbering", serde_json::json!({ "step": 0 })).unwrap_err(), "step must be at least 1");
    assert!(run("set_wire_numbering", serde_json::json!({ "format": "{bogus}" })).unwrap_err().starts_with("Unknown placeholder {bogus}"));
    assert!(run("set_wire_numbering", serde_json::json!({ "format": "{page}.{n}" })).is_ok());
    assert!(run("renumber_devices", serde_json::json!({ "format": "{letter}{x}" })).is_err());
    assert!(run("renumber_pages", serde_json::json!({ "start": -5 })).is_err());
    assert!(run("renumber_pages", serde_json::json!({ "step": 0 })).is_err());
    assert!(run("set_terminal", serde_json::json!({ "strip": "-X1", "terminal": "1", "level": 99 })).is_err());
    assert!(run("add_enclosure", serde_json::json!({ "name": "+CAB9", "width": -5 })).is_err());
    assert!(run("add_room", serde_json::json!({ "name": "+R1", "width": 0 })).is_err());
    let room = run("add_room", serde_json::json!({ "name": "+R1", "width": 5000, "depth": 4000 })).unwrap();
    assert_eq!(room["name"], "+R1");
    assert_eq!(run("add_room", serde_json::json!({ "name": "+R1" })).unwrap_err(), "Room +R1 exists already");
    // A cabinet is placed in its room or not at all.
    let err = run("place_in_room", serde_json::json!({ "enclosure": "+CAB1", "room": "+R1", "x": 100000, "z": 0 })).unwrap_err();
    assert_eq!(err, "+CAB1 would stand outside the room +R1");
    assert!(run("place_in_room", serde_json::json!({ "enclosure": "+CAB1", "room": "+R1", "x": 100, "z": 100 })).is_ok());
}

#[test]
fn names_codes_and_identifiers_are_checked() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = openecraft_core::sample::example("pump_station").unwrap();
    let mut run = |name: &str, args: serde_json::Value| p.run(p.command(name).unwrap(), &mut prj, args.as_object().unwrap());
    // Structure identifiers keep no blanks; renaming needs an identifier that exists.
    assert!(run("set_page", serde_json::json!({ "page": "2.1", "location": "has space" })).unwrap_err().contains("must not contain blanks"));
    assert!(run("define_structure", serde_json::json!({ "aspect": "location", "id": "BAD ID" })).is_err());
    assert_eq!(run("rename_structure", serde_json::json!({ "aspect": "location", "id": "NOSUCH", "new_id": "X" })).unwrap_err(), "No identifier +NOSUCH in the project");
    assert!(run("rename_structure", serde_json::json!({ "aspect": "location", "id": "CAB1", "new_id": "FLD" })).unwrap_err().contains("pass merge"));
    assert!(run("rename_structure", serde_json::json!({ "aspect": "location", "id": "CAB1", "new_id": "FLD", "merge": true })).is_ok());
    // Page names lose their blanks at the ends.
    assert_eq!(run("set_page", serde_json::json!({ "page": "2.1", "name": " 20 " })).unwrap()["name"], "20");
    // Check settings take what `check` and `list_checks` show.
    assert!(run("set_check", serde_json::json!({ "name": "devices", "enabled": false })).unwrap().get("note").is_none());
    assert!(run("set_check", serde_json::json!({ "name": "my_plugin_check", "enabled": false })).unwrap()["note"].is_string());
    assert!(run("set_check", serde_json::json!({ "name": "Not A Check", "enabled": false })).is_err());
    assert!(run("set_message_level", serde_json::json!({ "code": "bogus code", "level": "error" })).is_err());
    assert!(run("set_message_level", serde_json::json!({ "code": "devices.d5601b", "level": "error" })).is_ok());
    assert!(run("accept_message", serde_json::json!({ "fingerprint": "nosuch" })).is_err());
    assert!(run("accept_message", serde_json::json!({ "fingerprint": "devices.d5601b:45b990c0:2" })).is_ok());
    // Sections are numbered with letters and digits.
    for number in ["-1", "0", "a b"] {
        assert!(run("add_section", serde_json::json!({ "number": number })).is_err(), "{number}");
    }
    assert_eq!(run("add_section", serde_json::json!({ "number": "9" })).unwrap()["number"], "9");
    // Languages of ISO 639-1, the targets separated by commas or blanks.
    assert!(run("set_project_languages", serde_json::json!({ "source": "xx" })).is_err());
    let langs = run("set_project_languages", serde_json::json!({ "source": "en", "targets": "de, fr" })).unwrap();
    assert_eq!(langs["targets"].as_array().unwrap().len(), 2);
    // Potentials have known colours; conditions of rules are checked.
    assert!(run("set_potential", serde_json::json!({ "name": "L1", "color": "notacolor" })).is_err());
    assert_eq!(run("set_potential", serde_json::json!({ "name": "L1", "new_name": "L9" })).unwrap()["name"], "L9");
    run("set_option", serde_json::json!({ "name": "Opt", "choices": "a,b", "value": "a" })).unwrap();
    assert!(run("add_rule", serde_json::json!({ "macro": "M", "condition": "Opt == a" })).unwrap_err().contains("needs OPTION=value"));
    assert!(run("add_rule", serde_json::json!({ "macro": "M", "condition": "Nope=a" })).is_err());
    assert!(run("add_rule", serde_json::json!({ "macro": "M", "condition": "Opt=a" })).is_ok());
}

#[test]
fn structure_boxes_give_their_devices_a_structure() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = openecraft_core::model::Project::default();
    prj.pages[0].function = "SYS".into();
    prj.pages[0].location = "CAB1".into();
    let mut run = |name: &str, args: serde_json::Value| p.run(p.command(name).unwrap(), &mut prj, args.as_object().unwrap());
    let coil = run("place_symbol", serde_json::json!({ "page": "1", "symbol": "coil", "x": 100, "y": 100 })).unwrap();
    assert_eq!(coil["tag"], "=SYS+CAB1-K1");
    let b = run("add_structure_box", serde_json::json!({ "page": "1", "x1": 160, "y1": 160, "x2": 80, "y2": 80, "location": "+FIELD", "description": "Field" })).unwrap();
    assert_eq!((b["identifiers"].as_str(), b["structure"].as_str()), (Some("+FIELD"), Some("=SYS+FIELD")));
    assert_eq!(b["from"], serde_json::json!([80.0, 80.0]));
    assert_eq!(b["devices"], serde_json::json!(["=SYS+FIELD-K1"]));
    // A new function in the box takes its structure.
    let other = run("place_symbol", serde_json::json!({ "page": "1", "symbol": "pb_no", "x": 120, "y": 120 })).unwrap();
    assert_eq!(other["tag"], "=SYS+FIELD-S1");
    // Made smaller: the device left outside goes back to the page structure.
    let id = b["id"].clone();
    let b = run("update_structure_box", serde_json::json!({ "page": "1", "id": id, "x2": 110, "y2": 110, "label": "bottom_right", "line": "solid" })).unwrap();
    assert_eq!(b["devices"], serde_json::json!(["=SYS+FIELD-K1"]));
    assert_eq!((b["label"].as_str(), b["line"].as_str()), (Some("bottom_right"), Some("solid")));
    assert_eq!(run("list_structure_boxes", serde_json::json!({})).unwrap().as_array().unwrap().len(), 1);
    assert!(run("add_structure_box", serde_json::json!({ "page": "1", "x1": 10, "y1": 10, "x2": 10, "y2": 50 })).unwrap_err().contains("width and a height"));
    assert!(run("update_structure_box", serde_json::json!({ "page": "1", "id": 999 })).is_err());
    assert!(run("update_structure_box", serde_json::json!({ "page": "1", "id": id, "label": "middle" })).is_err());
    assert!(run("update_structure_box", serde_json::json!({ "page": "1", "id": id, "location": "A B" })).is_err());
    let mut tags = prj.all_tags();
    tags.sort();
    assert_eq!(tags, vec!["=SYS+CAB1-S1".to_string(), "=SYS+FIELD-K1".to_string()]);
}

#[test]
fn commands_that_only_read_are_commands() {
    let p = Plugins::new(Vec::<String>::new());
    for name in READ {
        assert_eq!(p.command(name).map(|c| c.effect), Some(Effect::Read), "{name}");
    }
    assert_eq!(p.command("list_devices").map(|c| c.effect), Some(Effect::Read));
    for name in ["place_symbol", "delete_items", "panel_rules", "set_page"] {
        assert_eq!(p.command(name).map(|c| c.effect), Some(Effect::Change), "{name}");
    }
}

#[test]
fn commands_that_only_read_leave_the_project_as_it_is() {
    use crate::params::Kind;
    let p = Plugins::new(Vec::<String>::new());
    let demo = demo_project();
    let before = serde_json::to_value(&demo).unwrap();
    let mut ran = 0;
    for c in p.commands().filter(|c| c.effect == Effect::Read) {
        // Without arguments, and with a value for every parameter.
        let filled: Map<String, serde_json::Value> = c
            .params
            .iter()
            .map(|a| {
                let value = match a.kind {
                    Kind::Str => serde_json::json!("1"),
                    Kind::Int | Kind::Num => serde_json::json!(1),
                    Kind::Bool => serde_json::json!(true),
                    Kind::Ids => serde_json::json!([1]),
                    Kind::Points => serde_json::json!([[40, 40], [80, 80]]),
                    Kind::Object => serde_json::json!({}),
                };
                (a.name.to_string(), value)
            })
            .collect();
        for args in [Map::new(), filled] {
            let mut prj = demo.clone();
            if p.run(c, &mut prj, &args).is_ok() {
                ran += 1;
                assert!(serde_json::to_value(&prj).unwrap() == before, "{} changes the project", c.name);
            }
        }
    }
    assert!(ran > 60, "{ran}");
}

#[test]
fn projects_of_other_programs_are_imported() {
    let p = Plugins::new(Vec::<String>::new());
    assert!(p.list().iter().any(|l| l.info.id == "project_imports"));
    let epr = p.importer_for("Haus.epr").unwrap();
    assert_eq!(epr.name, "epr");
    // The smallest file of the program: a project chunk and its end.
    let name = b"Garage";
    let mut payload = vec![0u8; 152];
    payload[..name.len()].copy_from_slice(name);
    let mut file = b"EP16\x99PRJ".to_vec();
    file.extend(152u16.to_le_bytes());
    file.extend((!152u16).to_le_bytes());
    file.extend(&payload);
    file.extend(payload.iter().map(|b| *b as i32).sum::<i32>().to_le_bytes());
    file.extend(b"\x99END");
    let none = serde_json::Map::new();
    let got = (epr.run)(&file, &crate::Args(&none)).unwrap();
    assert_eq!((got.project.info.name.as_str(), got.project.pages.len()), ("Garage", 1));
    assert!(got.left_out.is_empty(), "{:?}", got.left_out);
    assert!((epr.run)(b"{}", &crate::Args(&none)).is_err());
}

#[test]
fn report_pages_show_groups_columns_tags_and_continue() {
    let p = Plugins::new(Vec::<String>::new());
    let mut prj = demo_project();
    let run = |prj: &mut openecraft_core::model::Project, name: &str, args: serde_json::Value| p.run(p.command(name).unwrap(), prj, args.as_object().unwrap());
    let at = prj.pages.len();
    openecraft_core::ops::add_page(&mut prj, openecraft_core::model::PageKind::Report(openecraft_core::model::ReportKind::TerminalDiagram.into()), at);
    prj.pages[at].name = "K9".into();
    let v = run(&mut prj, "set_report_page", serde_json::json!({ "page": "K9", "groups": "-X1", "hidden_columns": "Location, Function text", "tag_parts": "product", "graphic": "table", "colors": true, "direct": true })).unwrap();
    assert_eq!(v["groups"], "-X1");
    assert_eq!((v["colors"].as_bool(), v["direct"].as_bool()), (Some(true), Some(true)));
    assert_eq!(v["hidden_columns"], serde_json::json!(["Location", "Function text"]));
    assert_eq!(v["tag_parts"], serde_json::json!(["product"]));
    assert_eq!(v["graphic"], false);
    // All or nothing: an unknown column changes nothing.
    assert!(run(&mut prj, "set_report_page", serde_json::json!({ "page": "K9", "groups": "-X2", "hidden_columns": "Nope" })).unwrap_err().contains("Nope"));
    let i = prj.pages.iter().position(|pg| pg.name == "K9").unwrap();
    assert_eq!(prj.pages[i].report.as_ref().unwrap().groups, "-X1");
    assert!(run(&mut prj, "set_report_page", serde_json::json!({ "page": "1", "tree": true })).unwrap_err().contains("no report page"));
    assert!(run(&mut prj, "set_report_page", serde_json::json!({ "page": "K9", "graphic": "maybe" })).is_err());
    let b = run(&mut prj, "continue_report_page", serde_json::json!({ "page": "K9" })).unwrap();
    assert_eq!((b["name"].as_str(), b["auto"].as_bool(), b["groups"].as_str()), (Some("K9"), Some(true), Some("-X1")));
    assert_eq!(b["pages"][0], "K9");
    let i = prj.pages.iter().position(|pg| pg.name == "K9").unwrap();
    assert_eq!(prj.pages[i].report.as_ref().unwrap().view.hidden.len(), 2, "the pages keep the view");
    // Every strip on pages of its own, and back; per_group needs a block page.
    let v = run(&mut prj, "set_report_page", serde_json::json!({ "page": "K9", "per_group": true, "follow": true })).unwrap();
    assert_eq!((v["per_group"].as_bool(), v["follow"].as_bool()), (Some(true), Some(true)));
    let v = run(&mut prj, "set_report_page", serde_json::json!({ "page": "K9", "per_group": false })).unwrap();
    assert_eq!(v["per_group"].as_bool(), Some(false));
    assert!(run(&mut prj, "set_report_page", serde_json::json!({ "page": "1", "per_group": true })).is_err());
    // The groups of a block page are the block's, kept by the next generate.
    run(&mut prj, "set_report_page", serde_json::json!({ "page": "K9", "groups": "-X2" })).unwrap();
    assert_eq!(prj.report_blocks.iter().find(|b| b.name == "K9").unwrap().groups, "-X2");
    openecraft_core::report_blocks::generate_all(&mut prj).unwrap();
    let i = prj.pages.iter().position(|pg| pg.name == "K9").unwrap();
    assert_eq!(prj.pages[i].report.as_ref().unwrap().groups, "-X2");
    // A report of a plugin: its columns are not known here, their names are kept.
    let at = prj.pages.len();
    openecraft_core::ops::add_page(&mut prj, openecraft_core::model::PageKind::Report(openecraft_core::model::ReportId::new("plugin_report")), at);
    prj.pages[at].name = "P1".into();
    let v = run(&mut prj, "set_report_page", serde_json::json!({ "page": "P1", "hidden_columns": "Weight" })).unwrap();
    assert_eq!(v["hidden_columns"], serde_json::json!(["Weight"]));
}
