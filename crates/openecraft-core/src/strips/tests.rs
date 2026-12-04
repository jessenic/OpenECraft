use super::*;

#[test]
fn terminal_layout_uses_each_functions_explicitly_selected_part() {
    let mut prj=crate::sample::demo_project();
    let terms=terminals(&prj,"-X1");let term=&terms[0];
    let mut part=terminal_part(&prj,"-X1",false).unwrap().clone();
    part.number="CUSTOM.TERMINAL".into();part.width=12.;prj.parts.push(part);
    prj.devices.get_mut("-X1").unwrap().parts.push(crate::parts::PartRef {number:"CUSTOM.TERMINAL".into(),count:1, total:false });
    prj.pages[term.page].symbols[term.sym].values.insert("function.part_number".into(),"CUSTOM.TERMINAL".into());
    let layout=strip_layout(&prj,"-X1");
    let chosen=layout.iter().find(|e|e.kind==ElementKind::Terminal(term.label.clone())).unwrap();
    assert_eq!((&*chosen.part,chosen.width),("CUSTOM.TERMINAL",12.));
    assert!(layout.iter().any(|e|matches!(e.kind,ElementKind::Terminal(_)) && e.part!="CUSTOM.TERMINAL"));
}
use crate::sample::demo_project;

fn labels(prj: &Project) -> Vec<String> {
    terminals(prj, "-X1").into_iter().map(|t| t.label).collect()
}

#[test]
fn order_moves_and_renumbering() {
    let mut prj = demo_project();
    assert_eq!(strip_tags(&prj), vec!["-X1".to_string()]);
    assert_eq!(labels(&prj), ["1", "2", "3", "PE"]);
    move_terminal(&mut prj, "-X1", 2, true);
    assert_eq!(labels(&prj), ["1", "3", "2", "PE"]);
    move_terminal(&mut prj, "-X1", 0, true); // already first
    assert_eq!(labels(&prj), ["1", "3", "2", "PE"]);
    // Renumbering follows the strip order, PE keeps its designation; jumpers move along.
    prj.strips.entry("-X1".into()).or_default().jumpers.insert("3".into(), 1);
    assert_eq!(renumber(&mut prj, "-X1"), 2);
    assert_eq!(labels(&prj), ["1", "2", "3", "PE"]);
    assert_eq!(prj.strips["-X1"].jumpers.get("2"), Some(&1));
}

#[test]
fn rows_include_jumpers_and_spares() {
    let mut prj = demo_project();
    let data = prj.strips.entry("-X1".into()).or_default();
    data.spares = 2;
    data.jumpers.insert("1".into(), 4);
    let nl = Netlist::build(&prj, true);
    let open = Netlist::build(&prj, false);
    let rows = rows(&prj, "-X1", &nl, &open);
    assert_eq!(rows.len(), 6);
    assert_eq!(rows[0].jumper, 4);
    assert!(rows[0].internal.contains("-M1:U1"), "{}", rows[0].internal);
    assert_eq!((rows[4].label.as_str(), rows[5].label.as_str()), ("4", "5"));
    assert!(rows[5].terminal.is_none());
    // Spares are in the bill of materials (as feed-through terminals, PE apart).
    let an = crate::analysis::Analysis::checked(&prj);
    let qty = |part: &str| an.report(&prj, ReportKind::BillOfMaterials).unwrap().rows.iter().find(|r| r[3] == part).map(|r| r[1].clone()).unwrap();
    assert_eq!((qty("GEN.TB-2.5").as_str(), qty("GEN.TB-PE-2.5").as_str()), ("5", "1"));
}

#[test]
fn jumpers_join_potentials() {
    let mut prj = demo_project();
    let pot = |prj: &Project, label: &str| {
        let nl = Netlist::build(prj, true);
        let s = prj.pages.iter().flat_map(|p| &p.symbols).find(|s| s.tag == "-X1" && s.label == label).unwrap();
        nl.nets[nl.pin_net[&(s.id, 0)]].name.clone()
    };
    assert_ne!(pot(&prj, "1"), pot(&prj, "2"));
    let data = prj.strips.entry("-X1".into()).or_default();
    data.jumpers.insert("1".into(), 1);
    data.jumpers.insert("2".into(), 1);
    assert_eq!(pot(&prj, "1"), pot(&prj, "2"));
    assert_eq!(jumper_groups(&prj), vec![("-X1".to_string(), vec!["1".to_string(), "2".to_string()])]);
    // The physical connections (wire numbers) stay apart.
    let open = Netlist::build(&prj, false);
    let id = |l: &str| prj.pages.iter().flat_map(|p| &p.symbols).find(|s| s.tag == "-X1" && s.label == l).unwrap().id;
    assert_ne!(open.pin_net[&(id("1"), 0)], open.pin_net[&(id("2"), 0)]);
}

#[test]
fn every_terminal_gets_its_part() {
    let prj = demo_project();
    assert_eq!(terminal_part(&prj, "-X1", false).unwrap().number, "GEN.TB-2.5");
    assert_eq!(terminal_part(&prj, "-X1", true).unwrap().number, "GEN.TB-PE-2.5");
    // Without a PE part, PE terminals fall back to the strip's terminal part.
    let mut only_grey = prj.clone();
    only_grey.devices.get_mut("-X1").unwrap().parts.retain(|r| r.number == "GEN.TB-2.5");
    assert_eq!(terminal_part(&only_grey, "-X1", true).unwrap().number, "GEN.TB-2.5");
    // Unknown strips have none.
    assert!(terminal_part(&prj, "-X9", false).is_none());
}

#[test]
fn strip_layout_lists_terminals_and_spares() {
    let mut prj = demo_project();
    prj.strips.entry("-X1".into()).or_default().spares = 1;
    prj.strips.entry("-X1".into()).or_default().manual_accessories = true;
    let layout = strip_layout(&prj, "-X1");
    let kinds: Vec<(ElementKind, &str)> = layout.iter().map(|e| (e.kind.clone(), e.part.as_str())).collect();
    assert_eq!(
        kinds,
        [
            (ElementKind::Terminal("1".into()), "GEN.TB-2.5"),
            (ElementKind::Terminal("2".into()), "GEN.TB-2.5"),
            (ElementKind::Terminal("3".into()), "GEN.TB-2.5"),
            (ElementKind::Terminal("PE".into()), "GEN.TB-PE-2.5"),
            (ElementKind::Spare("4".into()), "GEN.TB-2.5"),
        ]
    );
    assert!(layout.iter().all(|e| e.width == 5.2));
    // A strip without parts still has its terminals, in the default width.
    prj.devices.remove("-X1");
    let bare = strip_layout(&prj, "-X1");
    assert_eq!(bare.len(), 5);
    assert!(bare.iter().all(|e| e.part.is_empty() && e.width == TERMINAL_WIDTH));
}

#[test]
fn strips_are_as_long_as_their_layout() {
    let mut prj = demo_project();
    let terminal = |prj: &Project| crate::panel::device_size(prj, "-X1").unwrap().w;
    // 4 terminals, end plates after the grey ones and after PE, 2 end brackets.
    assert!((terminal(&prj) - (4.0 * 5.2 + 2.0 * 2.2 + 2.0 * 9.5)).abs() < 0.01);
    // A wider PE terminal and a spare (with its own end plate) make the strip longer.
    prj.parts.iter_mut().find(|p| p.number == "GEN.TB-PE-2.5").unwrap().width = 10.4;
    prj.strips.entry("-X1".into()).or_default().spares = 1;
    assert!((terminal(&prj) - (4.0 * 5.2 + 10.4 + 3.0 * 2.2 + 2.0 * 9.5)).abs() < 0.01);
}

fn kinds(prj: &Project) -> Vec<ElementKind> {
    strip_layout(prj, "-X1").into_iter().map(|e| e.kind).collect()
}

#[test]
fn accessories_follow_the_terminal_parts() {
    let mut prj = demo_project();
    use ElementKind::*;
    assert_eq!(
        kinds(&prj),
        [EndBracket, Terminal("1".into()), Terminal("2".into()), Terminal("3".into()), EndPlate, Terminal("PE".into()), EndPlate, EndBracket]
    );
    // Same part throughout: one end plate at the end.
    prj.devices.get_mut("-X1").unwrap().parts.retain(|r| r.number == "GEN.TB-2.5");
    assert_eq!(kinds(&prj).iter().filter(|k| **k == EndPlate).count(), 1);
    assert_eq!(kinds(&prj).last(), Some(&EndBracket));
    // Parts without accessory data: none.
    prj.parts.iter_mut().find(|p| p.number == "GEN.TB-2.5").unwrap().tech_data.clear();
    assert!(kinds(&prj).iter().all(|k| matches!(k, Terminal(_))));
    // Unknown accessory parts still get placed in their default width.
    prj.parts.iter_mut().find(|p| p.number == "GEN.TB-2.5").unwrap().tech_data = "End bracket: OWN.BRACKET".into();
    let layout = strip_layout(&prj, "-X1");
    assert_eq!((layout[0].part.as_str(), layout[0].width), ("OWN.BRACKET", END_BRACKET_WIDTH));
}

