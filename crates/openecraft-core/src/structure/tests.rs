use super::*;
use crate::model::{PageKind, Project};

fn page(function: &str, location: &str) -> Page {
    let mut p = Page::new(1, "3", "", PageKind::Schematic);
    p.function = function.into();
    p.location = location.into();
    p
}

#[test]
fn tags_are_split_into_aspects() {
    let dt = Dt::parse("=A1+CAB1-K1");
    assert_eq!((dt.function.as_str(), dt.location.as_str(), dt.name.as_str()), ("A1", "CAB1", "-K1"));
    assert_eq!(dt.tag(), "=A1+CAB1-K1");
    // Either order, missing aspects, plain names
    assert_eq!(Dt::parse("+CAB1=A1-K1").tag(), "=A1+CAB1-K1");
    assert_eq!(Dt::parse("+CAB1-X1"), Dt { location: "CAB1".into(), name: "-X1".into(), ..Default::default() });
    assert_eq!(Dt::parse("-K1"), Dt { name: "-K1".into(), ..Default::default() });
    assert_eq!(Dt::parse("K1").name, "K1");
    assert_eq!(Dt::parse("=A1.2").function, "A1.2");
    assert_eq!(Dt::parse("=A1").structure(), "=A1");
}

#[test]
fn page_structure_completes_and_shortens_tags() {
    let pg = page("A1", "CAB1");
    assert_eq!(page_full_name(&pg), "=A1+CAB1/3");
    assert_eq!(page_full_name(&page("", "")), "3");
    assert_eq!(complete(&pg, "-K1"), "=A1+CAB1-K1");
    assert_eq!(complete(&pg, "+FIELD-S1"), "=A1+FIELD-S1");
    assert_eq!(complete(&pg, "=B2+X-K1"), "=B2+X-K1");
    assert_eq!(relative(&pg, "=A1+CAB1-K1"), "-K1");
    assert_eq!(relative(&pg, "=A1+FIELD-S1"), "+FIELD-S1");
    assert_eq!(relative(&pg, "=B2+CAB1-K1"), "=B2-K1");
    // Without page structure nothing changes.
    let plain = page("", "");
    assert_eq!(complete(&plain, "-K1"), "-K1");
    assert_eq!(relative(&plain, "=A1-K1"), "=A1-K1");
}

#[test]
fn aspects_are_cleaned() {
    assert_eq!(clean_aspect(" =A1 "), "A1");
    assert_eq!(clean_aspect("+CAB 1"), "CAB1");
    assert_eq!(Dt { location: "CAB1".into(), ..Default::default() }.structure(), "+CAB1");
}

#[test]
fn installation_site_and_product_are_aspects() {
    let dt = Dt::parse("=A1++HALL1+CAB1-U1-K1");
    assert_eq!(
        (dt.function.as_str(), dt.installation.as_str(), dt.location.as_str(), dt.product.as_str(), dt.name.as_str()),
        ("A1", "HALL1", "CAB1", "U1", "-K1")
    );
    assert_eq!(dt.tag(), "=A1++HALL1+CAB1-U1-K1");
    assert_eq!(Dt::parse("+CAB1++HALL1-K1").tag(), "++HALL1+CAB1-K1");
    assert_eq!(Dt::parse("-U1-A2-K1").product, "U1-A2");
    assert_eq!(Dt::parse("++HALL1").structure(), "++HALL1");
    assert_eq!(Dt::parse_structure("=A1-U1-A2").product, "U1-A2");
    assert_eq!(Dt::parse_structure("+CAB1-U1").tag(), "+CAB1-U1");

    let mut pg = page("A1", "CAB1");
    pg.installation = "HALL1".into();
    pg.product = "U1".into();
    assert_eq!(page_full_name(&pg), "=A1++HALL1+CAB1-U1/3");
    assert_eq!(complete(&pg, "-K1"), "=A1++HALL1+CAB1-U1-K1");
    assert_eq!(complete(&pg, "-U2-K1"), "=A1++HALL1+CAB1-U2-K1");
    assert_eq!(relative(&pg, "=A1++HALL1+CAB1-U1-K1"), "-K1");
    assert_eq!(relative(&pg, "=A1++HALL2+CAB1-U1-K1"), "++HALL2-K1");
    assert_eq!(clean_aspect("-U1"), "U1");
    assert_eq!(Aspect::from_key("++"), Some(Aspect::Installation));
    assert_eq!(Aspect::from_key("Product"), Some(Aspect::Product));
}

