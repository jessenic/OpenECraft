use super::*;
use crate::parts::FnKind;
use crate::simulation::Circuit;
use crate::testkit::Kit;

fn lamp(k: &mut Kit, tag: &str, x: f32) -> u64 {
    let id = k.sym("lamp", x, 80.0, tag, "");
    k.part(tag, FnKind::Signal, "X1 X2", |p| {
        p.voltage = "24 V DC".into();
        p.power = "2.4 W".into();
    });
    id
}

fn flows(k: &Kit, pressed: &[&str]) -> Vec<Flow> {
    let nl = Netlist::build(&k.prj, true);
    let mut run = Run::new(Circuit::build(&k.prj, &nl));
    for tag in pressed {
        let device = run.circuit().find_device(tag).unwrap();
        run.operate(device, true);
    }
    page(&run, &k.prj, &nl, 0)
}

fn of(flows: &[Flow], wire: u64) -> Flow {
    *flows.iter().find(|f| f.wire == wire).unwrap_or_else(|| panic!("no current through wire {wire}"))
}

#[test]
fn the_current_runs_from_plus_through_the_closed_button_and_the_lamp_to_minus() {
    let mut k = Kit::new();
    let plus = k.sym("pot_24", 20.0, 20.0, "", "");
    let minus = k.sym("pot_0v", 20.0, 140.0, "", "");
    let s1 = k.sym("pb_no", 60.0, 40.0, "-S1", "");
    let p1 = lamp(&mut k, "-P1", 60.0);
    let wires = [k.wire((plus, ""), (s1, "13")), k.wire((s1, "14"), (p1, "X1")), k.wire((p1, "X2"), (minus, ""))];
    assert!(flows(&k, &[]).is_empty(), "no current while the button is open");
    let found = flows(&k, &["-S1"]);
    assert_eq!(found.len(), 3);
    for w in wires {
        let f = of(&found, w);
        assert!((f.amps - 0.1).abs() < 0.002 && !f.alternating, "{f:?}");
    }
    // Downwards on the page: from the potential at the top to the one at the bottom.
    let (first, last) = (of(&found, wires[0]), of(&found, wires[2]));
    assert!(first.from.y < first.to.y, "{first:?}");
    assert!(last.from.y < last.to.y, "{last:?}");
    let middle = of(&found, wires[1]);
    assert!(middle.from.y < middle.to.y, "{middle:?}");
}

#[test]
fn the_currents_of_parallel_lamps_add_up_towards_the_source() {
    let mut k = Kit::new();
    let plus = k.sym("pot_24", 20.0, 20.0, "", "");
    let minus = k.sym("pot_0v", 20.0, 140.0, "", "");
    let (p1, p2) = (lamp(&mut k, "-P1", 60.0), lamp(&mut k, "-P2", 100.0));
    let feed = k.wire((plus, ""), (p1, "X1"));
    let on = k.wire((p1, "X1"), (p2, "X1"));
    let back = k.wire((p2, "X2"), (p1, "X2"));
    let home = k.wire((p1, "X2"), (minus, ""));
    let found = flows(&k, &[]);
    assert!((of(&found, feed).amps - 0.2).abs() < 0.004 && (of(&found, home).amps - 0.2).abs() < 0.004);
    assert!((of(&found, on).amps - 0.1).abs() < 0.002 && (of(&found, back).amps - 0.1).abs() < 0.002);
    // To the second lamp and back from it.
    assert!(of(&found, on).from.x < of(&found, on).to.x);
    assert!(of(&found, back).from.x > of(&found, back).to.x);
}

fn amps(re: f64) -> Option<Phasor> {
    Some(Phasor { re, im: 0.0 })
}

#[test]
fn a_tree_is_solved_from_its_leaves_and_one_unknown_takes_the_rest() {
    let mut feed = vec![amps(1.0), amps(-0.25), None];
    let found = solve(3, &[(0, 1), (2, 1)], &mut feed);
    assert_eq!(found, vec![amps(1.0), amps(-0.75)]);
}

#[test]
fn rings_and_parts_with_two_unknowns_are_left_out() {
    let mut feed = vec![amps(1.0), amps(0.0), amps(-1.0)];
    assert_eq!(solve(3, &[(0, 1), (1, 2), (2, 0)], &mut feed), vec![None, None, None]);
    let mut feed = vec![None, amps(1.0), None, amps(2.0), amps(-2.0)];
    assert_eq!(solve(5, &[(0, 1), (1, 2), (3, 4)], &mut feed), vec![None, None, amps(2.0)]);
}