#[test]
fn an_end_bracket_in_the_strips_parts_list_replaces_the_one_of_the_tech_data() {
    let mut prj = demo_project();
    let mut own = crate::parts::catalog().iter().find(|p| p.number == "GEN.EB-35").unwrap().clone();
    own.number = "OWN.EB".into();
    own.width = 8.0;
    prj.parts.push(own);
    prj.devices.get_mut("-X1").unwrap().parts.push(crate::parts::PartRef { number: "OWN.EB".into(), count: 1, total: false });
    let layout = strip_layout(&prj, "-X1");
    let brackets: Vec<_> = layout.iter().filter(|e| e.kind == ElementKind::EndBracket).map(|e| (e.part.as_str(), e.width)).collect();
    assert_eq!(brackets, [("OWN.EB", 8.0), ("OWN.EB", 8.0)]);
    // The panel layout draws it (with its model), the bill of materials counts it once per bracket.
    let it = prj.layout.find_device("-X1").unwrap().1.clone();
    let cells = crate::panel::strip_cells(&prj, &it);
    assert_eq!((cells[0].part.as_str(), cells[cells.len() - 1].part.as_str()), ("OWN.EB", "OWN.EB"));
    let an = crate::analysis::Analysis::checked(&prj);
    let qty = |part: &str| an.report(&prj, ReportKind::BillOfMaterials).unwrap().rows.iter().find(|r| r[3] == part).map(|r| r[1].clone()).unwrap_or_default();
    assert_eq!((qty("OWN.EB").as_str(), qty("GEN.EB-35").as_str()), ("2", ""));
    // Also without end bracket data in the terminal parts.
    for p in prj.parts.iter_mut().filter(|p| p.number.starts_with("GEN.TB-")) {
        p.tech_data.clear();
    }
    assert_eq!(strip_layout(&prj, "-X1").iter().filter(|e| e.kind == ElementKind::EndBracket && e.part == "OWN.EB").count(), 2);
}

#[test]
fn accessories_are_in_the_bill_of_materials() {
    let prj = demo_project();
    let an = crate::analysis::Analysis::checked(&prj);
    let qty = |part: &str| an.report(&prj, ReportKind::BillOfMaterials).unwrap().rows.iter().find(|r| r[3] == part).map(|r| r[1].clone()).unwrap_or_default();
    assert_eq!((qty("GEN.EB-35").as_str(), qty("GEN.TB-END").as_str()), ("2", "2"));
    // Switched off: none, and nothing counted twice when listed by hand.
    let mut manual = prj.clone();
    manual.strips.entry("-X1".into()).or_default().manual_accessories = true;
    manual.devices.get_mut("-X1").unwrap().parts.push(crate::parts::PartRef { number: "GEN.TB-END".into(), count: 1, total:false });
    let an = crate::analysis::Analysis::checked(&manual);
    let qty = |part: &str| an.report(&manual, ReportKind::BillOfMaterials).unwrap().rows.iter().find(|r| r[3] == part).map(|r| r[1].clone()).unwrap_or_default();
    assert_eq!((qty("GEN.EB-35").as_str(), qty("GEN.TB-END").as_str()), ("", "1"));
}

fn jumper(prj: &mut Project, number: u32, labels: &[&str]) {
    let data = prj.strips.entry("-X1".into()).or_default();
    for l in labels {
        data.jumpers.insert(l.to_string(), number);
    }
}

#[test]
fn jumpers_get_the_shortest_fitting_part() {
    let mut prj = demo_project();
    jumper(&mut prj, 1, &["1", "2"]);
    let j = &strip_jumpers(&prj, "-X1")[0];
    assert_eq!((j.part.as_str(), j.poles, j.span.len(), j.problem.clone()), ("GEN.JMP-2.5-2", 2, 2, None));
    // 1 and 3: a 3-pole jumper with the tooth at 2 broken off.
    let mut prj = demo_project();
    jumper(&mut prj, 1, &["1", "3"]);
    let j = &strip_jumpers(&prj, "-X1")[0];
    assert_eq!((j.part.as_str(), j.broken.clone()), ("GEN.JMP-2.5-3", vec!["2".to_string()]));
    // Four spares in a row: no 4-pole part, the 10-pole one is cut.
    let mut prj = demo_project();
    prj.strips.entry("-X1".into()).or_default().spares = 4;
    jumper(&mut prj, 2, &["4", "7"]);
    let j = &strip_jumpers(&prj, "-X1")[0];
    assert_eq!((j.part.as_str(), j.poles, j.span.len()), ("GEN.JMP-2.5-10", 10, 4));
    // In the bill of materials.
    let an = crate::analysis::Analysis::checked(&prj);
    assert!(an.report(&prj, ReportKind::BillOfMaterials).unwrap().rows.iter().any(|r| r[3] == "GEN.JMP-2.5-10" && r[1] == "1"));
}

#[test]
fn jumper_problems() {
    let problem = |labels: &[&str], setup: &dyn Fn(&mut Project)| {
        let mut prj = demo_project();
        setup(&mut prj);
        jumper(&mut prj, 1, labels);
        strip_jumpers(&prj, "-X1")[0].problem.clone()
    };
    let none = |_: &mut Project| {};
    // Across the end plate between the grey terminals and PE.
    assert_eq!(problem(&["3", "PE"], &none), Some(JumperProblem::Blocked));
    let manual = |prj: &mut Project| prj.strips.entry("-X1".into()).or_default().manual_accessories = true;
    assert_eq!(problem(&["3", "PE"], &manual), Some(JumperProblem::MixedParts));
    let no_jumpers = |prj: &mut Project| {
        let p = prj.parts.iter_mut().find(|p| p.number == "GEN.TB-2.5").unwrap();
        p.tech_data = p.tech_data.lines().filter(|l| !l.starts_with("Jumper")).collect::<Vec<_>>().join("\n");
    };
    assert_eq!(problem(&["1", "2"], &no_jumpers), Some(JumperProblem::NoPart));
    let short = |prj: &mut Project| {
        let p = prj.parts.iter_mut().find(|p| p.number == "GEN.TB-2.5").unwrap();
        p.tech_data = p.tech_data.replace(", GEN.JMP-2.5-3, GEN.JMP-2.5-10", "");
    };
    assert_eq!(problem(&["1", "3"], &short), Some(JumperProblem::TooShort { needed: 3, longest: 2 }));
    // Reported by the project check.
    let mut prj = demo_project();
    jumper(&mut prj, 1, &["3", "PE"]);
    let an = crate::analysis::Analysis::checked(&prj);
    assert!(an.issues.iter().any(|i| i.message() == "-X1: jumper 1 crosses an end plate or end bracket"));
}

#[test]
fn terminal_diagram_shows_accessories_and_jumpers() {
    let mut prj = demo_project();
    jumper(&mut prj, 1, &["1", "3"]);
    let an = crate::analysis::Analysis::checked(&prj);
    let rows = &an.report(&prj, ReportKind::TerminalDiagram).unwrap().rows;
    let column: Vec<&str> = rows.iter().map(|r| r[1].as_str()).collect();
    assert_eq!(column, ["End bracket", "1", "2", "3", "End plate", "PE", "End plate", "End bracket", "Plug-in jumper"]);
    let j = rows.last().unwrap();
    assert_eq!((j[4].as_str(), j[5].as_str(), j[7].as_str(), j[8].as_str()), ("GEN.JMP-2.5-3", "3 poles", "break off at 2", "terminals 1 – 3"));
}

#[test]
fn texts_for_lists() {
    assert_eq!(ElementKind::EndBracket.title(), "End bracket");
    assert_eq!(ElementKind::Spare("7".into()).title(), "7");
    let mut prj = demo_project();
    jumper(&mut prj, 1, &["1", "2"]);
    let j = &strip_jumpers(&prj, "-X1")[0];
    assert_eq!((j.length_text().as_str(), j.broken_text().as_str(), j.span_text().as_str()), ("2 poles", "", "terminals 1 – 2"));
    assert_eq!(j.problem_text("-X1"), None);
    let cut = Jumper { poles: 10, ..j.clone() };
    assert_eq!(cut.length_text(), "cut from 10 to 2 poles");
}


/// The demo strip with terminal 2 on level 2 of terminal 1's block, 3 on level 1 of the
/// next block, and the terminal part declared as a double-level terminal.
fn two_levels(levels: u8) -> Project {
    let mut prj = demo_project();
    prj.strips.entry("-X1".into()).or_default().levels.insert("2".into(), 2);
    let p = prj.parts.iter_mut().find(|p| p.number == "GEN.TB-2.5").unwrap();
    p.tech_data.push_str(&format!("\nLevels: {levels}"));
    prj
}

#[test]
fn multi_level_terminals_share_a_block() {
    let prj = two_levels(2);
    let layout = strip_layout(&prj, "-X1");
    let blocks: Vec<Vec<&str>> = layout.iter().filter(|e| matches!(e.kind, ElementKind::Terminal(_))).map(|e| e.designations()).collect();
    assert_eq!(blocks, [vec!["1", "2"], vec!["3"], vec!["PE"]]);
    let first = layout.iter().find(|e| e.kind == ElementKind::Terminal("1".into())).unwrap();
    assert_eq!((first.at_level(1), first.at_level(2), first.at_level(3)), (Some("1"), Some("2"), None));
    assert_eq!(level(&prj, "-X1", "2"), 2);
    assert_eq!(level(&prj, "-X1", "1"), 1);
    assert!(level_problems(&prj, "-X1").is_empty());

    // One terminal part less in the bill of materials than before.
    let single = demo_project();
    let count = |prj: &Project| strip_layout(prj, "-X1").iter().filter(|e| e.part == "GEN.TB-2.5").count();
    assert_eq!(count(&prj) + 1, count(&single));

    // The terminal diagram lists both levels of the block.
    let an = crate::analysis::Analysis::checked(&prj);
    let rows = &an.report(&prj, ReportKind::TerminalDiagram).unwrap().rows;
    let at = |label: &str| rows.iter().find(|r| r[1] == label).map(|r| r[2].clone()).unwrap();
    assert_eq!((at("1"), at("2"), at("3")), ("1".to_string(), "2".to_string(), String::new()));

    // A single-level part cannot carry two levels.
    let wrong = two_levels(1);
    let problems = level_problems(&wrong, "-X1");
    assert_eq!(problems, ["-X1: terminal 1 uses 2 levels, its part GEN.TB-2.5 has 1"]);
    let an = crate::analysis::Analysis::checked(&wrong);
    assert!(an.issues.iter().any(|i| i.message() == problems[0]));

    // Renumbering keeps the levels with their terminals.
    let mut prj = two_levels(2);
    move_terminal(&mut prj, "-X1", 2, true);
    renumber(&mut prj, "-X1");
    assert_eq!(prj.strips["-X1"].levels.get("3"), Some(&2));
}

