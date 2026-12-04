use super::*;

#[test]
fn a_removed_function_part_is_reported_at_its_symbol() {
    let mut prj = Project::default();
    let mut s = crate::model::SymbolInst { id: 900, sym: "coil".into(), tag: "-K1".into(), ..Default::default() };
    s.values.insert("function.part_number".into(), "OLD.PART".into());
    prj.pages[0].symbols.push(s);
    let issues = check_function_parts(&prj);
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].severity, Severity::Error);
    assert!(issues[0].message().contains("OLD.PART"));
    prj.devices.entry("-K1".into()).or_default().parts.push(crate::model::PartRef { number: "OLD.PART".into(), count: 1, total:false });
    assert!(check_function_parts(&prj).is_empty());
}
use crate::sample::demo_project;

#[test]
fn built_in_checks_have_unique_snake_case_names() {
    let checks = builtin();
    let mut names = std::collections::HashSet::new();
    for c in &checks {
        assert!(c.name.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_'), "{}", c.name);
        assert!(names.insert(c.name.clone()), "duplicate check {}", c.name);
        assert!(!c.title.is_empty());
    }
    assert!(checks.len() > 20);
}

#[test]
fn build_leaves_the_issues_to_the_checks() {
    let prj = demo_project();
    assert!(Analysis::build(&prj).issues.is_empty());
    let an = Analysis::checked(&prj);
    assert_eq!(an.issues.len(), run_builtin(&prj, &an).len());
    assert!(an.issues.windows(2).all(|w| w[0].severity <= w[1].severity), "sorted by severity");
}

#[test]
fn check_schemes_are_exchanged_without_the_accepted_messages() {
    let mut a = crate::sample::demo_project();
    a.check_settings.disabled.push("cables".into());
    a.check_settings.levels.insert("devices.abc123".into(), crate::model::checks::Level::Info);
    a.check_settings.accepted.push(crate::model::checks::Accepted { id: "x".into(), message: "m".into(), ..Default::default() });
    let json = scheme_json(&a);
    assert!(!json.contains("accepted"));
    let mut b = crate::sample::demo_project();
    b.check_settings.accepted.push(crate::model::checks::Accepted { id: "y".into(), ..Default::default() });
    apply_scheme(&mut b, &json).unwrap();
    assert_eq!(b.check_settings.disabled, vec!["cables".to_string()]);
    assert_eq!(b.check_settings.levels.len(), 1);
    assert_eq!(b.check_settings.accepted.len(), 1, "own acceptances stay");
    assert!(apply_scheme(&mut b, "[1, 2]").is_err());
}

/// Regression: a project file or any other JSON object was taken as an empty scheme
/// and switched every check on again.
#[test]
fn other_json_objects_are_no_check_scheme() {
    let mut prj = crate::sample::demo_project();
    prj.check_settings.disabled.push("cables".into());
    let project_file = serde_json::to_string(&crate::sample::demo_project()).unwrap();
    for json in [project_file.as_str(), r#"{"name": "x"}"#, "5"] {
        let err = apply_scheme(&mut prj, json).unwrap_err();
        assert!(err.contains("Not a check scheme"), "{err}");
    }
    assert_eq!(prj.check_settings.disabled, vec!["cables".to_string()], "unchanged");
    apply_scheme(&mut prj, "{}").unwrap();
    assert!(prj.check_settings.disabled.is_empty(), "an empty scheme switches every check on");
}

#[test]
fn a_wire_ending_in_empty_space_is_reported() {
    let mut prj = demo_project();
    let open = |prj: &Project| {
        let an = Analysis::checked(prj);
        run_builtin(prj, &an).iter().filter(|i| i.message().starts_with("Wire ends open")).count()
    };
    assert_eq!(open(&prj), 0);
    let pi = prj.pages.iter().position(|p| p.kind == PageKind::Schematic && !p.wires.is_empty()).unwrap();
    let id = prj.new_id();
    prj.pages[pi].wires.push(Wire { id, a: crate::geom::p(300.0, 200.0), b: crate::geom::p(320.0, 200.0), ..Default::default() });
    assert_eq!(open(&prj), 2, "both ends of a lone wire");
    let an = Analysis::checked(&prj);
    let issue = run_builtin(&prj, &an).into_iter().find(|i| i.message().starts_with("Wire ends open")).unwrap();
    assert_eq!(issue.severity, Severity::Warning);
    assert_eq!(issue.target, Some((pi, id)));
}

#[test]
fn poles_drawn_one_by_one_are_one_device() {
    let mut prj = demo_project();
    let twice = |prj: &Project| {
        let idx = crate::index::Index::build(prj);
        let nl = crate::netlist::Netlist::build(prj, true);
        check(prj, &idx, &nl).iter().filter(|i| i.message().starts_with("=") || i.message().contains("main function placed")).map(|i| i.message()).collect::<Vec<_>>()
    };
    assert!(twice(&prj).is_empty());
    // A second breaker -F1: its part has one breaker function.
    let pi = prj.pages.iter().position(|p| p.symbols.iter().any(|s| s.tag == "-F1")).unwrap();
    let mut second = prj.pages[pi].symbols.iter().find(|s| s.tag == "-F1").unwrap().clone();
    second.id = prj.new_id();
    second.pos = crate::geom::p(360.0, 200.0);
    prj.pages[pi].symbols.push(second);
    assert_eq!(twice(&prj), ["-F1: main function placed 2 times"]);
    // Two breakers in the parts of -F1: two poles of one device.
    prj.devices.get_mut("-F1").unwrap().parts[0].count = 2;
    assert!(twice(&prj).is_empty());
    // Not when the second is of another kind.
    prj.pages[pi].symbols.last_mut().unwrap().sym = "fuse".into();
    assert_eq!(twice(&prj), ["-F1: main function placed 2 times"]);
}

#[test]
fn a_duct_too_small_for_its_wires_is_an_error() {
    let mut prj = Project::default();
    let mut e = crate::panel::Enclosure { name: "+A".into(), ..Default::default() };
    e.items.push(crate::panel::PanelItem { id: 7, kind: crate::panel::ItemKind::Duct, x: 0.0, y: 0.0, w: 400.0, h: 40.0, d: 60.0, ..Default::default() });
    prj.layout.enclosures.push(e);
    let fill = |diameters: Vec<f32>| crate::panel::DuctFill { enclosure: 0, duct: 7, capacity: 2400.0, percent: 10.0, from: 0.0, to: 100.0, wires: diameters.len(), total_wires: diameters.len(), diameters };
    // Two 28.7 mm wires on top of each other need 57.6 mm, the duct is 55.5 deep inside.
    let issues = check_duct_fill(&prj, &[fill(vec![28.7, 28.7])]);
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].severity, Severity::Error);
    assert!(issues[0].message().starts_with("+A: cable duct at ") && issues[0].message().contains("its 2 wires cannot be routed"), "{}", issues[0].message());
    assert!(check_duct_fill(&prj, &[fill(vec![28.7])]).is_empty());
}