fn project() -> Project {
    let mut prj = Project::default();
    prj.pages[0].function = "A1".into();
    prj.pages[0].location = "CAB1".into();
    let id = prj.new_id();
    prj.pages[0].symbols.push(crate::model::SymbolInst { id, sym: "coil".into(), tag: "=A1+CAB1-K1".into(), ..Default::default() });
    let id = prj.new_id();
    prj.pages[0].symbols.push(crate::model::SymbolInst { id, sym: "coil".into(), tag: "=A2+CAB1-K1".into(), ..Default::default() });
    let id = prj.new_id();
    prj.cables.push(crate::model::Cable { id, tag: "=A1+CAB1-W1".into(), ..Default::default() });
    let id = prj.new_id();
    prj.pages[0].wires.push(crate::model::Wire { id, cable: "=A1+CAB1-W1".into(), core: "BN".into(), ..Default::default() });
    prj
}

#[test]
fn overview_counts_defined_and_used_identifiers() {
    let mut prj = project();
    prj.structures.define(Aspect::Location, "+FIELD", "Field");
    let rows = overview(&prj);
    let row = |a: Aspect, id: &str| rows.iter().find(|r| r.aspect == a && r.id == id).cloned().unwrap();
    assert_eq!((row(Aspect::Function, "A1").pages, row(Aspect::Function, "A1").devices), (1, 2));
    assert_eq!(row(Aspect::Location, "CAB1").devices, 3);
    assert!(row(Aspect::Location, "FIELD").defined && !row(Aspect::Location, "CAB1").defined);
    assert_eq!(rows[0].aspect, Aspect::Function);

    // Undefined identifiers are only reported once the management is in use.
    assert_eq!(problems(&prj).len(), 3);
    assert!(problems(&prj)[0].contains("=A1"));
    assert_eq!(define_used(&mut prj), 3);
    assert!(problems(&prj).is_empty());
    assert_eq!(remove_unused(&mut prj), 1);
    assert!(prj.structures.entry(Aspect::Location, "FIELD").is_none());
    prj.structures.entries.clear();
    assert!(problems(&prj).is_empty());
}

#[test]
fn identifiers_are_renamed_in_the_whole_project() {
    let mut prj = project();
    prj.structures.define(Aspect::Function, "A1", "Pumps");
    prj.structures.set_work_area(WorkArea { name: "Pumps".into(), filter: Dt { function: "A1".into(), ..Default::default() } });
    assert_eq!(rename(&mut prj, Aspect::Function, "=A1", "P1"), Ok(3));
    assert_eq!(prj.pages[0].function, "P1");
    assert_eq!(prj.all_tags(), vec!["=A2+CAB1-K1".to_string(), "=P1+CAB1-K1".to_string()]);
    assert_eq!(prj.cables[0].tag, "=P1+CAB1-W1");
    assert_eq!(prj.pages[0].wires[0].cable, "=P1+CAB1-W1");
    assert_eq!(prj.structures.entry(Aspect::Function, "P1").unwrap().description, "Pumps");
    assert_eq!(prj.structures.work_areas[0].filter.function, "P1");
    // A tag that exists already stops the rename before anything changes.
    let before = prj.clone();
    assert!(rename(&mut prj, Aspect::Function, "A2", "P1").unwrap_err().contains("=P1+CAB1-K1"));
    assert_eq!(prj, before);
    assert!(rename(&mut prj, Aspect::Function, "A2", "").is_err());
}