#[test]
fn jumper_kinds() {
    let mut prj = two_levels(2);
    let data = prj.strips.get_mut("-X1").unwrap();
    data.jumpers.insert("1".into(), 1);
    data.jumpers.insert("3".into(), 1);
    let j = &strip_jumpers(&prj, "-X1")[0];
    assert_eq!((j.kind, j.level), (JumperKind::PlugIn, 1));
    assert_eq!(j.span, ["1", "3"], "the plug-in jumper bridges level 1 of both blocks");
    assert_eq!(j.problem, None);

    // Across levels only a wire jumper fits.
    let data = prj.strips.get_mut("-X1").unwrap();
    data.jumpers.insert("2".into(), 1);
    assert_eq!(strip_jumpers(&prj, "-X1")[0].problem, Some(JumperProblem::DifferentLevels));
    prj.strips.get_mut("-X1").unwrap().jumper_kinds.insert(1, JumperKind::Wire);
    let j = &strip_jumpers(&prj, "-X1")[0];
    assert_eq!((j.problem.as_ref(), j.part.as_str(), j.length_text()), (None, "", "2 wires".to_string()));
    assert!(j.broken.is_empty());

    // Saddle jumpers take the parts of the tech data `Saddle jumper`.
    let mut prj = demo_project();
    let data = prj.strips.entry("-X1".into()).or_default();
    data.jumpers.insert("1".into(), 2);
    data.jumpers.insert("2".into(), 2);
    data.jumper_kinds.insert(2, JumperKind::Saddle);
    assert_eq!(strip_jumpers(&prj, "-X1")[0].problem, Some(JumperProblem::NoPart));
    let p = prj.parts.iter_mut().find(|p| p.number == "GEN.TB-2.5").unwrap();
    p.tech_data.push_str("\nSaddle jumper: GEN.JMP-2.5-2");
    let j = &strip_jumpers(&prj, "-X1")[0];
    assert_eq!((j.problem.as_ref(), j.part.as_str()), (None, "GEN.JMP-2.5-2"));
    assert_eq!(jumper_kind_title(JumperKind::Saddle), "Saddle jumper");
}

/// -X1:1 three times: levels 1, 2 and 3 of one block, the levels set on the symbols.
fn stacked() -> Project {
    let mut prj = demo_project();
    let first = terminals(&prj, "-X1")[0].clone();
    for (dx, level) in [(200.0, 2), (240.0, 3)] {
        let id = prj.new_id();
        let mut sym = prj.pages[first.page].symbols[first.sym].clone();
        sym.id = id;
        sym.pos.x += dx;
        sym.level = Some(level);
        prj.pages[first.page].symbols.push(sym);
    }
    prj
}

#[test]
fn one_designation_on_several_levels() {
    let prj = stacked();
    let list = terminals(&prj, "-X1");
    let seen: Vec<(&str, u8, &str)> = list.iter().map(|t| (t.label.as_str(), t.level, t.key.as_str())).collect();
    assert_eq!(seen, [("1", 1, "1"), ("1", 2, "1@2"), ("1", 3, "1@3"), ("2", 1, "2"), ("3", 1, "3"), ("PE", 1, "PE")]);

    // The upper levels sit on the block of the first, and each has its own row.
    let layout = strip_layout(&prj, "-X1");
    let blocks: Vec<Vec<&str>> = layout.iter().filter(|e| matches!(e.kind, ElementKind::Terminal(_))).map(|e| e.designations()).collect();
    assert_eq!(blocks, [vec!["1", "1@2", "1@3"], vec!["2"], vec!["3"], vec!["PE"]]);
    let nl = Netlist::build(&prj, true);
    let rows = rows(&prj, "-X1", &nl, &nl);
    assert_eq!(rows.iter().map(|r| r.level).collect::<Vec<_>>(), [1, 2, 3, 1, 1, 1]);

    // The terminal diagram lists every level under its own name.
    let an = crate::analysis::Analysis::checked(&prj);
    let shown: Vec<String> = an.report(&prj, ReportKind::TerminalDiagram).unwrap().rows.iter().filter(|r| r[0] == "-X1" && !r[1].starts_with("End ")).map(|r| format!("{}/{}", r[1], r[2])).collect();
    assert_eq!(shown[..3], ["1/1", "1@2/2", "1@3/3"]);
    assert_eq!(shown.len(), 6);

    // Each level is a terminal of its own in the netlist and in the references.
    let at = |t: &Terminal| (t.page, t.sym);
    let nets: Vec<usize> = list.iter().take(3).map(|t| nl.pin_net[&(t.id, 0)]).collect();
    assert!(nets[0] != nets[1] && nets[1] != nets[2] && nets[0] != nets[2]);
    let name = |t: &Terminal| pin_designation(&prj, crate::netlist::PinRef { page: at(t).0, sym: at(t).1, pin: 0 });
    assert_eq!((name(&list[0]), name(&list[1]), name(&list[2])), ("-X1:1".to_string(), "-X1:1@2".to_string(), "-X1:1@3".to_string()));

    // Renumbering keeps the three levels under one number.
    let mut prj = stacked();
    assert_eq!(renumber(&mut prj, "-X1"), 0);
    assert_eq!(terminals(&prj, "-X1").iter().map(|t| t.label.as_str()).collect::<Vec<_>>(), ["1", "1", "1", "2", "3", "PE"]);
}

#[test]
fn jumpers_know_the_level_of_their_terminals() {
    let mut prj = stacked();
    // A jumper between the second and third level bridges exactly those two.
    let data = prj.strips.entry("-X1".into()).or_default();
    data.jumpers.insert("1@2".into(), 7);
    data.jumpers.insert("1@3".into(), 7);
    let list = terminals(&prj, "-X1");
    let nl = Netlist::build(&prj, true);
    let net = |i: usize| nl.pin_net[&(list[i].id, 0)];
    assert_eq!(net(1), net(2));
    assert!(net(0) != net(1));
    let open = Netlist::build(&prj, false);
    assert!(open.pin_net[&(list[1].id, 0)] != open.pin_net[&(list[2].id, 0)]);
    let rows = rows(&prj, "-X1", &nl, &open);
    assert_eq!(rows.iter().map(|r| r.jumper).collect::<Vec<_>>(), [0, 7, 7, 0, 0, 0]);
    // Levels 2 and 3 are different levels: a plug-in jumper cannot join them.
    let jumper = strip_jumpers(&prj, "-X1").into_iter().find(|j| j.number == 7).unwrap();
    assert_eq!(jumper.problem, Some(JumperProblem::DifferentLevels));
}

#[test]
fn the_level_of_a_symbol_is_saved_and_older_projects_are_unchanged() {
    let prj = stacked();
    let stored = Project::from_json(&prj.to_json()).unwrap();
    assert_eq!(terminals(&stored, "-X1").iter().map(|t| t.level).collect::<Vec<_>>(), [1, 2, 3, 1, 1, 1]);
    let plain = demo_project();
    assert!(!plain.to_json().contains("\"level\""), "nothing stored without levels");
}

/// Gives the symbol of terminal `label` of -X1 the level `level` and adds copies of it
/// on the levels `more`.
fn on_levels(prj: &mut Project, label: &str, level: Option<u8>, more: &[u8]) {
    let t = terminals(prj, "-X1").into_iter().find(|t| t.label == label).unwrap();
    prj.pages[t.page].symbols[t.sym].level = level;
    for (k, &l) in more.iter().enumerate() {
        let id = prj.new_id();
        let mut sym = prj.pages[t.page].symbols[t.sym].clone();
        sym.id = id;
        sym.pos.x += 200.0 + 40.0 * k as f32;
        sym.level = Some(l).filter(|l| *l > 1);
        prj.pages[t.page].symbols.push(sym);
    }
}

fn blocks(prj: &Project) -> Vec<Vec<String>> {
    strip_layout(prj, "-X1")
        .iter()
        .filter(|e| matches!(e.kind, ElementKind::Terminal(_)))
        .map(|e| e.designations().into_iter().map(String::from).collect())
        .collect()
}

#[test]
fn a_designation_drawn_only_on_upper_levels_is_a_block_of_its_own() {
    // Terminal 2 is drawn on levels 2 and 3 only: it stays one block of its own instead
    // of joining the block of terminal 1 before it.
    let mut prj = demo_project();
    on_levels(&mut prj, "2", Some(2), &[3]);
    assert_eq!(blocks(&prj), [vec!["1"], vec!["2@2", "2@3"], vec!["3"], vec!["PE"]]);
    let layout = strip_layout(&prj, "-X1");
    let two = layout.iter().find(|e| e.kind == ElementKind::Terminal("2".into())).unwrap();
    assert_eq!((two.at_level(2), two.at_level(3)), (Some("2@2"), Some("2@3")));
    assert!(!level_problems(&prj, "-X1").iter().any(|p| p.contains("no terminal block is before it")));
    // The terminal diagram lists the two drawn levels, not the empty level 1.
    let an = crate::analysis::Analysis::checked(&prj);
    let report = an.report(&prj, ReportKind::TerminalDiagram).unwrap();
    let shown: Vec<String> = report.rows.iter().filter(|r| r[0] == "-X1" && !r[1].starts_with("End ")).map(|r| r[1].clone()).collect();
    assert_eq!(shown, ["1", "2@2", "2@3", "3", "PE"]);

    // Levels of the strip (one designation per level) still join the block before.
    let mut legacy = demo_project();
    legacy.strips.entry("-X1".into()).or_default().levels.insert("3".into(), 2);
    on_levels(&mut legacy, "1", None, &[2]);
    assert_eq!(blocks(&legacy), [vec!["1", "1@2"], vec!["2", "3"], vec!["PE"]]);
}

