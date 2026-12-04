use super::*;
use openecraft_core::netlist::Netlist;
use openecraft_core::simulation::{Circuit, Run};

/// The texts drawn.
fn drawn(mut content: impl FnMut(&mut egui::Ui)) -> Vec<String> {
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| content(ui));
    out.textures_delta.clear();
    out.shapes.iter().filter_map(|s| if let egui::Shape::Text(t) = &s.shape { Some(t.galley.text().to_string()) } else { None }).collect()
}

#[test]
fn a_page_that_shows_a_simulation_cannot_be_edited() {
    let prj = openecraft_core::sample::demo_project();
    let nl = Netlist::build(&prj, true);
    let run = Run::new(Circuit::build(&prj, &nl));
    let page = prj.pages.iter().position(|p| p.symbols.iter().any(|s| s.tag.ends_with("-K1"))).expect("page");
    let mut editor = Editor::default();
    editor.selection.insert(prj.pages[page].symbols[0].id);
    editor.show_live(None, 0.5);
    assert!(!editor.read_only && editor.live.is_none() && !editor.selection.is_empty());
    editor.show_live(Some(live::page(&run, &prj, &nl, page)), 0.5);
    assert!(editor.read_only && editor.live.is_some() && editor.selection.is_empty());
    assert!(editor.read_only_reason.starts_with("Simulation: click a push button"));
    assert_eq!(editor.live_phase, Some(0.5));
    // Nothing is under a pointer that is not on the page.
    assert_eq!(editor.hovered(&prj, page), None);
    let symbol = &prj.pages[page].symbols[0];
    editor.hover = Some(symbol.pos);
    assert_eq!(editor.hovered(&prj, page), editor.hit(&prj, page, symbol.pos));
}

#[test]
fn a_reading_lists_what_an_instrument_shows() {
    let reading = Reading { name: "-P1".into(), voltage: Some(24.0), current: Some(0.05), power: Some(1.2), works: Some(true), ..Default::default() };
    assert_eq!(drawn(|ui| reading_ui(ui, &reading)), ["-P1", "Voltage: 24 V DC", "Current: 0.05 A", "Power: 1.2 W", "Working"]);
    let reading = Reading { name: "W1".into(), ..Default::default() };
    assert_eq!(drawn(|ui| reading_ui(ui, &reading)), ["W1", "No voltage: no source reaches this wire"]);
    let reading = Reading { name: "-M1".into(), voltage: Some(400.0), alternating: true, forward: Some(false), fault: Some(Fault::Earth), ..Default::default() };
    assert_eq!(drawn(|ui| reading_ui(ui, &reading)), ["-M1", "Voltage: 400 V AC", "Turns in reverse", "Earth fault"]);
}

#[test]
fn a_cylinder_shows_its_position_under_the_pointer() {
    let reading = Reading { name: "-MM1".into(), position: Some(40.0), ..Default::default() };
    assert_eq!(drawn(|ui| reading_ui(ui, &reading)), ["-MM1", "Position: 40 %"]);
}

#[test]
fn a_cable_a_motor_and_a_hose_show_what_only_they_have() {
    let reading = Reading { name: "W1".into(), voltage: Some(22.5), current: Some(0.8), drop: Some((1.5, 6.25)), ..Default::default() };
    assert_eq!(drawn(|ui| reading_ui(ui, &reading)), ["W1", "Voltage: 22.5 V DC", "Current: 0.8 A", "Voltage drop: 1.5 V (6.25 %)"]);
    let reading = Reading { name: "-M1".into(), voltage: Some(400.0), alternating: true, speed: Some(50.2), forward: Some(true), ..Default::default() };
    assert_eq!(drawn(|ui| reading_ui(ui, &reading)), ["-M1", "Voltage: 400 V AC", "Speed: 50 %", "Turns forward"]);
    let reading = Reading { name: "H3".into(), pressure: Some(5.9), flow: Some(4.8), ..Default::default() };
    assert_eq!(drawn(|ui| reading_ui(ui, &reading)), ["H3", "Pressure: 5.9 bar", "Flow: 4.8 l/min"]);
    let reading = Reading { name: "-MM1".into(), position: Some(40.0), pressure: Some(6.0), flow: Some(4.8), velocity: Some(0.1), ..Default::default() };
    assert_eq!(drawn(|ui| reading_ui(ui, &reading)), ["-MM1", "Position: 40 %", "Pressure: 6 bar", "Flow: 4.8 l/min", "Piston speed: 0.1 m/s"]);
    let reading = Reading { name: "-QM1".into(), pressure: Some(6.0), flow: Some(0.0), actuated: Some(true), ..Default::default() };
    assert_eq!(drawn(|ui| reading_ui(ui, &reading)), ["-QM1", "Pressure: 6 bar", "Flow: 0 l/min", "Actuated"]);
}
