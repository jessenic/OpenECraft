use super::*;
use crate::netlist::Netlist;
use crate::simulation::Circuit;

fn relay() -> Run {
    let prj = crate::sample::example("self_holding_relay").unwrap();
    Run::new(Circuit::build(&prj, &Netlist::build(&prj, true)))
}

fn points(rec: &Recorder, signal: Signal) -> &[(f64, f64)] {
    &rec.traces.iter().find(|t| t.signal == signal).unwrap().points
}

#[test]
fn a_trace_notes_a_value_when_it_changes() {
    let mut run = relay();
    let (k1, s2) = (run.circuit().find_device("-K1").unwrap(), run.circuit().find_device("-S2").unwrap());
    let mut rec = Recorder::states(&run);
    assert!(rec.has(Signal::State(k1)) && !rec.add(&run, Signal::State(k1)));
    assert!(rec.add(&run, Signal::Current(k1)));
    assert_eq!(rec.traces.last().unwrap().name, format!("I {}", run.circuit().devices[k1].tag));
    rec.sample(&run);
    assert!(rec.traces.iter().all(|t| t.points.len() == 1), "nothing changed");
    run.advance(0.1);
    run.operate(s2, true);
    rec.sample(&run);
    assert_eq!(points(&rec, Signal::State(s2)), [(0.0, 0.0), (0.1, 1.0)]);
    assert_eq!(points(&rec, Signal::State(k1)).len(), 1, "the relay has not picked up yet");
    let current = points(&rec, Signal::Current(k1));
    assert!(current.len() == 2 && current[1].1 > 0.0, "{current:?}");
    run.advance(0.4);
    rec.sample(&run);
    assert_eq!(points(&rec, Signal::State(k1)), [(0.0, 0.0), (0.5, 1.0)]);
    let state = rec.traces.iter().find(|t| t.signal == Signal::State(k1)).unwrap();
    assert_eq!((state.at(0.2), state.at(0.5), state.at(-1.0), state.max()), (0.0, 1.0, 0.0, 1.0));
    rec.remove(Signal::Current(k1));
    assert!(!rec.has(Signal::Current(k1)));
}

#[test]
fn a_change_at_the_time_of_the_last_point_replaces_it() {
    let mut run = relay();
    let s2 = run.circuit().find_device("-S2").unwrap();
    let mut rec = Recorder::default();
    rec.add(&run, Signal::State(s2));
    run.operate(s2, true);
    rec.sample(&run);
    assert_eq!(points(&rec, Signal::State(s2)), [(0.0, 1.0)]);
}

#[test]
fn potentials_and_powers_are_signals_too() {
    let run = relay();
    let c = run.circuit();
    let node = (0..c.nodes.len()).find(|&n| run.voltage(n).abs() > 20.0).expect("a live potential");
    let lamp = c.find_device("-P2").unwrap();
    assert!((Signal::Voltage(node).value(&run) - 24.0).abs() < 0.5);
    assert!(Signal::Voltage(node).name(&run).starts_with("U "));
    assert!(Signal::Power(lamp).value(&run) > 0.0 && Signal::State(lamp).value(&run) == 1.0);
    assert_eq!((Signal::Power(lamp).unit(), Signal::State(lamp).unit()), ("W", ""));
    assert!(Signal::State(lamp).digital() && !Signal::Current(lamp).digital());
}

fn recorded() -> Recorder {
    Recorder {
        traces: vec![
            Trace { signal: Signal::State(0), name: "-K1".into(), points: vec![(0.0, 0.0), (0.02, 1.0)] },
            Trace { signal: Signal::Current(0), name: "I -K1".into(), points: vec![(0.0, 0.0), (0.0, 0.125), (0.3, 0.0)] },
        ],
    }
}

#[test]
fn the_csv_has_a_line_for_every_change_up_to_the_end() {
    assert_eq!(recorded().csv(0.1), "t [s];-K1;I -K1 [A]\n0.0000;0;0.125\n0.0200;1;0.125\n0.1000;1;0.125\n");
    assert_eq!(Recorder::default().csv(1.0), "t [s]\n1.0000\n");
}

