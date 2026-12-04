use super::*;
use crate::parts::FnKind;
use crate::simulation::Run;
use crate::testkit::Kit;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.01 * b.abs().max(0.01)
}

fn cam(device: &str, from: f64, to: f64) -> model::Cam {
    model::Cam { device: device.into(), from, to }
}

#[test]
fn a_motion_goes_to_the_next_switch_and_stops_at_the_ends() {
    let m = Motion { name: "Slide".into(), forward: vec![0], back: vec![], returns: true, time: 2.0, cams: vec![Cam { device: 3, from: 0.9, to: 1.0 }, Cam { device: 4, from: 0.0, to: 0.1 }], derived: false };
    let (off, first, last) = (|_: usize| false, |c: usize| c == 1, |c: usize| c == 0);
    assert_eq!(m.next(0.0, 0, first), None);
    // The switch at the start lets go one percent behind its place.
    assert!(near(m.next(0.0, 1, first).unwrap(), 0.11 * 2.0));
    assert!(near(m.next(0.11, 1, off).unwrap(), 0.79 * 2.0));
    assert!(near(m.next(0.9, 1, last).unwrap(), 0.1 * 2.0), "the end of the way");
    assert_eq!(m.next(1.0, 1, last), None);
    assert!(near(m.next(1.0, -1, last).unwrap(), 0.11 * 2.0));
    assert_eq!(m.moved(0.25, 1, 1.0), 0.75);
    assert_eq!(m.moved(0.25, 1, 5.0), 1.0);
    assert_eq!(m.moved(0.25, -1, 5.0), 0.0);
    assert_eq!(m.moved(0.25, 0, 5.0), 0.25);
}

#[test]
fn a_position_switch_lets_go_a_little_behind_the_place_it_was_actuated_at() {
    let cam = Cam { device: 0, from: 0.5, to: 0.6 };
    assert!(!cam.actuated(0.49, false) && cam.actuated(0.5, false) && cam.actuated(0.6, false) && !cam.actuated(0.61, false));
    assert!(cam.actuated(0.495, true) && !cam.actuated(0.49, true) && cam.actuated(0.605, true) && !cam.actuated(0.61, true));
    // At the end of the way it stays.
    let end = Cam { device: 0, from: 0.95, to: 1.0 };
    assert!(end.actuated(1.0, true) && end.actuated(1.0, false));
}

#[test]
fn the_switches_of_a_motion_are_read_and_written_as_text() {
    let cams = parse_switches("-BG1 95-100, -BG2 0-5; -B3 40.5-60%").unwrap();
    assert_eq!(cams, [cam("-BG1", 95.0, 100.0), cam("-BG2", 0.0, 5.0), cam("-B3", 40.5, 60.0)]);
    assert_eq!(switches_text(&cams), "-BG1 95-100, -BG2 0-5, -B3 40.5-60");
    assert_eq!(parse_switches(&switches_text(&cams)).unwrap(), cams);
    assert!(parse_switches(" ").unwrap().is_empty());
    for bad in ["-BG1", "-BG1 5", "-BG1 60-40", "-BG1 0-120", "-BG1 a-b"] {
        assert!(parse_switches(bad).unwrap_err().contains(bad), "{bad}");
    }
    assert_eq!(tags("-K1, -K2;-K3  -K4"), ["-K1", "-K2", "-K3", "-K4"]);
}

/// +24V, the selectors -S1 and -S2 with the valve coils -MB1 and -MB2 to 0V, and the
/// position switch -BG1 with the lamp -P1.
fn slide(motion: model::Motion) -> Kit {
    let mut k = Kit::new();
    let plus = k.sym("pot_24", 20.0, 20.0, "", "");
    let minus = k.sym("pot_0v", 20.0, 160.0, "", "");
    for (i, (switch, key, load, load_key, pins)) in [("-S1", "sel", "-MB1", "valve", ["A1", "A2"]), ("-S2", "sel", "-MB2", "valve", ["A1", "A2"]), ("-BG1", "limit", "-P1", "lamp", ["X1", "X2"])].into_iter().enumerate() {
        let x = 60.0 + 40.0 * i as f32;
        let s = k.sym(key, x, 50.0, switch, "");
        let l = k.sym(load_key, x, 110.0, load, "");
        k.wire((plus, ""), (s, "13"));
        k.wire((s, "14"), (l, pins[0]));
        k.wire((l, pins[1]), (minus, ""));
    }
    k.part("-P1", FnKind::Signal, "X1 X2", |p| {
        p.voltage = "24 V DC".into();
        p.power = "2.4 W".into();
    });
    k.prj.simulation.motions.push(motion);
    k
}