#[test]
fn renumbering_keeps_each_designation_on_its_block() {
    let mut prj = demo_project();
    // Designations 4, 6 (levels 2 and 3 only) and 9: renumbered 1, 2, 3.
    for (old, new) in [("1", "4"), ("2", "6"), ("3", "9")] {
        let t = terminals(&prj, "-X1").into_iter().find(|t| t.label == old).unwrap();
        prj.pages[t.page].symbols[t.sym].label = new.into();
    }
    on_levels(&mut prj, "6", Some(2), &[3]);
    let data = prj.strips.entry("-X1".into()).or_default();
    data.jumpers.insert("6@2".into(), 3);
    data.jumpers.insert("6@3".into(), 3);
    renumber(&mut prj, "-X1");
    let keys: Vec<String> = terminals(&prj, "-X1").into_iter().map(|t| t.key).collect();
    assert_eq!(keys, ["1", "2@2", "2@3", "3", "PE"]);
    assert_eq!(blocks(&prj), [vec!["1"], vec!["2@2", "2@3"], vec!["3"], vec!["PE"]]);
    let jumpers = &prj.strips["-X1"].jumpers;
    assert_eq!((jumpers.get("2@2"), jumpers.get("2@3")), (Some(&3), Some(&3)));
}

#[test]
fn jumpers_on_one_level_across_blocks() {
    // A plug-in jumper on level 2 of the blocks 1 and 2 bridges those two terminals only.
    let mut prj = stacked();
    on_levels(&mut prj, "2", None, &[2]);
    let data = prj.strips.entry("-X1".into()).or_default();
    data.jumpers.insert("1@2".into(), 8);
    data.jumpers.insert("2@2".into(), 8);
    let j = strip_jumpers(&prj, "-X1").into_iter().find(|j| j.number == 8).unwrap();
    assert_eq!((j.level, j.span.clone(), j.broken.clone()), (2, vec!["1@2".to_string(), "2@2".to_string()], Vec::<String>::new()));
    assert_ne!(j.problem, Some(JumperProblem::DifferentLevels));
    let nl = Netlist::build(&prj, true);
    let id = |key: &str| terminals(&prj, "-X1").into_iter().find(|t| t.key == key).unwrap().id;
    assert_eq!(nl.pin_net[&(id("1@2"), 0)], nl.pin_net[&(id("2@2"), 0)]);
    assert_ne!(nl.pin_net[&(id("1"), 0)], nl.pin_net[&(id("2"), 0)]);
    // The check knows the terminals by their level: no jumper on a missing terminal.
    let an = crate::analysis::Analysis::checked(&prj);
    let messages: Vec<String> = an.issues.iter().map(|i| i.message()).collect();
    assert!(!messages.iter().any(|m| m.contains("which is not placed")), "{messages:?}");
}

#[test]
fn connection_lists_name_the_levels() {
    let prj = stacked();
    let an = crate::analysis::Analysis::checked(&prj);
    let report = an.report(&prj, ReportKind::TerminalConnections).unwrap();
    let names: Vec<String> = report.rows.iter().filter(|r| r[0] == "-X1").map(|r| r[1].clone()).collect();
    for key in ["1", "1@2", "1@3"] {
        assert!(names.iter().any(|n| n == key), "{key} in {names:?}");
    }
}

#[test]
fn older_projects_load_and_lay_out_as_before() {
    // A project file without any level lays its strip out as before levels on symbols
    // existed: the blocks, their parts and widths, the placed strip and the points of
    // its terminals are those the same project had then (taken from that version).
    let json = demo_project().to_json();
    assert!(!json.contains("\"level\""));
    let loaded = Project::from_json(&json).unwrap();
    let layout: Vec<(String, String, String, usize)> =
        strip_layout(&loaded, "-X1").into_iter().map(|e| (e.kind.title(), e.part, format!("{:.2}", e.width), e.levels.len())).collect();
    let expected = [
        ("End bracket", "GEN.EB-35", "9.50"),
        ("1", "GEN.TB-2.5", "5.20"),
        ("2", "GEN.TB-2.5", "5.20"),
        ("3", "GEN.TB-2.5", "5.20"),
        ("End plate", "GEN.TB-END", "2.20"),
        ("PE", "GEN.TB-PE-2.5", "5.20"),
        ("End plate", "GEN.TB-END", "2.20"),
        ("End bracket", "GEN.EB-35", "9.50"),
    ];
    assert_eq!(layout, expected.map(|(k, p, w)| (k.to_string(), p.to_string(), w.to_string(), 0)));
    assert_eq!(terminals(&loaded, "-X1").iter().map(|t| t.key.clone()).collect::<Vec<_>>(), ["1", "2", "3", "PE"]);
    let (_, it) = loaded.layout.find_device("-X1").unwrap();
    assert_eq!(format!("{:.2} {:.2} {:.2} {:.2}", it.x, it.y, it.w, it.h), "70.00 590.70 44.20 48.60");
    let points: Vec<String> =
        crate::panel::device_points(&loaded, it).iter().map(|p| format!("{}:{} {:.2} {:.2} {:.2}", p.terminal, p.pin, p.pos[0], p.pos[1], p.pos[2])).collect();
    assert_eq!(
        points,
        [
            "1:1 82.10 590.70 19.22",
            "1:2 82.10 639.30 19.22",
            "2:1 87.30 590.70 19.22",
            "2:2 87.30 639.30 19.22",
            "3:1 92.50 590.70 19.22",
            "3:2 92.50 639.30 19.22",
            "PE:1 99.90 590.70 19.22",
            "PE:2 99.90 639.30 19.22",
        ]
    );
}

#[test]
fn placed_strips_take_the_length_of_their_blocks() {
    // Terminal 1 drawn three times on level 1: six blocks, and the placed strip as long.
    let mut prj = demo_project();
    on_levels(&mut prj, "1", None, &[1, 1]);
    let six = strip_length(&prj, "-X1");
    let (ei, id) = prj.layout.find_device("-X1").map(|(e, it)| (e, it.id)).unwrap();
    let item = |prj: &Project| prj.layout.enclosures[ei].item(id).unwrap().clone();
    let (x0, w0) = (item(&prj).x, item(&prj).w);
    prj.layout.enclosures[ei].items.iter_mut().find(|i| i.id == id).unwrap().w = six;
    // Levels 2 and 3 for the copies: four blocks, two terminal widths shorter.
    let ones: Vec<Terminal> = terminals(&prj, "-X1").into_iter().filter(|t| t.label == "1").collect();
    prj.pages[ones[1].page].symbols[ones[1].sym].level = Some(2);
    prj.pages[ones[2].page].symbols[ones[2].sym].level = Some(3);
    let four = strip_length(&prj, "-X1");
    assert!((six - four - 2.0 * 5.2).abs() < 0.01, "{six} {four}");
    assert_eq!(crate::panel::refit_strip(&mut prj, "-X1", six), 1);
    let it = item(&prj);
    assert!((it.w - four).abs() < 0.01 && (it.x - x0).abs() < 0.01, "{} {}", it.w, it.x);
    // Every block keeps its width: the points of terminals 1 and 2 are a terminal apart.
    let points = crate::panel::device_points(&prj, &it);
    let x = |t: &str| points.iter().find(|p| p.terminal == t && p.pin == "1").map(|p| p.pos[0]).unwrap();
    assert!((x("2") - x("1") - 5.2).abs() < 0.01, "{} {}", x("1"), x("2"));
    // A strip made longer by hand keeps its length.
    prj.layout.enclosures[ei].items.iter_mut().find(|i| i.id == id).unwrap().w = w0 + 50.0;
    assert_eq!(crate::panel::refit_strip(&mut prj, "-X1", four + 5.2), 0);
    assert!((item(&prj).w - (w0 + 50.0)).abs() < 0.01);
}

#[test]
fn a_jumper_by_designation_on_upper_levels_only_is_not_placed() {
    // Terminal 2 is drawn on levels 2 and 3 only: a jumper on the bare designation 2
    // bridges nothing.
    let mut prj = demo_project();
    on_levels(&mut prj, "2", Some(2), &[3]);
    let data = prj.strips.entry("-X1".into()).or_default();
    data.jumpers.insert("1".into(), 5);
    data.jumpers.insert("2".into(), 5);
    let an = crate::analysis::Analysis::checked(&prj);
    let messages: Vec<String> = an.issues.iter().map(|i| i.message()).collect();
    assert!(messages.iter().any(|m| m.contains("jumper 5 on terminal 2, which is not placed")), "{messages:?}");
}

#[test]
fn a_block_drawn_only_on_upper_levels_has_no_terminal_on_level_one() {
    let mut prj = demo_project();
    on_levels(&mut prj, "2", Some(2), &[3]);
    let layout = strip_layout(&prj, "-X1");
    let two = layout.iter().find(|e| e.kind == ElementKind::Terminal("2".into())).unwrap();
    assert!(two.bottom_free);
    assert_eq!((two.designations(), two.at_level(1)), (vec!["2@2", "2@3"], None));
    assert_eq!(two.kind.title(), "2", "the designation still names the block");
    // A plug-in jumper on level 1 across it breaks off the tooth at block 2.
    let data = prj.strips.entry("-X1".into()).or_default();
    data.jumpers.insert("1".into(), 5);
    data.jumpers.insert("3".into(), 5);
    let j = strip_jumpers(&prj, "-X1").into_iter().find(|j| j.number == 5).unwrap();
    assert_eq!((j.span.len(), j.broken.clone()), (3, vec!["2".to_string()]));
    // A terminal placed by hand for block 2 is the block, not one more terminal.
    let (ei, _) = prj.layout.find_device("-X1").unwrap();
    let mut single = prj.layout.enclosures[ei].items.iter().find(|i| i.tag == "-X1").unwrap().clone();
    let before = crate::analysis::Analysis::checked(&prj).report(&prj, ReportKind::BillOfMaterials).unwrap().rows.clone();
    single.id = prj.new_id();
    single.terminal = "2".into();
    single.part = two.part.clone();
    prj.layout.enclosures[ei].items.push(single);
    let after = crate::analysis::Analysis::checked(&prj).report(&prj, ReportKind::BillOfMaterials).unwrap().rows.clone();
    assert_eq!(before, after);
}