#[test]
fn work_areas_filter_pages_and_devices() {
    assert!(matches("", "A1"));
    assert!(matches("A1", "A1") && matches("=A1", "A1.2") && matches("U1", "U1-A3"));
    assert!(!matches("A1", "A10") && !matches("A1", ""));
    assert!(matches("A*", "A10") && matches("*1", "CAB1") && matches("C*B*", "CAB1") && !matches("C*X", "CAB1"));
    let area = WorkArea { name: "Cabinet".into(), filter: Dt { location: "CAB1".into(), ..Default::default() } };
    assert!(area.shows_device("=A1+CAB1-K1") && !area.shows_device("=A1+FIELD-S1") && !area.shows_device("-K1"));
    let mut pg = page("A1", "FIELD");
    assert!(!area.shows_page(&pg));
    pg.kind = PageKind::Report(crate::model::ReportKind::DeviceList.into());
    assert!(area.shows_page(&pg));
}

#[test]
fn templates_set_aspects_and_add_identifiers() {
    let mut s = Structures::default();
    assert_eq!(s.page_aspects(), vec![Aspect::Function, Aspect::Location]);
    let t = template("Machine (example identifiers)").unwrap();
    assert_eq!(apply_template(&mut s, t), 7);
    assert_eq!(apply_template(&mut s, t), 0);
    assert_eq!(s.entry(Aspect::Location, "CAB1").unwrap().description, "Control cabinet");
    apply_template(&mut s, template("All aspects (with product)").unwrap());
    assert_eq!(s.page_aspects(), Aspect::ALL.to_vec());
    // User templates are files of the structure management.
    s.set_work_area(WorkArea { name: "Drives".into(), filter: Dt { function: "DRIVE".into(), ..Default::default() } });
    let file = Structures::from_json(&s.to_json()).unwrap();
    let mut other = Structures::default();
    other.define(Aspect::Location, "CAB1", "Main cabinet");
    assert_eq!(other.merge(&file), 6);
    assert_eq!(other.entry(Aspect::Location, "CAB1").unwrap().description, "Main cabinet");
    assert_eq!(other.work_areas.len(), 1);
    assert!(Structures::from_json("42").is_err());
}

#[test]
fn identifiers_keep_no_blanks_or_separators() {
    assert_eq!(check_identifier(Aspect::Location, " +CAB1 ").unwrap(), "CAB1");
    assert_eq!(check_identifier(Aspect::Function, "PUMP.2").unwrap(), "PUMP.2");
    assert_eq!(check_identifier(Aspect::Product, "U1-A2").unwrap(), "U1-A2");
    for bad in ["has space", "CAB1-X", "A=B", "A/B", "R&D", "A#1"] {
        assert!(check_identifier(Aspect::Location, bad).is_err(), "{bad}");
    }
    assert_eq!(check_identifier(Aspect::Location, "").unwrap(), "");
}

fn document() -> &'static PageAspectKind {
    page_aspect("document").unwrap()
}

/// A project with the pages `=F1+MC&EFS/1`, `=F1+MC&EFS/2` and `&EMA/3`.
fn documented() -> Project {
    let mut prj = Project::default();
    prj.pages.clear();
    for (i, (f, l, kind)) in [("F1", "MC", "EFS"), ("F1", "MC", "EFS"), ("", "", "EMA")].into_iter().enumerate() {
        let mut pg = Page::new(i as u64 + 1, &(i + 1).to_string(), "", PageKind::Schematic);
        (pg.function, pg.location) = (f.into(), l.into());
        pg.designation.insert("document".into(), kind.into());
        prj.pages.push(pg);
    }
    prj
}

#[test]
fn the_document_kind_is_part_of_the_page_designation_only() {
    let prj = documented();
    let pg = &prj.pages[0];
    assert_eq!((page_aspect("&"), page_aspect("Document")), (Some(document()), Some(document())));
    assert_eq!(page_structure(pg), "=F1+MC");
    assert_eq!(page_designation(pg), "=F1+MC&EFS");
    assert_eq!(page_full_name(pg), "=F1+MC&EFS/1");
    assert_eq!(page_full_name(&prj.pages[2]), "&EMA/3");
    // Devices placed on the page inherit the structure, not the document kind.
    assert_eq!(complete(pg, "-K1"), "=F1+MC-K1");
    assert_eq!(relative(pg, "=F1+MC-K1"), "-K1");
    // Pages are found by their full name, then by their number.
    assert_eq!((find_page(&prj, "&EMA/3"), find_page(&prj, "=F1+MC&EFS/2"), find_page(&prj, "2"), find_page(&prj, "&EFS/2")), (Ok(Some(2)), Ok(Some(1)), Ok(Some(1)), Ok(None)));
}