#[test]
fn wires_a_clamp_does_not_take_are_reported() {
    let mut prj = demo_project();
    let an = Analysis::checked(&prj);
    assert!(builtin().iter().any(|c| c.name == "clamp_wires"));
    assert!(check_clamp_wires(&prj, &an.connections).is_empty(), "the catalog parts give no limits");
    // A device end of a connection whose device has a part.
    let end = an
        .connections
        .iter()
        .flat_map(|c| [c.a, c.b])
        .find(|e| {
            let s = &prj.pages[e.page].symbols[e.sym];
            let named = s.pins.get(e.pin).is_some_and(|p| !p.is_empty());
            named && prj.symbol(&s.sym).is_some_and(|d| d.func.has_tag() && d.func != Func::Terminal) && !crate::parts::device_parts(&prj, None, &s.tag).is_empty()
        })
        .unwrap();
    let s = prj.pages[end.page].symbols[end.sym].clone();
    let pin = s.pins[end.pin].clone();
    let mut part = crate::parts::device_parts(&prj, None, &s.tag)[0].clone();
    part.connection_points = vec![openecraft_parts::ConnectionPoint { pin: pin.clone(), min_cross_section: 0.5, max_cross_section: 2.5, max_wires: 1, ..Default::default() }];
    prj.parts.retain(|p| p.number != part.number);
    prj.parts.push(part);
    // Three wires at the point: one fits, one too thick, one too thin.
    let far = an.connections.iter().flat_map(|c| [c.a, c.b]).find(|e| clamp_at(&prj, *e).is_none()).unwrap();
    let wire = |cs: &str| crate::netlist::Connection { a: end, b: far, cross_section: cs.into(), ..an.connections[0].clone() };
    let issues: Vec<String> = check_clamp_wires(&prj, &[wire("1.5"), wire("4 mm²"), wire("0,25")]).iter().map(|i| i.message()).collect();
    let at = format!("{}:{pin}", s.tag);
    assert_eq!(
        issues,
        [
            format!("{at}: 3 wires end there, the connection point takes 1"),
            format!("{at}: a wire of 4 mm² is thicker than the connection point takes (at most 2.5 mm²)"),
            format!("{at}: a wire of 0.25 mm² is thinner than the connection point takes (at least 0.5 mm²)"),
        ]
    );
    assert!(check_clamp_wires(&prj, &[wire("1.5")]).is_empty());
}

