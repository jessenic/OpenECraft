use super::*;
use crate::parts::FnKind;
use crate::simulation::{flow, Circuit};
use crate::testkit::Kit;

struct Lamp {
    k: Kit,
    s1: u64,
    p1: u64,
    /// The wires from +24V to -S1, on to the lamp and back to 0V.
    wires: [u64; 3],
}

fn lamp_circuit() -> Lamp {
    let mut k = Kit::new();
    let plus = k.sym("pot_24", 20.0, 20.0, "", "");
    let minus = k.sym("pot_0v", 20.0, 140.0, "", "");
    let s1 = k.sym("pb_no", 60.0, 40.0, "-S1", "");
    let p1 = k.sym("lamp", 60.0, 80.0, "-P1", "");
    k.part("-P1", FnKind::Signal, "X1 X2", |p| {
        p.voltage = "24 V DC".into();
        p.power = "2.4 W".into();
    });
    let wires = [k.wire((plus, ""), (s1, "13")), k.wire((s1, "14"), (p1, "X1")), k.wire((p1, "X2"), (minus, ""))];
    Lamp { k, s1, p1, wires }
}

fn started(l: &Lamp, pressed: bool) -> (Netlist, Run) {
    let nl = Netlist::build(&l.k.prj, true);
    let mut run = Run::new(Circuit::build(&l.k.prj, &nl));
    if pressed {
        let device = run.circuit().find_device("-S1").unwrap();
        run.operate(device, true);
    }
    (nl, run)
}

#[test]
fn a_wire_reads_its_voltage_and_the_current_through_it() {
    let l = lamp_circuit();
    let (nl, run) = started(&l, false);
    let flows = flow::page(&run, &l.k.prj, &nl, 0);
    let feed = wire(&run, &nl, &flows, l.wires[0]).unwrap();
    assert!((feed.voltage.unwrap() - 24.0).abs() < 0.01 && feed.current.is_none() && !feed.alternating, "{feed:?}");
    assert!(feed.power.is_none() && feed.actuated.is_none() && feed.works.is_none());
    let to_lamp = wire(&run, &nl, &flows, l.wires[1]).unwrap();
    assert!(to_lamp.voltage.unwrap().abs() < 0.01, "at 0 V through the lamp: {to_lamp:?}");
    let (nl, run) = started(&l, true);
    let flows = flow::page(&run, &l.k.prj, &nl, 0);
    let to_lamp = wire(&run, &nl, &flows, l.wires[1]).unwrap();
    assert!((to_lamp.voltage.unwrap() - 24.0).abs() < 0.01 && (to_lamp.current.unwrap() - 0.1).abs() < 0.002, "{to_lamp:?}");
    assert_eq!(at(&run, &nl, &flows, l.wires[1]), Some(to_lamp));
    assert_eq!(wire(&run, &nl, &flows, l.p1), None);
}

#[test]
fn a_symbol_reads_what_its_paths_carry_and_what_it_does() {
    let l = lamp_circuit();
    let (nl, run) = started(&l, true);
    let lamp = symbol(&run, l.p1).unwrap();
    assert_eq!(lamp.name, "-P1");
    assert!((lamp.voltage.unwrap() - 24.0).abs() < 0.01 && (lamp.current.unwrap() - 0.1).abs() < 0.002 && (lamp.power.unwrap() - 2.4).abs() < 0.05, "{lamp:?}");
    assert_eq!((lamp.works, lamp.actuated), (Some(true), None));
    let button = symbol(&run, l.s1).unwrap();
    assert!(button.voltage.unwrap() < 0.01 && (button.current.unwrap() - 0.1).abs() < 0.002, "{button:?}");
    assert_eq!((button.works, button.actuated, button.power), (None, Some(true), None));
    assert_eq!(at(&run, &nl, &[], l.s1), Some(button));
    assert_eq!(at(&run, &nl, &[], 987_654), None);
    let (_, run) = started(&l, false);
    let lamp = symbol(&run, l.p1).unwrap();
    assert_eq!((lamp.works, lamp.power.map(|p| p > 0.01)), (Some(false), Some(false)));
}

#[test]
fn a_probe_follows_the_voltage_of_a_wire_and_the_current_of_a_device() {
    let l = lamp_circuit();
    let (nl, run) = started(&l, true);
    let c = run.circuit();
    let node = c.net_node(nl.wire_net[&l.wires[0]]);
    assert_eq!(signal(&run, &nl, l.wires[0]), Some(Signal::Voltage(node)));
    assert_eq!(signal(&run, &nl, l.p1), Some(Signal::Current(c.find_device("-P1").unwrap())));
    assert_eq!(signal(&run, &nl, 987_654), None);
}

#[test]
fn a_cylinder_reads_where_it_is_on_its_way() {
    let prj = crate::sample::example("pneumatic_press").unwrap();
    let mut run = Run::new(Circuit::build(&prj, &Netlist::build(&prj, true)));
    let name = run.circuit().motions[0].name.clone();
    assert_eq!(motion(&run, &name).unwrap().position, Some(0.0));
    run.set_position(0, 0.4);
    let reading = motion(&run, &name).unwrap();
    assert_eq!((reading.name.as_str(), reading.position, reading.voltage), (name.as_str(), Some(40.0), None));
    assert!(motion(&run, "-S2").is_none());
}