#[test]
fn designations_are_parsed_and_matched() {
    let prj = documented();
    let (dt, codes) = parse_designation("=F1+MC&EFS").unwrap();
    assert_eq!((dt.structure(), codes.get("document").map(String::as_str)), ("=F1+MC".to_string(), Some("EFS")));
    let (dt, codes) = parse_designation("&EMA").unwrap();
    assert!(dt.structure().is_empty());
    assert_eq!(codes["document"], "EMA");
    let pick = |s: &str| {
        let (dt, codes) = parse_designation(s).unwrap();
        (0..prj.pages.len()).filter(|&i| page_matches(&prj.pages[i], &dt, &codes)).collect::<Vec<_>>()
    };
    assert_eq!((pick("&EFS"), pick("=F1"), pick("&EMA"), pick("+MC&EMA")), (vec![0, 1], vec![0, 1], vec![2], vec![]));
    assert!(parse_designation("3").is_none() && parse_designation("&EFS/3").is_none());
}

#[test]
fn codes_keep_no_blanks_or_signs() {
    assert_eq!(check_code(document(), " &EFS ").unwrap(), "EFS");
    assert_eq!(check_code(document(), "").unwrap(), "");
    for bad in ["E FS", "E-F", "E+F", "E&F", "E/F", "E#F"] {
        assert!(check_code(document(), bad).is_err(), "{bad}");
    }
}

#[test]
fn codes_are_defined_in_the_order_of_the_pages() {
    let mut s = Structures::default();
    s.define_code("document", "EFS", "Circuit diagrams", None);
    s.define_code("document", "EMA", "Terminal diagrams", None);
    s.define_code("document", "EAA", "Cover", Some("EFS"));
    let order = |s: &Structures| s.page_aspect("document").unwrap().entries.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    assert_eq!(order(&s), ["EAA", "EFS", "EMA"]);
    assert!(s.move_code("document", "EMA", Some("EFS")));
    assert_eq!(order(&s), ["EAA", "EMA", "EFS"]);
    assert!(s.move_code("document", "EAA", None));
    assert_eq!(order(&s), ["EMA", "EFS", "EAA"]);
    assert_eq!((s.code_rank("document", "EFS"), s.code_rank("document", "XYZ")), (1, usize::MAX));
    s.define_code("document", "EFS", "Schematics", None);
    assert_eq!(s.code_description("document", "EFS"), "Schematics");
    assert!(s.remove_code("document", "EFS") && !s.remove_code("document", "EFS"));
    assert_eq!(s.aspect_keys(), ["function", "location", "document"]);
    // Page aspects of other versions are kept, in the order of a designation.
    s.page_aspects.insert(0, PageAspect { key: "future".into(), ..Default::default() });
    let file = Structures::from_json(&s.to_json()).unwrap();
    assert_eq!(file.page_aspects.len(), 2);
}

#[test]
fn templates_bring_code_lists() {
    let mut s = Structures::default();
    let t = template("Document kinds IEC 61355-1 (DCC, examples)").unwrap();
    assert_eq!(apply_template(&mut s, t), 5);
    assert_eq!(s.page_aspects(), vec![Aspect::Function, Aspect::Location], "the aspects stay");
    let p = s.page_aspect("document").unwrap();
    assert_eq!((p.scheme.as_str(), p.entries[0].id.as_str(), p.entries[2].description.as_str()), ("IEC 61355-1 (DCC)", "EAA", "Circuit diagrams"));
    // A user template carries the codes, the page tree and the numbering.
    s.page_tree = vec!["location".into(), "document".into()];
    s.page_numbers = PageNumbers::PerDesignation;
    let mut other = Structures::default();
    other.define_code("document", "EFS", "Schematics", None);
    assert_eq!(other.merge(&Structures::from_json(&s.to_json()).unwrap()), 4);
    assert_eq!(other.code_description("document", "EFS"), "Schematics");
    assert_eq!((other.page_tree.len(), other.page_numbers), (2, PageNumbers::PerDesignation));
    assert_eq!(other.page_aspect("document").unwrap().scheme, "IEC 61355-1 (DCC)");
}