#[test]
fn wire_ends_without_a_fitting_ferrule_are_reported() {
    let mut prj = crate::sample::demo_project();
    let an = crate::analysis::Analysis::checked(&prj);
    assert!(!an.wiring.is_empty());
    assert!(check_ferrule_sizes(&prj, &an.ends, &an.wiring).is_empty());
    // AWG and in-between sizes take the next larger ferrule: nothing to report.
    let mut wiring = an.wiring.clone();
    wiring[0].cross_section = "14 AWG".into();
    wiring[1].cross_section = "2.08 mm²".into();
    assert!(check_ferrule_sizes(&prj, &an.ends, &wiring).is_empty());
    // Larger than the largest ferrule: both ends of the wire.
    wiring[0].cross_section = "185 mm²".into();
    let issues = check_ferrule_sizes(&prj, &an.ends, &wiring);
    assert_eq!(issues.len(), 2, "{issues:?}");
    assert!(issues[0].message().contains("185 mm²") && issues[0].message().contains(&wiring[0].from), "{}", issues[0].message());
    // Without ferrules there is nothing missing.
    prj.layout.ferrules = false;
    assert!(check_ferrule_sizes(&prj, &an.ends, &wiring).is_empty());
}

/// -X1:1 drawn on levels 1, 2 and 3 of one block (levels on the symbols).
fn stacked_terminals() -> Project {
    let mut prj = demo_project();
    let first = crate::strips::terminals(&prj, "-X1")[0].clone();
    for (dx, level) in [(200.0, 2), (240.0, 3)] {
        let mut sym = prj.pages[first.page].symbols[first.sym].clone();
        sym.id = prj.new_id();
        sym.pos.x += dx;
        sym.level = Some(level);
        prj.pages[first.page].symbols.push(sym);
    }
    prj
}

#[test]
fn the_levels_of_one_block_are_no_designation_used_twice() {
    let prj = stacked_terminals();
    let an = Analysis::checked(&prj);
    // Only the copies' own connection points are open (they have no wires).
    let messages: Vec<String> = an.issues.iter().filter(|i| i.severity != Severity::Info).map(|i| i.message()).filter(|m| !m.starts_with("Open connection point -X1:1@")).collect();
    let plain: Vec<String> = Analysis::checked(&demo_project()).issues.iter().filter(|i| i.severity != Severity::Info).map(|i| i.message()).collect();
    assert_eq!(messages, plain, "a stacked block adds no warning");
    // The same key twice is reported.
    let mut twice = stacked_terminals();
    let top = crate::strips::terminals(&twice, "-X1").into_iter().find(|t| t.key == "1@3").unwrap();
    let mut copy = twice.pages[top.page].symbols[top.sym].clone();
    copy.id = twice.new_id();
    copy.pos.x += 40.0;
    twice.pages[top.page].symbols.push(copy);
    let an = Analysis::checked(&twice);
    assert!(an.issues.iter().any(|i| i.message().contains("designation '1@3' used more than once")));
}

#[test]
fn the_clamps_of_two_levels_are_apart() {
    let mut prj = stacked_terminals();
    let mut part = crate::strips::terminal_part(&prj, "-X1", false).unwrap().clone();
    part.connection_points = vec![openecraft_parts::ConnectionPoint { pin: "1".into(), min_cross_section: 0.5, max_cross_section: 2.5, max_wires: 1, ..Default::default() }];
    prj.parts.retain(|p| p.number != part.number);
    prj.parts.push(part);
    let an = Analysis::checked(&prj);
    let ends: Vec<PinRef> = crate::strips::terminals(&prj, "-X1").into_iter().filter(|t| t.label == "1").take(2).map(|t| PinRef { page: t.page, sym: t.sym, pin: 0 }).collect();
    let far = an.connections.iter().flat_map(|c| [c.a, c.b]).find(|e| clamp_at(&prj, *e).is_none()).unwrap();
    let wire = |a| crate::netlist::Connection { a, b: far, cross_section: "1.5".into(), ..an.connections[0].clone() };
    // One wire at level 1 and one at level 2: each clamp takes one.
    assert!(check_clamp_wires(&prj, &[wire(ends[0]), wire(ends[1])]).is_empty());
    assert_eq!(clamp_at(&prj, ends[1]).unwrap().0, "-X1:1@2 (1)");
}

/// The clamps of a terminal go by the place of their connection points: a terminal with
/// two clamps a side (term_4) has pins 0 and 1 at the top (side 1) and 2 and 3 at the
/// bottom (side 2), named 1.1, 1.2, 2.1, 2.2; a plain terminal has sides 1 and 2.
#[test]
fn terminal_clamps_go_by_the_place_of_their_pins() {
    let prj = crate::sample::demo_project();
    let four = prj.symbol("term_4").unwrap();
    assert_eq!((0..4).map(|p| terminal_side(&four, p)).collect::<Vec<_>>(), [1, 1, 2, 2]);
    assert_eq!((0..4).map(|p| clamp_name(&four, p)).collect::<Vec<_>>(), ["1.1", "1.2", "2.1", "2.2"]);
    let two = prj.symbol("term").unwrap();
    assert_eq!((0..2).map(|p| clamp_name(&two, p)).collect::<Vec<_>>(), ["1", "2"]);
}