#[test]
fn the_strip_window_edits_terminals_by_their_key() {
    // -X1:1 on levels 1, 2 and 3 by its symbols, edited row by row.
    let mut prj = stacked();
    let row = |prj: &Project, key: &str| terminals(prj, "-X1").into_iter().find(|t| t.key == key).unwrap();
    let second = row(&prj, "1@2");
    set_jumper(&mut prj, "-X1", &second.key, 4);
    let nl = Netlist::build(&prj, true);
    assert_eq!(rows(&prj, "-X1", &nl, &nl).iter().map(|r| r.jumper).collect::<Vec<_>>(), [0, 4, 0, 0, 0, 0]);
    // The level goes to the symbol, and its jumper with it.
    set_level(&mut prj, "-X1", &second, 4).unwrap();
    let data = &prj.strips["-X1"];
    assert!(data.levels.is_empty(), "{:?}", data.levels);
    assert_eq!(data.jumpers.iter().map(|(k, j)| (k.as_str(), *j)).collect::<Vec<_>>(), [("1@4", 4)]);
    assert_eq!(terminals(&prj, "-X1").iter().map(|t| t.key.as_str()).collect::<Vec<_>>(), ["1", "1@3", "1@4", "2", "3", "PE"]);
    // Renamed, the terminal takes its jumper along; the others keep the designation.
    let fourth = row(&prj, "1@4");
    set_key(&mut prj, "-X1", fourth.id, "7@4").unwrap();
    assert_eq!(prj.strips["-X1"].jumpers.get("7@4"), Some(&4));
    assert!(!prj.strips["-X1"].jumpers.contains_key("1@4"));
    assert_eq!(terminals(&prj, "-X1").iter().filter(|t| t.label == "1").count(), 2);
    set_jumper(&mut prj, "-X1", "7@4", 0);
    assert!(prj.strips["-X1"].jumpers.is_empty());

    // A strip without levels on its symbols keeps the levels of its designations.
    let mut prj = demo_project();
    let two = row(&prj, "2");
    set_level(&mut prj, "-X1", &two, 2).unwrap();
    assert_eq!(prj.strips["-X1"].levels.get("2"), Some(&2));
    assert!(prj.pages.iter().flat_map(|p| &p.symbols).all(|s| s.level.is_none()));
    // The window's rename moves the level of the strip, as it always did.
    relabel(&mut prj, "-X1", two.page, two.sym, "5").unwrap();
    assert_eq!(prj.strips["-X1"].levels.get("5"), Some(&2));
}

#[test]
fn edits_of_the_strip_window_refit_the_placed_strip() {
    let mut prj = demo_project();
    let (ei, id) = prj.layout.find_device("-X1").map(|(e, it)| (e, it.id)).unwrap();
    let length = strip_length(&prj, "-X1");
    prj.layout.enclosures[ei].items.iter_mut().find(|i| i.id == id).unwrap().w = length;
    let two = terminals(&prj, "-X1").into_iter().find(|t| t.key == "2").unwrap();
    // Terminal 2 on level 2 of the block of 1: one block less, the strip one terminal shorter.
    crate::panel::refitting(&mut prj, "-X1", |prj| set_level(prj, "-X1", &two, 2)).unwrap();
    let w = prj.layout.enclosures[ei].item(id).unwrap().w;
    assert!((length - w - TERMINAL_WIDTH).abs() < 0.01, "{w} {length}");
}

#[test]
fn a_block_moves_up_and_down_as_a_whole() {
    let mut prj = stacked();
    let keys = |prj: &Project| terminals(prj, "-X1").into_iter().map(|t| t.key).collect::<Vec<_>>();
    // Terminal 2, after the three levels of 1, one place up: before the whole block.
    move_terminal(&mut prj, "-X1", 3, true);
    assert_eq!(keys(&prj), ["2", "1", "1@2", "1@3", "3", "PE"]);
    // Any level of block 1 moves it down past 3.
    move_terminal(&mut prj, "-X1", 2, false);
    assert_eq!(keys(&prj), ["2", "3", "1", "1@2", "1@3", "PE"]);
}

#[test]
fn a_level_taken_by_another_symbol_is_refused() {
    let mut prj = stacked();
    let data = prj.strips.entry("-X1".into()).or_default();
    data.jumpers.insert("1".into(), 5);
    data.jumpers.insert("1@2".into(), 4);
    let before = prj.clone();
    let second = terminals(&prj, "-X1").into_iter().find(|t| t.key == "1@2").unwrap();
    // Level 1 is terminal 1 already: refused, nothing changes, no jumper is lost.
    let err = set_symbol_level(&mut prj, "-X1", second.page, second.sym, 1).unwrap_err();
    assert!(err.contains("terminal 1 exists already"), "{err}");
    assert_eq!(prj, before);
    assert_eq!(blocks(&prj), [vec!["1", "1@2", "1@3"], vec!["2"], vec!["3"], vec!["PE"]]);
    // A free level is fine, and the jumper goes along.
    set_symbol_level(&mut prj, "-X1", second.page, second.sym, 4).unwrap();
    assert_eq!(prj.strips["-X1"].jumpers.get("1@4"), Some(&4));
}

#[test]
fn a_symbol_level_under_a_level_of_the_strip_is_refused() {
    // Designation 3 on level 2 by the strip (and drawn twice): a level on one of its
    // symbols, also level 1, is refused with the place its level comes from.
    let mut prj = demo_project();
    second_two(&mut prj);
    let three = terminals(&prj, "-X1").into_iter().find(|t| t.label == "3").unwrap();
    set_designation_level(&mut prj, "-X1", "3", 2).unwrap();
    let before = prj.clone();
    for level in [1, 3] {
        let err = set_symbol_level(&mut prj, "-X1", three.page, three.sym, level).unwrap_err();
        assert!(err.contains("terminal 3 has its level from the strip"), "{err}");
    }
    assert_eq!(prj, before);
    // Level 1 for the designation puts it back on a block of its own.
    set_designation_level(&mut prj, "-X1", "3", 1).unwrap();
    assert_eq!(terminals(&prj, "-X1").into_iter().find(|t| t.label == "3").unwrap().level, 1);
}

#[test]
fn a_designation_with_an_at_sign_is_no_level() {
    // Terminal 3 is called L@2: a designation, not level 2 of L.
    let mut prj = demo_project();
    let three = terminals(&prj, "-X1").into_iter().find(|t| t.label == "3").unwrap();
    prj.pages[three.page].symbols[three.sym].label = "L@2".into();
    let data = prj.strips.entry("-X1".into()).or_default();
    data.jumpers.insert("1".into(), 6);
    data.jumpers.insert("L@2".into(), 6);
    let j = strip_jumpers(&prj, "-X1").into_iter().find(|j| j.number == 6).unwrap();
    assert_eq!(j.level, 1);
    assert_ne!(j.problem, Some(JumperProblem::DifferentLevels));
    // Renumbering leaves it as it is.
    renumber(&mut prj, "-X1");
    assert_eq!(prj.strips["-X1"].jumpers.get("L@2"), Some(&6));
}