#[test]
fn codes_are_listed_renamed_and_tidied() {
    let mut prj = documented();
    prj.structures.define_code("document", "EAA", "Cover", None);
    prj.structures.define_code("document", "EMA", "Terminal diagrams", None);
    let rows: Vec<(String, bool, usize)> = code_overview(&prj).into_iter().map(|u| (u.kind.format(&u.id), u.defined, u.pages)).collect();
    assert_eq!(rows, [("&EAA".to_string(), true, 0), ("&EMA".to_string(), true, 1), ("&EFS".to_string(), false, 2)]);
    assert_eq!(problems(&prj), ["Structure identifier &EFS is not defined in the structure management"]);
    assert_eq!(define_used(&mut prj), 3, "=F1, +MC and &EFS");
    assert_eq!(remove_unused(&mut prj), 1, "&EAA");
    assert!(problems(&prj).is_empty());
    assert_eq!(rename_code(&mut prj, document(), "EFS", "FS").unwrap(), 2);
    assert_eq!(page_full_name(&prj.pages[1]), "=F1+MC&FS/2");
    assert!(prj.structures.code("document", "FS").is_some() && prj.structures.code("document", "EFS").is_none());
    // Onto a defined code: both become one.
    assert_eq!(rename_code(&mut prj, document(), "EMA", "FS").unwrap(), 1);
    assert_eq!(prj.structures.page_aspect("document").unwrap().entries.len(), 1);
    // An identifier with the sign of a page aspect is ambiguous once pages use them.
    prj.pages[2].location = "R&D".into();
    assert!(problems(&prj).iter().any(|p| p.contains("+R&D") && p.contains("ambiguous")), "{:?}", problems(&prj));
}

#[test]
fn page_numbers_count_per_designation_when_chosen() {
    let mut prj = documented();
    prj.pages[2].name = "1".into();
    // Per section a number exists once.
    assert!(name_taken(&prj, None, "1", "&EMA"));
    assert_eq!(crate::sections::next_page_name(&prj, 0), "3");
    prj.structures.page_numbers = PageNumbers::PerDesignation;
    assert!(!name_taken(&prj, None, "2", "&EMA") && name_taken(&prj, None, "2", "=F1+MC&EFS"));
    assert_eq!(crate::sections::next_name_like(&prj, 2), "1");
    assert_eq!(crate::sections::next_name_like(&prj, 0), "3");
    // A page taking a document kind whose number is taken gets the next free one.
    (prj.pages[2].function, prj.pages[2].location) = ("F1".into(), "MC".into());
    set_page_aspect(&mut prj, 2, document(), "EFS");
    assert_eq!(page_full_name(&prj.pages[2]), "=F1+MC&EFS/3");
    set_page_aspect(&mut prj, 1, document(), "EMA");
    assert_eq!(page_full_name(&prj.pages[1]), "=F1+MC&EMA/2");
    set_page_aspect(&mut prj, 1, document(), "");
    assert_eq!(page_full_name(&prj.pages[1]), "=F1+MC/2");
    assert!(prj.pages[1].designation.is_empty());
}