#[test]
fn the_time_axis_steps_by_one_two_or_five() {
    assert_eq!(tick(1.0), 0.2);
    assert_eq!(tick(10.0), 2.0);
    assert_eq!(tick(60.0), 10.0);
    assert!(tick(0.0) > 0.0);
}

#[derive(Default)]
struct Rec {
    polys: Vec<Vec<P>>,
    texts: Vec<String>,
}

impl Draw for Rec {
    fn line(&mut self, _a: P, _b: P, _width: f32, _ink: Ink, _dashed: bool) {}
    fn poly(&mut self, pts: &[P], _closed: bool, _width: f32, _ink: Ink, _fill: bool) {
        self.polys.push(pts.to_vec());
    }
    fn circle(&mut self, _c: P, _r: f32, _width: f32, _ink: Ink, _fill: bool) {}
    fn text(&mut self, _pos: P, text: &str, _size: f32, _h: Anchor, _v: VAnchor, _ink: Ink) {
        self.texts.push(text.to_string());
    }
}

#[test]
fn the_diagram_has_a_row_of_steps_per_trace_and_a_time_axis() {
    let rec = recorded();
    let mut d = Rec::default();
    draw(&mut d, &rec, 0.0, 0.4, 120.0);
    assert_eq!(d.polys.len(), 2);
    // The state steps up once: low, the step, high to the end.
    let state = &d.polys[0];
    assert_eq!(state.len(), 4);
    assert!(state[0].y > state[3].y && state[1].x == state[2].x && state[3].x > 118.0, "{state:?}");
    assert!(state.iter().all(|q| q.x >= NAMES && q.y > 0.0 && q.y < ROW));
    assert!(d.polys[1].iter().all(|q| q.y > ROW && q.y < 2.0 * ROW));
    for expected in ["-K1", "I -K1", "0 s", "0.2 s", "0.4 s", "0.125 A"] {
        assert!(d.texts.iter().any(|t| t == expected), "{expected}: {:?}", d.texts);
    }
    assert_eq!(height(2), 2.0 * ROW + AXIS);
    // A window later in time starts at the value reached before.
    let mut d = Rec::default();
    draw(&mut d, &rec, 0.1, 0.2, 120.0);
    assert_eq!(d.polys[0].len(), 2);
    assert!(d.polys[0][0].y == d.polys[0][1].y);
    // A probe put later has no line before.
    let mut rec = rec;
    rec.traces[1].points.retain(|q| q.0 >= 0.2);
    let mut d = Rec::default();
    draw(&mut d, &rec, 0.0, 0.4, 120.0);
    let (begin, probe) = (rec.traces[1].points[0].0, &d.polys[1]);
    assert!(begin >= 0.2 && probe[0].x > NAMES + 50.0 && probe.iter().all(|q| q.x >= probe[0].x), "{begin}: {probe:?}");
}

fn press() -> Run {
    let prj = crate::sample::example("pneumatic_press").unwrap();
    Run::new(Circuit::build(&prj, &Netlist::build(&prj, true)))
}

#[test]
fn the_position_of_a_motion_is_recorded_as_a_ramp() {
    let mut run = press();
    let clamp = Signal::Position(run.circuit().motion("-MM1").unwrap());
    let mut rec = Recorder::states(&run);
    assert!(rec.has(clamp) && clamp.ramp() && !clamp.digital());
    assert!(clamp.name(&run).ends_with("-MM1") && clamp.unit() == "%");
    let s2 = run.circuit().find_device("-S2").unwrap();
    run.operate(s2, true);
    rec.sample(&run);
    for _ in 0..20 {
        run.advance_observed(0.1, &mut |r| rec.sample(r));
        rec.sample(&run);
    }
    // Standing, the way out in about a second (against its flow control valve),
    // standing at the end: the samples on the way lie on one line.
    let trace = rec.traces.iter().find(|t| t.signal == clamp).unwrap();
    let q = &trace.points;
    assert_eq!(q.len(), 4, "{q:?}");
    assert!(q[0] == (0.0, 0.0) && q[1].1 == 0.0 && q[2].1 == 100.0 && q[3].1 == 100.0, "{q:?}");
    let way = q[2].0 - q[1].0;
    assert!((way - 1.0).abs() < 0.05 && q[1].0 < 0.1 && (q[3].0 - 2.0).abs() < 1e-9, "{q:?}");
    assert!((trace.at(q[1].0 + way / 4.0) - 25.0).abs() < 1e-6);
    assert_eq!((trace.at(-1.0), trace.at(1.5), trace.at(5.0)), (0.0, 100.0, 100.0));
    assert!(clamp.value(&run) == 100.0);
}