fn run_of(k: &Kit) -> Run {
    Run::new(Circuit::build(&k.prj, &Netlist::build(&k.prj, true)))
}

fn dev(run: &Run, tag: &str) -> usize {
    run.circuit().find_device(tag).unwrap_or_else(|| panic!("no device {tag}"))
}

/// The times a valve coil takes to switch on and off, s.
fn times(run: &Run, tag: &str) -> (f64, f64) {
    let d = &run.circuit().devices[dev(run, tag)];
    (d.pickup, d.dropout)
}

#[test]
fn a_motion_follows_its_drive_and_actuates_its_switch() {
    let k = slide(model::Motion { name: "Slide".into(), forward: vec!["-MB1".into()], returns: true, time: 2.0, switches: vec![cam("-BG1", 90.0, 100.0)], ..Default::default() });
    let mut run = run_of(&k);
    let (s1, bg1, lamp) = (dev(&run, "-S1"), dev(&run, "-BG1"), dev(&run, "-P1"));
    assert_eq!(run.circuit().motions.len(), 1);
    assert_eq!(run.circuit().motion("Slide"), Some(0));
    assert_eq!((run.position(0), run.direction(0)), (0.0, 0));
    let (pick, drop) = times(&run, "-MB1");
    run.operate(s1, true);
    assert_eq!(run.direction(0), 0, "the valve takes its time");
    run.advance(pick);
    assert_eq!(run.direction(0), 1);
    run.advance(1.0);
    assert!(near(run.position(0), 0.5) && !run.is_on(bg1) && !run.device_works(lamp));
    run.advance(0.9);
    assert!(near(run.position(0), 0.95) && run.is_on(bg1) && run.device_works(lamp));
    let actuated = run.events().iter().find(|e| e.device == bg1).unwrap();
    assert!(actuated.on && near(actuated.time, pick + 1.8), "at 90 % of the way: {actuated:?}");
    run.advance(1.0);
    assert_eq!((run.position(0), run.direction(0)), (1.0, 0));
    // Switched off it goes back by itself; the switch lets go at 89 %.
    run.operate(s1, false);
    run.advance(drop);
    assert_eq!(run.direction(0), -1);
    run.advance(0.3);
    assert!(near(run.position(0), 0.85) && !run.is_on(bg1));
    let let_go = run.events().last().unwrap();
    assert!(let_go.device == bg1 && !let_go.on && near(let_go.time, pick + 2.9 + drop + 0.22), "{let_go:?}");
    run.advance(5.0);
    assert_eq!((run.position(0), run.direction(0)), (0.0, 0));
    // Put there by hand the switch is actuated; nothing holds the slide there.
    run.set_position(0, 0.95);
    assert!(run.is_on(bg1) && run.device_works(lamp));
    run.advance(5.0);
    assert!(run.position(0) == 0.0 && !run.is_on(bg1));
}

#[test]
fn a_motion_with_a_drive_for_each_direction_stays_where_it_is_left() {
    let k = slide(model::Motion { name: "Slide".into(), forward: vec!["-MB1".into()], back: vec!["-MB2".into()], switches: vec![cam("-BG1", 0.0, 10.0)], ..Default::default() });
    let mut run = run_of(&k);
    let (s1, s2, bg1) = (dev(&run, "-S1"), dev(&run, "-S2"), dev(&run, "-BG1"));
    assert!(run.is_on(bg1), "actuated at the start of the way");
    assert!(run.events().is_empty(), "what is so at rest is no event");
    let (pick, drop) = times(&run, "-MB1");
    run.operate(s1, true);
    run.advance(pick + 0.4);
    assert!(near(run.position(0), 0.4) && !run.is_on(bg1));
    run.operate(s1, false);
    run.advance(5.0);
    assert!(near(run.position(0), 0.4 + drop), "nothing moves it: {}", run.position(0));
    // Both at once hold it.
    run.operate(s1, true);
    run.operate(s2, true);
    run.advance(pick);
    let held = run.position(0);
    assert_eq!(run.direction(0), 0);
    run.advance(1.0);
    assert_eq!(run.position(0), held);
    run.operate(s1, false);
    run.advance(drop);
    assert_eq!(run.direction(0), -1);
    run.advance(5.0);
    assert!(run.position(0) == 0.0 && run.is_on(bg1));
}