#[test]
fn a_page_name_several_pages_share_is_refused_unless_it_is_a_full_name() {
    let mut prj = Project { pages: Vec::new(), ..Default::default() };
    for (id, function, name) in [(1, "A1", "1"), (2, "A2", "1"), (3, "A2", "2")] {
        let mut pg = Page::new(id, name, "", PageKind::Schematic);
        pg.function = function.into();
        prj.pages.push(pg);
    }
    let err = find_page(&prj, "1").unwrap_err();
    assert!(err.contains("=A1/1") && err.contains("=A2/1"), "{err}");
    assert_eq!(find_page(&prj, "=A2/1").unwrap(), Some(1));
    assert_eq!(find_page(&prj, " 2 ").unwrap(), Some(2), "a name only one page has");
    assert_eq!(find_page(&prj, "9").unwrap(), None);
    // A page without structure is named by its full name.
    prj.pages[0].function.clear();
    assert_eq!(find_page(&prj, "1").unwrap(), Some(0));
    // A full name several pages have (two projects without structure merged) is refused.
    prj.pages[1].function.clear();
    let err = find_page(&prj, "1").unwrap_err();
    assert!(err.contains("rename"), "{err}");
}

#[test]
fn functional_assignment_and_other_aspects_are_parsed_in_tag_order() {
    let dt = Dt::parse("==PRD=A1++HALL1+CAB1#S1-U1-K1");
    assert_eq!(
        (dt.assignment.as_str(), dt.function.as_str(), dt.installation.as_str(), dt.location.as_str(), dt.other.as_str(), dt.product.as_str(), dt.name.as_str()),
        ("PRD", "A1", "HALL1", "CAB1", "S1", "U1", "-K1")
    );
    assert_eq!(dt.tag(), "==PRD=A1++HALL1+CAB1#S1-U1-K1");
    assert_eq!(Dt::parse("#S1+CAB1==PRD-K1").tag(), "==PRD+CAB1#S1-K1");
    assert_eq!(Dt::parse("==PRD").structure(), "==PRD");
    assert_eq!(Dt::parse("#S1").structure(), "#S1");
    let mut pg = page("A1", "CAB1");
    pg.assignment = "PRD".into();
    assert_eq!(complete(&pg, "-K1"), "==PRD=A1+CAB1-K1");
    assert_eq!(relative(&pg, "==PRD=A1+CAB1#S1-K1"), "#S1-K1");
    assert_eq!(Aspect::from_key("=="), Some(Aspect::Assignment));
    assert_eq!(Aspect::from_key("other"), Some(Aspect::Other));
    assert_eq!(clean_aspect("#S1"), "S1");
    for bad in ["A#B", "A&B"] {
        assert!(check_identifier(Aspect::Function, bad).is_err(), "{bad}");
    }
    let parts = crate::model::TagParts { other: false, ..Default::default() };
    assert_eq!(parts.apply("==PRD=A1#S1-K1"), "==PRD=A1-K1");
}

#[test]
fn devices_are_grouped_by_the_type_of_their_part() {
    use crate::parts::Part;
    let mut prj = Project::default();
    prj.parts.push(Part { number: "SIE.3RT2015".into(), type_number: "3RT2015-1BB41".into(), ..Default::default() });
    prj.parts.push(Part { number: "GEN.LAMP".into(), ..Default::default() });
    for (tag, part) in [("-Q1", "SIE.3RT2015"), ("-Q2", "SIE.3RT2015"), ("-P1", "GEN.LAMP")] {
        prj.devices.entry(tag.into()).or_default().parts.push(crate::model::PartRef { number: part.into(), ..Default::default() });
    }
    assert_eq!(type_designation(&prj, "-Q1").as_deref(), Some("%3RT2015-1BB41"));
    assert_eq!(type_designation(&prj, "-P1").as_deref(), Some("%GEN.LAMP"), "a part without type number: its number");
    assert_eq!(type_designation(&prj, "-K9"), None);
    let tags: Vec<String> = ["-K9", "-P1", "-Q1", "-Q2"].map(String::from).to_vec();
    let groups: Vec<(String, usize)> = type_groups(&prj, &tags).into_iter().map(|(t, v)| (t, v.len())).collect();
    assert_eq!(groups, [("%3RT2015-1BB41".to_string(), 2), ("%GEN.LAMP".to_string(), 1), (String::new(), 1)]);
}

