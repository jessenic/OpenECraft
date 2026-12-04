use super::*;
use crate::parts::{FnKind, Part};

fn breaker(letter: &str, rated: f32) -> Protection {
    let part = Part { number: "X.MCB".into(), current: format!("{rated} A"), tech_data: format!("Characteristic: {letter}"), ..Default::default() };
    Protection::of_part(&part, FnKind::Breaker1).unwrap()
}

#[test]
fn a_breaker_carries_its_rated_current_and_opens_a_short_circuit_at_once() {
    let c6 = breaker("C", 6.0);
    assert_eq!(time(&c6, 0.0), None);
    assert_eq!(time(&c6, 6.0), None);
    // Between the conventional currents the slowest device does not trip.
    assert_eq!(time(&c6, 1.3 * 6.0), None);
    // An overload takes its time, the longer the smaller it is.
    let (small, large) = (time(&c6, 2.0 * 6.0).unwrap(), time(&c6, 4.0 * 6.0).unwrap());
    assert!(small > large && large > 1.0 && small < 600.0, "{small} {large}");
    // Above the magnetic range it opens within the half wave.
    assert_eq!(time(&c6, 20.0 * 6.0), Some(MAGNETIC));
    assert!(time(&c6, 7.0 * 6.0).unwrap() < 0.5, "in the band of the magnetic trip");
    // A B breaker is faster at the same current.
    assert!(time(&breaker("B", 6.0), 4.0 * 6.0).unwrap() < 0.5);
}

#[test]
fn heat_adds_up_while_the_overload_lasts_and_goes_when_it_ends() {
    let half = heated(0.0, Some(10.0), 5.0);
    assert!((half - 0.5).abs() < 1e-9);
    assert_eq!(remaining(half, Some(10.0)), Some(5.0));
    // A larger current finds the device warm.
    assert_eq!(remaining(half, Some(2.0)), Some(1.0));
    assert_eq!(heated(half, Some(2.0), 3.0), 1.0);
    assert_eq!(remaining(1.0, Some(2.0)), Some(0.0));
    // Without overload it cools down.
    assert_eq!(remaining(half, None), None);
    assert!((heated(half, None, COOLING / 4.0) - 0.25).abs() < 1e-9);
    assert_eq!(heated(half, None, COOLING), 0.0);
}
