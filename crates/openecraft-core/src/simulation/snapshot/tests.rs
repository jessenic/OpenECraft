use super::*;
use crate::simulation::{scenario, Circuit};

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn relay() -> (Project, Analysis) {
    let prj = crate::sample::example("self_holding_relay").unwrap();
    let an = Analysis::with_builtin(&prj);
    (prj, an)
}

/// The page of the first symbol of a device.
fn page_of(run: &Run, tag: &str) -> usize {
    let c = run.circuit();
    c.elements[c.devices[c.find_device(tag).unwrap()].elements[0]].page
}

#[test]
fn a_page_is_drawn_with_the_live_state() {
    let (prj, an) = relay();
    let mut run = Run::new(Circuit::build(&prj, &an.netlist));
    let page = page_of(&run, "-K1");
    let plain = crate::svg::page_svg_with(&prj, &an, page);
    assert!(!plain.contains(&hex(live::LIVE)));
    let rest = page_svg(&run, &prj, &an, page);
    assert!(rest.contains(&hex(live::LIVE)) && rest.contains(&hex(live::WORKING)), "live wires, the lamp -P2 is lit at rest");
    let actuated = |svg: &str| svg.matches(&hex(live::ACTUATED)).count();
    let start = run.circuit().find_device("-S2").unwrap();
    run.operate(start, true);
    run.advance(0.5);
    let on = page_svg(&run, &prj, &an, page);
    assert!(actuated(&on) > actuated(&rest) && on.contains(&hex(live::WORKING)), "the relay and its contacts; the breaker is on at rest already");
    assert!(on.len() > rest.len(), "conducting paths and arrowheads are added");
}

#[test]
fn the_pdf_has_the_pages_chosen_in_the_colours_of_the_live_state() {
    let (prj, an) = relay();
    let run = Run::new(Circuit::build(&prj, &an.netlist));
    let page = page_of(&run, "-K1");
    let pdf = pages_pdf(&run, &prj, &an, &[page]);
    assert!(pdf.starts_with("%PDF-1.4") && pdf.contains("/Count 1"));
    assert_ne!(pdf, crate::pdf::document_pages(&prj, &an, &[page]));
}

#[test]
fn the_timing_diagram_names_the_devices_and_the_time() {
    let (prj, an) = relay();
    let mut rec = Recorder::default();
    let steps = scenario::parse("set -S2 on\nwait 0.5\nset -S2 off\nwait 0.5").unwrap();
    let outcome = scenario::play_with(Circuit::build(&prj, &an.netlist), &steps, &mut |run| {
        if rec.traces.is_empty() {
            rec = Recorder::states(run);
        } else {
            rec.sample(run);
        }
    });
    let k1 = outcome.run.circuit().find_device("-K1").unwrap();
    let trace = rec.traces.iter().find(|t| t.signal == trace::Signal::State(k1)).unwrap();
    assert_eq!(trace.points.len(), 2, "the relay picks up once and holds itself: {:?}", trace.points);
    assert!(trace.points[1].0 > 0.0 && trace.points[1].0 < 0.5, "at the time it picked up, not at the end of the wait");
    let svg = timing_svg(&rec, outcome.run.time());
    assert!(svg.starts_with("<svg") && svg.contains(">-K1<") && svg.contains("0.4 s"), "{svg}");
    assert!(svg.contains(&hex(live::ACTUATED)));
}