#[test]
fn a_device_can_have_a_type_of_its_own() {
    use crate::properties::{get, set, Object};
    let mut prj = Project::default();
    prj.parts.push(crate::parts::Part { number: "SIE.3RT2015".into(), type_number: "3RT2015".into(), ..Default::default() });
    prj.devices.entry("-Q1".into()).or_default().parts.push(crate::model::PartRef { number: "SIE.3RT2015".into(), ..Default::default() });
    let dev = Object::Device("-Q1".into());
    assert_eq!(get(&prj, &dev, TYPE_DESIGNATION), "%3RT2015", "from the part");
    set(&mut prj, &dev, TYPE_DESIGNATION, "%CON-400V").unwrap();
    assert_eq!(type_designation(&prj, "-Q1").as_deref(), Some("%CON-400V"));
    set(&mut prj, &dev, TYPE_DESIGNATION, "CON-230V").unwrap();
    assert_eq!(type_designation(&prj, "-Q1").as_deref(), Some("%CON-230V"), "the sign is added");
    assert_eq!(get(&prj, &dev, "device.part_type"), "%3RT2015");
    set(&mut prj, &dev, TYPE_DESIGNATION, "").unwrap();
    assert_eq!(type_designation(&prj, "-Q1").as_deref(), Some("%3RT2015"));
}

#[test]
fn a_device_can_have_further_designations() {
    use crate::properties::{set, Object};
    assert!(is_designation("=B2-K5") && is_designation("=B2") && is_designation("+CAB2"));
    for bad in ["B2", "=B2 -K5", "-", "+CAB1=A1"] {
        assert!(!is_designation(bad), "{bad}");
    }
    let mut prj = Project::default();
    prj.devices.insert("-K9".into(), Default::default());
    prj.structures.define(Aspect::Function, "A1", "");
    set(&mut prj, &Object::Device("=A1-K1".into()), FURTHER_DESIGNATIONS, "=B2-K5\n\n =C3 \nB4\n-K9").unwrap();
    assert_eq!(further_designations(&prj, "=A1-K1"), ["=B2-K5", "=C3", "B4", "-K9"]);
    let usage = overview(&prj);
    assert!(usage.iter().any(|u| u.aspect == Aspect::Function && u.id == "B2" && u.devices == 1), "{usage:?}");
    let found = problems(&prj);
    assert!(found.contains(&"Structure identifier =B2 is not defined in the structure management".to_string()), "{found:?}");
    assert!(found.contains(&"=A1-K1: the further designation B4 is not a reference designation".to_string()), "{found:?}");
    assert!(found.contains(&"=A1-K1: the further designation -K9 is the tag of another device".to_string()), "{found:?}");
    rename(&mut prj, Aspect::Function, "B2", "D2").unwrap();
    assert_eq!(further_designations(&prj, "=A1-K1")[0], "=D2-K5", "renaming an identifier renames it in the further designations");
}

#[test]
fn identifiers_with_levels_form_a_tree() {
    assert_eq!(levels(Aspect::Function, "A1.P2.M"), ["A1", "A1.P2", "A1.P2.M"]);
    assert_eq!(levels(Aspect::Product, "U1-A2"), ["U1", "U1-A2"]);
    assert_eq!(levels(Aspect::Function, "A-1"), ["A-1"], "only a product splits at -");
    let st: Vec<(String, String)> = steps("=A1.P2+CAB1").into_iter().map(|s| (s.structure, s.label)).collect();
    assert_eq!(st, [("=A1".into(), "=A1".into()), ("=A1.P2".into(), ".P2".into()), ("=A1.P2+CAB1".into(), "+CAB1".into())]);
    let mut prj = Project { pages: vec![page("A1.P2", "CAB1"), page("A1.P10", "CAB1"), page("A1", "")], ..Default::default() };
    prj.structures.define(Aspect::Function, "A1", "Plant");
    assert_eq!(description(&prj, Aspect::Function, "A1.P2"), "Plant", "taken from the level above");
    prj.pages.push(page("B", ""));
    let rows = overview(&prj);
    let tree: Vec<(usize, String, bool)> = tree_rows(&rows).into_iter().map(|(d, _, id, row)| (d, id, row.is_some())).collect();
    assert_eq!(
        tree,
        [(0, "A1".into(), true), (1, "A1.P2".into(), true), (1, "A1.P10".into(), true), (0, "B".into(), true), (0, "CAB1".into(), true)]
    );
    let prj = Project { pages: vec![page("X.Y", "")], ..Default::default() };
    let tree: Vec<(usize, String, bool)> = tree_rows(&overview(&prj)).into_iter().map(|(d, _, id, row)| (d, id, row.is_some())).collect();
    assert_eq!(tree, [(0, "X".into(), false), (1, "X.Y".into(), true)], "a missing level is a row of its own");
}