#[test]
fn a_ramp_is_drawn_as_a_line_between_its_points() {
    let rec = Recorder { traces: vec![Trace { signal: Signal::Position(0), name: "Slide".into(), points: vec![(0.0, 0.0), (1.0, 100.0), (2.0, 50.0)] }] };
    let mut d = Rec::default();
    draw(&mut d, &rec, 0.0, 2.0, 120.0);
    let line = &d.polys[0];
    assert_eq!(line.len(), 4, "no steps: {line:?}");
    assert!(line[0].y > line[2].y && line[2].y > line[1].y && line[0].x < line[1].x && line[1].x < line[2].x, "{line:?}");
    assert!(d.texts.iter().any(|t| t == "100 %"), "{:?}", d.texts);
    // A window on the way begins and ends on the line.
    let mut d = Rec::default();
    draw(&mut d, &rec, 0.25, 0.75, 120.0);
    let part = &d.polys[0];
    assert_eq!(part.len(), 2);
    let (low, high) = (line[0].y, line[1].y);
    assert!((part[0].y - (low + (high - low) * 0.25)).abs() < 0.01 && (part[1].y - (low + (high - low) * 0.75)).abs() < 0.01, "{part:?}");
}

#[test]
fn a_ramp_keeps_the_points_where_it_bends_and_steps_where_it_is_put_by_hand() {
    let mut t = Trace { signal: Signal::Position(0), name: String::new(), points: vec![(0.0, 0.0)] };
    for (time, v) in [(0.5, 0.0), (1.0, 25.0), (1.5, 50.0), (2.0, 75.0), (2.0, 75.0), (3.0, 75.0), (4.0, 75.0)] {
        t.ramp(time, v);
    }
    assert_eq!(t.points, [(0.0, 0.0), (0.5, 0.0), (2.0, 75.0), (4.0, 75.0)]);
    // Put to another place, twice at the same time: the last one counts.
    for (time, v) in [(4.0, 20.0), (4.0, 10.0), (5.0, 10.0), (6.0, 10.0)] {
        t.ramp(time, v);
    }
    assert_eq!(t.points[3..], [(4.0, 75.0), (4.0, 10.0), (6.0, 10.0)]);
    assert_eq!((t.at(3.9), t.at(4.0), t.at(5.5)), (75.0, 10.0, 10.0));
}

#[test]
fn the_pressure_of_a_hose_is_a_signal_in_bar() {
    let mut run = press();
    let plan = run.circuit().fluid.clone();
    let motion = run.circuit().motion("-MM1").unwrap();
    let line = plan.cylinders.iter().find(|c| c.motion == Some(motion)).unwrap().cap.unwrap().line;
    let p = Signal::Pressure(line);
    assert_eq!((p.unit(), p.name(&run)), ("bar", format!("p {}", plan.lines[line].name)));
    assert!(!p.digital() && !p.ramp() && p.value(&run).abs() < 1e-6);
    let mut rec = Recorder::states(&run);
    assert!(rec.add(&run, p) && rec.has(p));
    let s2 = run.circuit().find_device("-S2").unwrap();
    run.operate(s2, true);
    for _ in 0..20 {
        run.advance_observed(0.1, &mut |r| rec.sample(r));
        rec.sample(&run);
    }
    // Out at its end the piston has the pressure of the supply behind it.
    assert!((p.value(&run) - 6.0).abs() < 0.01, "{}", p.value(&run));
    let trace = rec.traces.iter().find(|t| t.signal == p).unwrap();
    assert!(trace.points.len() >= 3 && trace.at(0.0).abs() < 1e-6 && (trace.at(2.0) - 6.0).abs() < 0.01, "{:?}", trace.points);
    // On its way the pressure is the one that moves it against its flow control valve.
    let moving = trace.at(0.5);
    assert!(moving > 0.5 && moving < 6.0, "{moving}");
}
