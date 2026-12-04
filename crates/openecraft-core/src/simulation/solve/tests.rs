use super::*;

fn close(a: Phasor, re: f64, im: f64) -> bool {
    (a.re - re).abs() < 1e-9 && (a.im - im).abs() < 1e-9
}

#[test]
fn a_voltage_divider_is_solved() {
    // 10 V behind 1 Ω into node 0, 1 Ω to node 1, 2 Ω from node 1 to earth.
    let mut s = System::new(2);
    let g = Phasor::real(1.0);
    s.add(0, 0, g);
    s.feed(0, Phasor::real(10.0));
    s.add(0, 0, g);
    s.add(0, 1, -g);
    s.add(1, 1, g);
    s.add(1, 0, -g);
    s.add(1, 1, Phasor::real(0.5));
    let v = s.solve();
    assert!(close(v[0], 7.5, 0.0), "{:?}", v[0]);
    assert!(close(v[1], 5.0, 0.0), "{:?}", v[1]);
}

#[test]
fn impedances_turn_the_phase() {
    // 1 A into a node with 1 Ω in parallel to an inductance of 1 Ω.
    let mut s = System::new(1);
    s.add(0, 0, Phasor::real(1.0));
    s.add(0, 0, Phasor::new(0.0, 1.0).recip());
    s.feed(0, Phasor::real(1.0));
    let v = s.solve();
    assert!(close(v[0], 0.5, 0.5), "{:?}", v[0]);
    assert!((v[0].angle() - 45.0).abs() < 1e-9);
}

#[test]
fn rows_are_exchanged_for_a_zero_on_the_diagonal() {
    // V1 = 3 and V0 + V1 = 5, with the equations in the order that starts with a zero.
    let mut s = System::new(2);
    s.add(0, 1, Phasor::real(1.0));
    s.feed(0, Phasor::real(3.0));
    s.add(1, 0, Phasor::real(1.0));
    s.add(1, 1, Phasor::real(1.0));
    s.feed(1, Phasor::real(5.0));
    let v = s.solve();
    assert!(close(v[0], 2.0, 0.0) && close(v[1], 3.0, 0.0), "{v:?}");
}

#[test]
fn a_node_without_an_equation_stays_at_zero() {
    let mut s = System::new(2);
    s.add(0, 0, Phasor::real(2.0));
    s.feed(0, Phasor::real(4.0));
    let v = s.solve();
    assert!(close(v[0], 2.0, 0.0) && close(v[1], 0.0, 0.0), "{v:?}");
}