#[test]
fn a_circuit_that_moves_at_rest_starts_where_the_motion_has_arrived() {
    // The valve is on through the normally closed contact of the position switch.
    let mut k = Kit::new();
    let plus = k.sym("pot_24", 20.0, 20.0, "", "");
    let minus = k.sym("pot_0v", 20.0, 160.0, "", "");
    let bg1 = k.sym("limit_nc", 60.0, 50.0, "-BG1", "");
    let mb1 = k.sym("valve", 60.0, 110.0, "-MB1", "");
    k.wire((plus, ""), (bg1, "11"));
    k.wire((bg1, "12"), (mb1, "A1"));
    k.wire((mb1, "A2"), (minus, ""));
    k.prj.simulation.motions.push(model::Motion { name: "Door".into(), forward: vec!["-MB1".into()], switches: vec![cam("-BG1", 80.0, 100.0)], ..Default::default() });
    let run = run_of(&k);
    assert!(near(run.position(0), 0.8), "{}", run.position(0));
    assert!(run.is_on(dev(&run, "-BG1")) && run.direction(0) == 0 && run.time() == 0.0);
}

#[test]
fn the_cylinders_of_the_press_follow_their_valves() {
    let prj = crate::sample::example("pneumatic_press").unwrap();
    let mut run = Run::new(Circuit::build(&prj, &Netlist::build(&prj, true)));
    let names: Vec<String> = run.circuit().motions.iter().map(|m| m.name.clone()).collect();
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(names[0].ends_with("-MM1") && names[1].ends_with("-MM2"), "{names:?}");
    let press = run.circuit().motions[1].clone();
    assert!(press.derived && press.returns && press.cams.len() == 2 && press.forward.len() == 1 && press.back.is_empty(), "{press:?}");
    assert!(run.circuit().devices[press.forward[0]].tag.ends_with("-MB2"));
    let (bg1, bg2, bg3) = (dev(&run, "-BG1"), dev(&run, "-BG2"), dev(&run, "-BG3"));
    // At rest the press is open: the switch of the top position is actuated.
    assert!(run.is_on(bg3) && !run.is_on(bg1) && !run.is_on(bg2));
    assert!(run.device_works(dev(&run, "-P2")));
    run.operate(dev(&run, "-S2"), true);
    run.advance(1.5);
    assert!(run.position(0) == 1.0 && run.is_on(bg1), "clamped");
    // Pressing: down until the bottom position, where the valve is switched off.
    let s3 = dev(&run, "-S3");
    run.operate(s3, true);
    run.advance(times(&run, "-MB2").0 + 0.5);
    assert!(near(run.position(1), 0.5) && !run.is_on(bg3) && !run.device_works(dev(&run, "-P2")), "{}", run.position(1));
    run.advance(1.0);
    assert!(run.position(1) > 0.93 && run.position(1) < 0.96, "it stays at the bottom position: {}", run.position(1));
    run.operate(s3, false);
    run.advance(2.0);
    assert!(run.position(1) == 0.0 && run.is_on(bg3));
    // A motion of the project with the name of a cylinder takes its place.
    let mut prj = prj;
    prj.simulation.motions.push(model::Motion { name: names[1].to_string(), forward: vec!["-MB2".into()], time: 4.0, ..Default::default() });
    let c = Circuit::build(&prj, &Netlist::build(&prj, true));
    assert_eq!(c.motions.len(), 2);
    assert!(!c.motions[0].derived && c.motions[0].time == 4.0 && c.motions[1].name.ends_with("-MM1"));
}

#[test]
fn motions_with_devices_the_circuit_lacks_are_reported() {
    let mut k = slide(model::Motion { name: "Slide".into(), forward: vec!["-MB1".into(), "-MB9".into()], switches: vec![cam("-BG7", 0.0, 10.0)], ..Default::default() });
    k.prj.simulation.motions.push(model::Motion { name: "Lift".into(), ..Default::default() });
    let c = Circuit::build(&k.prj, &Netlist::build(&k.prj, true));
    let texts: Vec<String> = issues(&k.prj, &c).iter().map(Issue::message).collect();
    assert_eq!(texts, ["Motion Slide of the simulation: no device -MB9 in the circuit", "Motion Slide of the simulation: no device -BG7 in the circuit", "Motion Lift of the simulation: nothing moves it"]);
    // The motion runs with what there is.
    assert_eq!((c.motions[0].forward.len(), c.motions[0].cams.len()), (1, 0));
}