/// The demo with a second symbol of terminal 2 of -X1; returns its place.
fn second_two(prj: &mut Project) -> (usize, usize) {
    let t = terminals(prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    let mut b = prj.pages[t.page].symbols[t.sym].clone();
    b.id = prj.new_id();
    b.pos.x += 200.0;
    prj.pages[t.page].symbols.push(b);
    (t.page, prj.pages[t.page].symbols.len() - 1)
}

#[test]
fn the_two_places_of_levels_are_not_mixed() {
    // Designation 2 on level 2 by the strip: a level on a symbol of 2 is refused, by the
    // properties and by the API alike (the strip window and the properties both set it
    // by the strip instead, see `set_level`).
    let mut prj = demo_project();
    let (page, b) = second_two(&mut prj);
    set_designation_level(&mut prj, "-X1", "2", 2).unwrap();
    let err = set_symbol_level(&mut prj, "-X1", page, b, 3).unwrap_err();
    assert!(err.contains("terminal 2 has its level from the strip"), "{err}");
    assert_eq!(prj.pages[page].symbols[b].level, None);
    // Levels on the symbols: a level of the strip for the designation is refused.
    let mut prj = demo_project();
    let (page, b) = second_two(&mut prj);
    set_symbol_level(&mut prj, "-X1", page, b, 2).unwrap();
    let err = set_designation_level(&mut prj, "-X1", "2", 3).unwrap_err();
    assert!(err.contains("terminal 2 has its levels on its symbols"), "{err}");
    assert!(!prj.strips.get("-X1").is_some_and(|d| d.levels.contains_key("2")));
    // A project file that mixes them is reported.
    prj.strips.entry("-X1".into()).or_default().levels.insert("2".into(), 2);
    let problems = level_problems(&prj, "-X1");
    assert!(problems.iter().any(|p| p == "-X1: terminal 2 has levels both from the strip and on its symbols"), "{problems:?}");
}

#[test]
fn the_strip_window_and_the_properties_set_a_level_alike() {
    // Designation 2 on level 2 by the strip: both front ends call `set_level`, which
    // keeps the level of the strip; a single terminal without levels gets one by the
    // strip too, a designation drawn twice gets them on its symbols.
    let mut prj = demo_project();
    set_designation_level(&mut prj, "-X1", "2", 2).unwrap();
    let two = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    set_level(&mut prj, "-X1", &two, 3).unwrap();
    assert_eq!((prj.strips["-X1"].levels.get("2"), prj.pages[two.page].symbols[two.sym].level), (Some(&3), None));
    // A designation drawn twice without levels (an older project) gets its level by the
    // strip, for both symbols, as before.
    let mut prj = demo_project();
    let (page, b) = second_two(&mut prj);
    let copy = terminals(&prj, "-X1").into_iter().find(|t| (t.page, t.sym) == (page, b)).unwrap();
    set_level(&mut prj, "-X1", &copy, 2).unwrap();
    assert_eq!((prj.pages[page].symbols[b].level, prj.strips["-X1"].levels.get("2")), (None, Some(&2)));
    assert_eq!(terminals(&prj, "-X1").iter().filter(|t| t.label == "2").map(|t| t.level).collect::<Vec<_>>(), [2, 2]);
    // With a level on one of its symbols, the next one goes on the symbol too.
    let mut prj = demo_project();
    let (page, b) = second_two(&mut prj);
    let first = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2" && (t.page, t.sym) != (page, b)).unwrap();
    set_symbol_level(&mut prj, "-X1", first.page, first.sym, 3).unwrap();
    let copy = terminals(&prj, "-X1").into_iter().find(|t| (t.page, t.sym) == (page, b)).unwrap();
    set_level(&mut prj, "-X1", &copy, 2).unwrap();
    assert_eq!(prj.pages[page].symbols[b].level, Some(2));
}

#[test]
fn a_key_change_is_one_step() {
    // Terminal 2 with jumper 5 becomes 3@2 while 3 exists: the jumper goes to 3@2.
    let mut prj = demo_project();
    set_jumper(&mut prj, "-X1", "2", 5);
    let two = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    assert!(set_key(&mut prj, "-X1", two.id, "3@2").unwrap());
    assert_eq!(prj.strips["-X1"].jumpers.iter().map(|(k, j)| (k.as_str(), *j)).collect::<Vec<_>>(), [("3@2", 5)]);
    // A key another symbol has is refused before anything changes.
    let mut prj = demo_project();
    let (page, b) = second_two(&mut prj);
    prj.pages[page].symbols[b].label = "3".into();
    prj.pages[page].symbols[b].level = Some(2);
    set_jumper(&mut prj, "-X1", "2", 5);
    let two = terminals(&prj, "-X1").into_iter().find(|t| t.key == "2").unwrap();
    let before = prj.clone();
    assert!(set_key(&mut prj, "-X1", two.id, "3@2").is_err());
    assert_eq!(prj, before);
    // A level on a designation with a level of the strip, too.
    set_designation_level(&mut prj, "-X1", "1", 2).unwrap();
    let before = prj.clone();
    assert!(set_key(&mut prj, "-X1", two.id, "1@3").is_err());
    assert_eq!(prj, before);
}

#[test]
fn one_level_of_a_block_taken_twice_is_reported() {
    // Terminal 2 on level 2 of its own block by its symbol, 3 on level 2 by the strip,
    // which puts it on the block before it: block 2 has two terminals on level 2.
    let mut prj = demo_project();
    let two = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    prj.pages[two.page].symbols[two.sym].level = Some(2);
    prj.strips.entry("-X1".into()).or_default().levels.insert("3".into(), 2);
    let problems = level_problems(&prj, "-X1");
    assert!(problems.iter().any(|p| p == "-X1: block 2 has two terminals on level 2"), "{problems:?}");
}

#[test]
fn levels_out_of_range_are_reported_and_not_split() {
    // A level of 12 in a project file is reported.
    let mut prj = demo_project();
    let two = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    prj.pages[two.page].symbols[two.sym].level = Some(12);
    assert!(level_problems(&prj, "-X1").iter().any(|p| p == "-X1: terminal 2 has a level in the project file that is not 1 to 9; it counts as no level"));
    let t = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    assert_eq!((t.key.as_str(), t.level), ("2", 1), "it counts as no level");
    // A jumper key ending in @12 is no level: renumbering leaves it whole.
    let mut prj = demo_project();
    for (old, new) in [("1", "4"), ("2", "5"), ("3", "6")] {
        let t = terminals(&prj, "-X1").into_iter().find(|t| t.label == old).unwrap();
        prj.pages[t.page].symbols[t.sym].label = new.into();
    }
    prj.strips.entry("-X1".into()).or_default().jumpers.insert("5@12".into(), 4);
    renumber(&mut prj, "-X1");
    assert_eq!(prj.strips["-X1"].jumpers.get("5@12"), Some(&4));
}

#[test]
fn keys_typed_by_hand() {
    assert_eq!(parse_key("3@2"), ("3", Some(2)));
    assert_eq!(parse_key("3@9"), ("3", Some(9)));
    assert_eq!(parse_key("3"), ("3", None));
    assert_eq!(parse_key("3@1"), ("3", Some(1)), "level 1: no level of its own");
    // Only @1 to @9 right after a designation is a level; the rest is a designation.
    for literal in ["L@A", "X@0", "1@0", "3@", "@2", "3@12", "3@02", "3@300"] {
        assert_eq!(parse_key(literal), (literal, None), "{literal}");
    }
}

#[test]
fn a_strip_without_levels_on_its_symbols_moves_terminals_as_before() {
    // Terminal 2 on level 2 by the strip: moving 3 up swaps it with 2, as it always did,
    // and 2 then sits on the block of 3.
    let mut prj = demo_project();
    prj.strips.entry("-X1".into()).or_default().levels.insert("2".into(), 2);
    let three = terminals(&prj, "-X1").iter().position(|t| t.label == "3").unwrap();
    move_terminal(&mut prj, "-X1", three, true);
    assert_eq!(blocks(&prj), [vec!["1"], vec!["3", "2"], vec!["PE"]]);
}

#[test]
fn a_jumper_on_a_key_no_terminal_has_takes_the_level_of_the_strip() {
    // 9@3 is placed nowhere: as before, its level comes from the strip (1), so a
    // jumper with terminal 1 is no jumper across levels.
    let mut prj = demo_project();
    let data = prj.strips.entry("-X1".into()).or_default();
    data.jumpers.insert("1".into(), 6);
    data.jumpers.insert("2".into(), 6);
    data.jumpers.insert("9@3".into(), 6);
    let j = strip_jumpers(&prj, "-X1").into_iter().find(|j| j.number == 6).unwrap();
    assert_ne!(j.problem, Some(JumperProblem::DifferentLevels));
}

#[test]
fn level_zero_or_one_in_a_project_file_is_no_level() {
    let mut prj = demo_project();
    prj.strips.entry("-X1".into()).or_default().levels.insert("2".into(), 2);
    let json = prj.to_json();
    let t = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    let id = prj.pages[t.page].symbols[t.sym].id;
    // Write `"level": 0` into the symbol of terminal 2.
    let mut v: serde_json::Value = serde_json::from_str(&json).unwrap();
    for s in v["pages"].as_array_mut().unwrap().iter_mut().flat_map(|p| p["symbols"].as_array_mut().unwrap().iter_mut()) {
        if s["id"] == id {
            s["level"] = serde_json::json!(1);
        }
    }
    let loaded = Project::from_json(&v.to_string()).unwrap();
    let t = terminals(&loaded, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    assert_eq!((loaded.pages[t.page].symbols[t.sym].level, t.level), (None, 2));
}

#[test]
fn labels_that_are_no_keys_stay_as_they_are() {
    // An older label such as X@0 or 1@0 is a designation as it is, also through set_key.
    let mut prj = demo_project();
    let two = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    for label in ["X@0", "1@0", "3@"] {
        assert!(set_key(&mut prj, "-X1", two.id, label).unwrap());
        let s = &prj.pages[two.page].symbols[two.sym];
        assert_eq!((s.label.as_str(), s.level, s.terminal_key()), (label, None, label.to_string()));
    }
}

#[test]
fn a_bare_designation_is_the_label_alone() {
    // A bare number of a terminal without a level of its own sets the designation as it
    // always did: its jumper and the strip stay as they are.
    let mut prj = demo_project();
    prj.strips.entry("-X1".into()).or_default().jumpers.insert("3".into(), 4);
    let three = terminals(&prj, "-X1").into_iter().find(|t| t.label == "3").unwrap();
    let data = prj.strips["-X1"].clone();
    assert!(set_key(&mut prj, "-X1", three.id, "7").unwrap());
    assert_eq!(prj.pages[three.page].symbols[three.sym].label, "7");
    assert_eq!(prj.strips["-X1"], data);
}

#[test]
fn a_bare_designation_takes_a_level_of_its_own_back_to_one() {
    // What is shown is the key: 1@3 written as 7 is 7 on level 1, its jumper with it.
    let mut prj = stacked();
    prj.strips.entry("-X1".into()).or_default().jumpers.insert("1@3".into(), 4);
    let top = terminals(&prj, "-X1").into_iter().find(|t| t.key == "1@3").unwrap();
    assert!(set_key(&mut prj, "-X1", top.id, "7").unwrap());
    let s = &prj.pages[top.page].symbols[top.sym];
    assert_eq!((s.label.as_str(), s.level), ("7", None));
    assert_eq!(prj.strips["-X1"].jumpers.get("7"), Some(&4));
}

#[test]
fn a_level_a_terminal_has_already_is_nothing_to_do() {
    // Terminal 2 on level 2 by the strip: level 2 asked for its symbol changes nothing
    // and is no error; another level is refused with the reason.
    let mut prj = demo_project();
    set_designation_level(&mut prj, "-X1", "2", 2).unwrap();
    let two = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    let before = prj.clone();
    set_symbol_level(&mut prj, "-X1", two.page, two.sym, 2).unwrap();
    assert_eq!(prj, before);
    assert!(set_symbol_level(&mut prj, "-X1", two.page, two.sym, 1).is_err());
}

#[test]
fn a_designation_another_terminal_has_is_taken_as_before() {
    // Without levels, renaming to an existing designation works as it always did; the
    // check reports the designation used twice.
    let mut prj = demo_project();
    let two = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    assert!(set_key(&mut prj, "-X1", two.id, "3").unwrap());
    let an = crate::analysis::Analysis::checked(&prj);
    assert!(an.issues.iter().any(|i| i.message().contains("designation '3' used more than once")));
}

#[test]
fn renaming_in_older_projects_is_as_before() {
    // p7: terminal 2 on level 2 by the strip renamed to 3 through the front ends' call:
    // the label alone, the level of the strip stays with designation 2.
    let mut prj = demo_project();
    prj.strips.entry("-X1".into()).or_default().levels.insert("2".into(), 2);
    let two = terminals(&prj, "-X1")[1].clone();
    assert!(crate::panel::set_terminal_key(&mut prj, "-X1", two.id, "3").unwrap());
    assert_eq!(prj.strips["-X1"].levels.iter().map(|(k, l)| (k.as_str(), *l)).collect::<Vec<_>>(), [("2", 2)]);
    assert_eq!(prj.pages[two.page].symbols[two.sym].label, "3");
    // p8: 1 and 2 swapped the same way: the level of the strip stays with designation 2.
    let mut prj = demo_project();
    prj.strips.entry("-X1".into()).or_default().levels.insert("2".into(), 2);
    let list = terminals(&prj, "-X1");
    crate::panel::set_terminal_key(&mut prj, "-X1", list[0].id, "2").unwrap();
    crate::panel::set_terminal_key(&mut prj, "-X1", list[1].id, "1").unwrap();
    assert_eq!(prj.strips["-X1"].levels.get("2"), Some(&2));
    let level_of = |id: u64| terminals(&prj, "-X1").into_iter().find(|t| t.id == id).unwrap().level;
    assert_eq!((level_of(list[0].id), level_of(list[1].id)), (2, 1), "the level follows the designation");
}

#[test]
fn levels_out_of_range_in_a_file_load_as_no_level() {
    // A level of -3, 1000 or 2.5 in a project file loads, counts as no level and is reported.
    for raw in ["-3", "1000", "2.5", "\"x\""] {
        let mut v: serde_json::Value = serde_json::from_str(&demo_project().to_json()).unwrap();
        let prj = demo_project();
        let t = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
        let id = prj.pages[t.page].symbols[t.sym].id;
        for s in v["pages"].as_array_mut().unwrap().iter_mut().flat_map(|p| p["symbols"].as_array_mut().unwrap().iter_mut()) {
            if s["id"] == id {
                s["level"] = serde_json::from_str(raw).unwrap();
            }
        }
        let loaded = Project::from_json(&v.to_string()).unwrap_or_else(|e| panic!("{raw}: {e}"));
        let t = terminals(&loaded, "-X1").into_iter().find(|t| t.label == "2").unwrap();
        assert_eq!((t.key.as_str(), t.level), ("2", 1), "{raw}");
        assert!(level_problems(&loaded, "-X1").iter().any(|p| p.contains("terminal 2 has a level in the project file")), "{raw}");
    }
}

#[test]
fn a_key_typed_in_steps_cannot_pass_a_level_of_the_strip() {
    // p1: terminal 3 on level 2 by the strip. The window renames at every key: 3@ first,
    // which keeps the level of the strip with 3, so that 3@2 after it is refused as a
    // level given at once is.
    let mut prj = demo_project();
    prj.strips.entry("-X1".into()).or_default().levels.insert("3".into(), 2);
    let t = terminals(&prj, "-X1").into_iter().find(|t| t.label == "3").unwrap();
    assert!(set_key(&mut prj.clone(), "-X1", t.id, "3@2").is_err());
    relabel(&mut prj, "-X1", t.page, t.sym, "3@").unwrap();
    assert_eq!(prj.strips["-X1"].levels.iter().map(|(k, l)| (k.as_str(), *l)).collect::<Vec<_>>(), [("3", 2)]);
    relabel(&mut prj, "-X1", t.page, t.sym, "3").unwrap();
    assert!(set_key(&mut prj, "-X1", t.id, "3@2").is_err());
}

#[test]
fn an_older_strip_with_two_levels_on_one_block_is_reported() {
    // p5: 2 and 3 both on level 2 by the strip: both join the block of 1, a warning that
    // older projects get too.
    let mut prj = demo_project();
    let data = prj.strips.entry("-X1".into()).or_default();
    data.levels.insert("2".into(), 2);
    data.levels.insert("3".into(), 2);
    assert!(level_problems(&prj, "-X1").iter().any(|p| p == "-X1: block 1 has two terminals on level 2"));
}

#[test]
fn a_level_of_the_strip_after_a_block_drawn_only_on_upper_levels() {
    // p6: 2 only on level 2 by its symbol, 3 on level 3 by the strip: 3 joins block 2,
    // whose levels 2 and 3 are taken once each, and moving 3 moves that block.
    let mut prj = demo_project();
    let two = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    set_key(&mut prj, "-X1", two.id, "2@2").unwrap();
    prj.strips.entry("-X1".into()).or_default().levels.insert("3".into(), 3);
    assert_eq!(blocks(&prj), [vec!["1"], vec!["2@2", "3"], vec!["PE"]]);
    assert!(!level_problems(&prj, "-X1").iter().any(|p| p.contains("two terminals")), "{:?}", level_problems(&prj, "-X1"));
    let i = terminals(&prj, "-X1").iter().position(|t| t.label == "3").unwrap();
    move_terminal(&mut prj, "-X1", i, true);
    assert_eq!(blocks(&prj), [vec!["2@2", "3"], vec!["1"], vec!["PE"]]);
}

#[test]
fn odd_levels_in_a_file_load_and_save() {
    // p8: what a project file may hold as the level of a terminal symbol.
    let prj = demo_project();
    let t = terminals(&prj, "-X1").into_iter().find(|t| t.label == "1").unwrap();
    let json = prj.to_json();
    // (raw, level after loading, own level, reported, level after saving and loading again)
    type Case = (&'static str, Option<u8>, Option<u8>, bool, Option<u8>);
    let cases: [Case; 10] = [
        ("0", None, None, false, None),
        ("1", None, None, false, None),
        ("null", None, None, false, None),
        ("2.0", Some(2), Some(2), false, Some(2)),
        ("10", Some(10), None, true, Some(10)),
        ("-3", Some(255), None, true, None),
        ("300", Some(255), None, true, None),
        ("2.5", Some(255), None, true, None),
        ("\"2\"", Some(255), None, true, None),
        ("true", Some(255), None, true, None),
    ];
    for (raw, level, own, reported, again) in cases {
        let mut v: serde_json::Value = serde_json::from_str(&json).unwrap();
        v["pages"][t.page]["symbols"][t.sym]["level"] = serde_json::from_str(raw).unwrap();
        let loaded = Project::from_json(&v.to_string()).unwrap_or_else(|e| panic!("{raw}: {e}"));
        let s = &loaded.pages[t.page].symbols[t.sym];
        assert_eq!((s.level, s.own_level()), (level, own), "{raw}");
        assert_eq!(level_problems(&loaded, "-X1").iter().any(|p| p.contains("in the project file")), reported, "{raw}");
        let back = Project::from_json(&loaded.to_json()).unwrap();
        assert_eq!(back.pages[t.page].symbols[t.sym].level, again, "{raw}");
    }
}

#[test]
fn a_key_for_a_symbol_not_on_the_strip_says_why() {
    let mut prj = demo_project();
    let err = set_key(&mut prj, "-X1", 999_999, "3@2").unwrap_err();
    assert!(err.contains("No terminal 999999 on strip -X1"), "{err}");
}

#[test]
fn a_designation_left_behind_keeps_no_level_of_the_strip() {
    // probe b: terminal 3 on level 2 by the strip becomes 5@2; designation 3 is gone and
    // with it its level of the strip, so 2 renamed to 3 later is on level 1.
    let mut prj = demo_project();
    prj.strips.entry("-X1".into()).or_default().levels.insert("3".into(), 2);
    let three = terminals(&prj, "-X1").into_iter().find(|t| t.label == "3").unwrap();
    // 3 has its level from the strip: a level on the symbol is refused first.
    assert!(set_key(&mut prj.clone(), "-X1", three.id, "3@3").is_err());
    set_designation_level(&mut prj, "-X1", "3", 1).unwrap();
    prj.strips.get_mut("-X1").unwrap().levels.insert("3".into(), 2);
    let mut moved = prj.clone();
    moved.strips.get_mut("-X1").unwrap().levels.clear();
    moved.strips.get_mut("-X1").unwrap().levels.insert("3".into(), 2);
    set_key(&mut moved, "-X1", three.id, "5@2").unwrap();
    assert!(!moved.strips["-X1"].levels.contains_key("3"), "{:?}", moved.strips["-X1"].levels);
    let two = terminals(&moved, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    set_key(&mut moved, "-X1", two.id, "3").unwrap();
    assert_eq!(terminals(&moved, "-X1").into_iter().find(|t| t.id == two.id).unwrap().level, 1);
}

#[test]
fn the_window_rename_leaves_what_other_symbols_keep() {
    // probe c: 3 and a copy on level 2, the order 3, 1, 2, PE. Renaming the copy to 9
    // keeps 3 where it is in the order and puts 9 after it.
    let mut prj = demo_project();
    let t3 = terminals(&prj, "-X1").into_iter().find(|t| t.label == "3").unwrap();
    let mut up = prj.pages[t3.page].symbols[t3.sym].clone();
    up.id = prj.new_id();
    up.pos.x += 200.0;
    up.level = Some(2);
    let id = up.id;
    prj.pages[t3.page].symbols.push(up);
    let data = prj.strips.entry("-X1".into()).or_default();
    data.order = vec!["3".into(), "1".into(), "2".into(), "PE".into()];
    data.jumpers.insert("3@2".into(), 6);
    let t = terminals(&prj, "-X1").into_iter().find(|t| t.id == id).unwrap();
    relabel(&mut prj, "-X1", t.page, t.sym, "9").unwrap();
    assert_eq!(prj.strips["-X1"].order, ["3", "9", "1", "2", "PE"]);
    assert_eq!(terminals(&prj, "-X1").iter().map(|t| t.key.clone()).collect::<Vec<_>>(), ["3", "9@2", "1", "2", "PE"]);
    assert_eq!(prj.strips["-X1"].jumpers.get("9@2"), Some(&6));
}

#[test]
fn level_one_for_a_terminal_on_a_level_of_the_strip_is_the_strips() {
    // X@1 or 3@1 for terminal 3 on level 2 by the strip is refused with the reason
    // instead of taking the level of the strip along to X.
    let mut prj = demo_project();
    prj.strips.entry("-X1".into()).or_default().levels.insert("3".into(), 2);
    let three = terminals(&prj, "-X1").into_iter().find(|t| t.label == "3").unwrap();
    let before = prj.clone();
    for key in ["X@1", "3@1"] {
        let err = set_key(&mut prj, "-X1", three.id, key).unwrap_err();
        assert!(err.contains("has its level from the strip"), "{key}: {err}");
    }
    assert_eq!(prj, before);
}

#[test]
fn the_window_and_the_command_line_set_a_key_drawn_twice_alike() {
    // 1 drawn twice and 1@3: level 2 for a row of 1 goes to both symbols of key 1.
    let mut prj = stacked();
    let second = terminals(&prj, "-X1").into_iter().find(|t| t.key == "1@2").unwrap();
    prj.pages[second.page].symbols[second.sym].level = None;
    let first = terminals(&prj, "-X1").into_iter().find(|t| t.key == "1").unwrap();
    set_level(&mut prj, "-X1", &first, 2).unwrap();
    let keys: Vec<String> = terminals(&prj, "-X1").into_iter().filter(|t| t.label == "1").map(|t| t.key).collect();
    assert_eq!(keys, ["1@2", "1@2", "1@3"]);
}

#[test]
fn moving_a_block_with_a_level_of_the_strip_on_it() {
    // probe k: 1 with a copy on level 2 by its symbol, 3 on level 2 by the strip, which
    // puts it on block 2. Moving 3 up moves block 2 past block 1 whole.
    let mut prj = demo_project();
    let t1 = terminals(&prj, "-X1").into_iter().find(|t| t.label == "1").unwrap();
    let mut up = prj.pages[t1.page].symbols[t1.sym].clone();
    up.id = prj.new_id();
    up.pos.x += 200.0;
    up.level = Some(2);
    prj.pages[t1.page].symbols.push(up);
    prj.strips.entry("-X1".into()).or_default().levels.insert("3".into(), 2);
    assert_eq!(blocks(&prj), [vec!["1", "1@2"], vec!["2", "3"], vec!["PE"]]);
    let i = terminals(&prj, "-X1").iter().position(|t| t.label == "3").unwrap();
    move_terminal(&mut prj, "-X1", i, true);
    assert_eq!(blocks(&prj), [vec!["2", "3"], vec!["1", "1@2"], vec!["PE"]]);
}

#[test]
fn renumbering_a_block_drawn_only_on_upper_levels() {
    // probe r: 10, 20 only on level 2, 30; jumpers on 20@2 and 30. Renumbered 1, 2@2, 3,
    // the jumpers with them.
    let mut prj = demo_project();
    let t2 = terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    prj.pages[t2.page].symbols[t2.sym].level = Some(2);
    for t in terminals(&prj, "-X1") {
        let s = &mut prj.pages[t.page].symbols[t.sym];
        if s.label != "PE" {
            s.label = (s.label.parse::<u32>().unwrap() * 10).to_string();
        }
    }
    prj.strips.entry("-X1".into()).or_default().jumpers = [("20@2".to_string(), 3), ("30".to_string(), 3)].into_iter().collect();
    renumber(&mut prj, "-X1");
    assert_eq!(terminals(&prj, "-X1").iter().map(|t| t.key.clone()).collect::<Vec<_>>(), ["1", "2@2", "3", "PE"]);
    assert_eq!(prj.strips["-X1"].jumpers.iter().map(|(k, j)| (k.as_str(), *j)).collect::<Vec<_>>(), [("2@2", 3), ("3", 3)]);
}

#[test]
fn the_window_rename_of_a_level_of_its_own_is_checked() {
    // 1@2 renamed to 3 in the window, where 3 has its level from the strip: refused, as
    // set_key refuses 3@2.
    let mut prj = stacked();
    set_designation_level(&mut prj, "-X1", "3", 2).unwrap();
    let up = terminals(&prj, "-X1").into_iter().find(|t| t.key == "1@2").unwrap();
    let before = prj.clone();
    assert!(relabel(&mut prj, "-X1", up.page, up.sym, "3").is_err());
    assert_eq!(prj, before);
}

#[test]
fn the_window_renames_a_terminal_without_a_level_as_it_always_did() {
    // Terminal 3 drawn twice with jumper 5 and level 2 by the strip, 7 with jumper 6:
    // renaming one 3 to 7 moves jumper and level of the strip to 7, over 7's jumper.
    let mut prj = demo_project();
    let t3 = terminals(&prj, "-X1").into_iter().find(|t| t.label == "3").unwrap();
    let mut twin = prj.pages[t3.page].symbols[t3.sym].clone();
    twin.id = prj.new_id();
    prj.pages[t3.page].symbols.push(twin);
    let data = prj.strips.entry("-X1".into()).or_default();
    data.jumpers.insert("3".into(), 5);
    data.jumpers.insert("7".into(), 6);
    data.levels.insert("3".into(), 2);
    relabel(&mut prj, "-X1", t3.page, t3.sym, "7").unwrap();
    let data = &prj.strips["-X1"];
    assert_eq!(data.jumpers.iter().map(|(k, j)| (k.as_str(), *j)).collect::<Vec<_>>(), [("7", 5)]);
    assert_eq!(data.levels.iter().map(|(k, l)| (k.as_str(), *l)).collect::<Vec<_>>(), [("7", 2)]);
}

#[test]
fn the_window_rename_leaves_the_place_of_a_designation_another_symbol_keeps() {
    // 1 and 1@2 with the order stored: renaming the lower 1 to 77 leaves 1@2 where 1 was
    // and gives 77 a place of its own after it, instead of sending 1@2 behind PE.
    let mut prj = demo_project();
    on_levels(&mut prj, "1", None, &[2]);
    let mut order: Vec<String> = terminals(&prj, "-X1").into_iter().map(|t| t.label).collect();
    order.dedup();
    prj.strips.entry("-X1".into()).or_default().order = order;
    let bottom = terminals(&prj, "-X1").into_iter().find(|t| t.key == "1").unwrap();
    relabel(&mut prj, "-X1", bottom.page, bottom.sym, "77").unwrap();
    assert_eq!(prj.strips["-X1"].order, ["1", "77", "2", "3", "PE"]);
    assert_eq!(blocks(&prj), [vec!["1@2"], vec!["77"], vec!["2"], vec!["3"], vec!["PE"]]);
}

#[test]
fn a_terminal_with_a_level_of_its_own_moves_to_a_strip_only_where_it_fits() {
    // 1@2 of -X1 to strip -X2 where 1 has its level from the strip: refused.
    let mut prj = stacked();
    prj.strips.entry("-X2".into()).or_default().levels.insert("1".into(), 3);
    let up = terminals(&prj, "-X1").into_iter().find(|t| t.key == "1@2").unwrap();
    assert!(check_strip_change(&prj, up.page, up.sym, "-X2").is_err());
    assert!(check_strip_change(&prj, up.page, up.sym, "-X3").is_ok());
    let plain = terminals(&prj, "-X1").into_iter().find(|t| t.key == "2").unwrap();
    assert!(check_strip_change(&prj, plain.page, plain.sym, "-X2").is_ok(), "without a level of its own as before");
}

/// A busbar touches every terminal it lies on: it cannot skip one (review R13); its part
/// (tech data `Busbar` of the terminal part) is in the bill of materials by its length.
#[test]
fn busbars_skip_no_terminal_and_are_counted_by_length() {
    let mut prj = demo_project();
    let p = prj.parts.iter_mut().find(|p| p.number == "GEN.TB-2.5").unwrap();
    p.tech_data.push_str("\nBusbar: GEN.TB-BUSBAR-10X3");
    jumper(&mut prj, 1, &["1", "3"]);
    prj.strips.get_mut("-X1").unwrap().jumper_kinds.insert(1, JumperKind::Busbar);
    let j = &strip_jumpers(&prj, "-X1")[0];
    assert_eq!(j.problem, Some(JumperProblem::Skips(vec!["2".into()])));
    let an = crate::analysis::Analysis::checked(&prj);
    assert!(an.issues.iter().any(|i| i.message().contains("busbar 1 passes terminals 2")), "reported by the check");
    jumper(&mut prj, 1, &["1", "2", "3"]);
    let j = &strip_jumpers(&prj, "-X1")[0];
    assert_eq!((j.problem.clone(), j.part.as_str()), (None, "GEN.TB-BUSBAR-10X3"));
    assert!((j.length - 3.0 * 5.2).abs() < 0.01, "three terminals 5.2 mm wide: {}", j.length);
    let an = crate::analysis::Analysis::checked(&prj);
    let bom = an.report(&prj, ReportKind::BillOfMaterials).unwrap();
    let row = bom.rows.iter().find(|r| r[3] == "GEN.TB-BUSBAR-10X3").expect("busbar in the bill of materials");
    assert!(row[1] == "0.02" && row[2] == "m", "metres: {row:?}");
}

/// Jumpers are numbered 1 … n in strip order on request; their kinds go with them.
#[test]
fn jumpers_are_renumbered_in_strip_order() {
    let mut prj = demo_project();
    jumper(&mut prj, 7, &["2", "3"]);
    jumper(&mut prj, 4, &["1"]);
    prj.strips.get_mut("-X1").unwrap().jumpers.insert("PE".into(), 4);
    prj.strips.get_mut("-X1").unwrap().jumper_kinds.insert(7, JumperKind::Wire);
    assert_eq!(renumber_jumpers(&mut prj, "-X1"), 2);
    let d = &prj.strips["-X1"];
    assert_eq!((d.jumpers["1"], d.jumpers["2"], d.jumpers["3"], d.jumpers["PE"]), (1, 2, 2, 1));
    assert_eq!(d.jumper_kinds.get(&2), Some(&JumperKind::Wire));
    assert_eq!(renumber_jumpers(&mut prj, "-X1"), 0, "already in order");
}