#[test]
fn the_sector_templates_use_levels() {
    for name in ["Manufacturing line (stations as levels)", "Power supply system (feeders as levels)", "Building (levels and rooms as locations)"] {
        let t = template(name).unwrap_or_else(|| panic!("{name}"));
        assert!(t.entries.iter().any(|(a, id, _)| levels(*a, id).len() > 1), "{name}");
        for (a, id, _) in t.entries {
            assert_eq!(check_identifier(*a, id).as_deref(), Ok(*id));
            for l in levels(*a, id) {
                assert!(t.entries.iter().any(|(b, other, _)| b == a && *other == l), "{name}: {l} is not defined");
            }
        }
    }
}

#[test]
fn renaming_a_level_renames_the_levels_below() {
    let mut prj = Project { pages: vec![page("A1.P2", "CAB1"), page("A10", "CAB1")], ..Default::default() };
    prj.pages[0].symbols.push(crate::model::SymbolInst { id: 5, sym: "coil".into(), tag: "=A1.P2+CAB1-K1".into(), ..Default::default() });
    prj.structures.define(Aspect::Function, "A1", "Plant");
    prj.structures.define(Aspect::Function, "A1.P2", "Pump 2");
    prj.structures.set_work_area(WorkArea { name: "P2".into(), filter: Dt { function: "A1.P2".into(), ..Default::default() } });
    assert_eq!(rename(&mut prj, Aspect::Function, "A1", "B1"), Ok(2));
    assert_eq!((prj.pages[0].function.as_str(), prj.pages[1].function.as_str()), ("B1.P2", "A10"), "A10 is no level of A1");
    assert_eq!(prj.pages[0].symbols[0].tag, "=B1.P2+CAB1-K1");
    assert_eq!(prj.structures.entry(Aspect::Function, "B1.P2").map(|e| e.description.as_str()), Some("Pump 2"));
    assert!(prj.structures.entry(Aspect::Function, "A1").is_none());
    assert_eq!(prj.structures.work_areas[0].filter.function, "B1.P2");
}

#[test]
fn newer_aspects_are_stored_where_older_versions_do_not_read_them() {
    let mut prj = Project { pages: vec![page("A1", "CAB1")], ..Default::default() };
    assert_eq!(prj.file_format(), crate::model::BASE_FORMAT);
    prj.structures.aspects = vec![Aspect::Assignment, Aspect::Function, Aspect::Other];
    prj.structures.define(Aspect::Assignment, "PRD", "Production");
    prj.structures.define(Aspect::Function, "A1", "Plant");
    let json: serde_json::Value = serde_json::from_str(&prj.structures.to_json()).unwrap();
    assert_eq!(json["aspects"], serde_json::json!(["Function"]), "older versions know four aspects");
    assert_eq!(json["more_aspects"], serde_json::json!(["assignment", "other"]));
    assert_eq!(json["entries"].as_array().map(Vec::len), Some(1));
    assert_eq!(json["more_entries"][0]["aspect"], "assignment");
    assert_eq!(Structures::from_json(&prj.structures.to_json()).unwrap(), prj.structures, "read back as written");
    assert_eq!(prj.file_format(), crate::model::FORMAT, "older versions warn that they lose them");
    let mut plain = Project { pages: vec![page("A1", "")], ..Default::default() };
    plain.pages[0].other = "S1".into();
    assert_eq!(plain.file_format(), crate::model::FORMAT);
    plain.pages[0].other.clear();
    plain.structures.letters = Some(crate::letter_codes::LetterScheme { name: "iec_81346_2019".into(), ..Default::default() });
    assert_eq!(plain.file_format(), crate::model::FORMAT);
}
