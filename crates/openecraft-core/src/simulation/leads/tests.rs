use super::*;
use crate::parts::FnKind;
use crate::simulation::{flow, probe, Circuit, Run};
use crate::testkit::Kit;

/// +24V, a switch -S1, a lamp -P1 of 24 W behind a cable -W1 and the breaker -F1 on
/// the way back to 0V. Returns the wires of the two cores too.
fn lamp_behind_a_cable(length: f32) -> (Kit, [u64; 2]) {
    let mut k = Kit::new();
    let plus = k.sym("pot_24", 20.0, 20.0, "", "");
    let minus = k.sym("pot_0v", 20.0, 160.0, "", "");
    let s1 = k.sym("sel", 60.0, 40.0, "-S1", "");
    let p1 = k.sym("lamp", 60.0, 80.0, "-P1", "");
    let f1 = k.sym("cb1", 60.0, 120.0, "-F1", "");
    k.wire((plus, ""), (s1, "13"));
    let out = k.core((s1, "14"), (p1, "X1"), "-W1", "1");
    let back = k.core((p1, "X2"), (f1, "1"), "-W1", "2");
    k.wire((f1, "2"), (minus, ""));
    k.cable("-W1", "1 2", "0.5 mm²", length);
    k.part("-P1", FnKind::Signal, "X1 X2", |p| {
        p.voltage = "24 V DC".into();
        p.power = "24 W".into();
    });
    (k, [out, back])
}

fn started(k: &Kit) -> (Netlist, Run) {
    let nl = Netlist::build(&k.prj, true);
    let mut run = Run::new(Circuit::build(&k.prj, &nl));
    let s1 = run.circuit().find_device("-S1").unwrap();
    run.operate(s1, true);
    (nl, run)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.01 * b.abs().max(0.01)
}

#[test]
fn a_lamp_behind_a_long_cable_has_less_than_its_voltage() {
    let (k, _) = lamp_behind_a_cable(50.0);
    let (_, run) = started(&k);
    let c = run.circuit();
    // 50 m of 0.5 mm² copper in operation: 2.25 Ω a core.
    assert_eq!(c.leads.len(), 2);
    assert!(c.leads.iter().all(|l| near(l.ohms, 2.25)), "{:?}", c.leads);
    assert_eq!(c.leads[0].name(), "-W1 1");
    let amps = 24.0 / (24.0 + 2.0 * 2.25 + 0.05 + 0.002);
    let lamp = c.element(k.prj.pages[0].symbols[3].id).unwrap();
    assert!(near(run.element_current(lamp), amps), "{}", run.element_current(lamp));
    assert!(near(run.element_voltage(lamp), 24.0 * amps), "{}", run.element_voltage(lamp));
    assert!(run.works(lamp));
    for lead in 0..2 {
        assert!(near(run.lead_current(lead).abs(), amps));
        assert!(near(run.lead_drop(lead).0, 2.25 * amps), "{:?}", run.lead_drop(lead));
    }
}

#[test]
fn a_cable_without_a_length_loses_nothing() {
    let (k, _) = lamp_behind_a_cable(0.0);
    let (_, run) = started(&k);
    let c = run.circuit();
    assert!(c.leads.is_empty());
    let lamp = c.element(k.prj.pages[0].symbols[3].id).unwrap();
    assert!(near(run.element_voltage(lamp), 24.0 * 24.0 / 24.052), "{}", run.element_voltage(lamp));
}

#[test]
fn the_wire_of_a_core_reads_what_it_loses() {
    let (k, [out, back]) = lamp_behind_a_cable(50.0);
    let (nl, run) = started(&k);
    let flows = flow::page(&run, &k.prj, &nl, 0);
    let amps = 24.0 / 28.552;
    let r = probe::wire(&run, &nl, &flows, out).unwrap();
    assert!(r.name.ends_with("(-W1 1)"), "{}", r.name);
    let (lost, percent) = r.drop.unwrap();
    assert!(near(lost, 2.25 * amps), "{lost}");
    assert!(near(percent, 2.25 * amps / (24.0 - 0.051 * amps) * 100.0), "{percent}");
    // The voltage at the far end, where the lamp is.
    assert!(near(r.voltage.unwrap(), 24.0 - (2.25 + 0.051) * amps), "{:?}", r.voltage);
    assert!(near(r.current.unwrap(), amps));
    let r = probe::wire(&run, &nl, &flows, back).unwrap();
    assert!(near(r.drop.unwrap().0, 2.25 * amps));
    // A wire that is no core loses nothing.
    let first = k.prj.pages[0].wires[0].id;
    assert_eq!(probe::wire(&run, &nl, &flows, first).unwrap().drop, None);
}

#[test]
fn a_relay_behind_too_long_a_cable_does_not_pick_up() {
    // A coil of 12 W behind 2 × 150 m of 0.5 mm²: 13.5 Ω before 48 Ω leave it 78 %.
    let mut k = Kit::new();
    let plus = k.sym("pot_24", 20.0, 20.0, "", "");
    let minus = k.sym("pot_0v", 20.0, 160.0, "", "");
    let s1 = k.sym("sel", 60.0, 40.0, "-S1", "");
    let k1 = k.sym("coil", 60.0, 80.0, "-K1", "");
    let f1 = k.sym("cb1", 60.0, 120.0, "-F1", "");
    k.wire((plus, ""), (s1, "13"));
    k.core((s1, "14"), (k1, "A1"), "-W1", "1");
    k.core((k1, "A2"), (f1, "1"), "-W1", "2");
    k.wire((f1, "2"), (minus, ""));
    k.cable("-W1", "1 2", "0.5 mm²", 150.0);
    k.part("-K1", FnKind::Coil, "A1 A2", |p| {
        p.voltage = "24 V DC".into();
        p.tech_data = "Coil power: 12 W".into();
    });
    let (_, mut run) = started(&k);
    run.advance(1.0);
    let coil = run.circuit().find_device("-K1").unwrap();
    assert!(!run.is_on(coil), "{} V", run.device_voltage(coil));
    assert!(near(run.device_voltage(coil), 24.0 * 48.0 / (48.0 + 13.5 + 0.052)), "{}", run.device_voltage(coil));
    k.prj.cables[0].length = 20.0;
    let (_, mut run) = started(&k);
    run.advance(1.0);
    assert!(run.is_on(coil));
}
