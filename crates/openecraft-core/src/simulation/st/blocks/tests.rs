use super::*;

/// Calls a block with its input at the times given and returns its output Q.
fn outputs(kind: Kind, pt: f64, calls: &[(f64, bool)]) -> Vec<bool> {
    let mut b = Block::default();
    b.set(Field::Pt, Value::Time(pt));
    calls
        .iter()
        .map(|&(now, input)| {
            b.set(Field::In, Value::Bool(input));
            b.call(kind, now);
            b.get(Field::Q).truth()
        })
        .collect()
}

#[test]
fn the_on_delay_switches_on_late_and_off_at_once() {
    let q = outputs(Kind::Ton, 1.0, &[(0.0, false), (0.1, true), (0.6, true), (1.1, true), (1.2, false), (1.3, true), (2.2, true), (2.3, true)]);
    assert_eq!(q, [false, false, false, true, false, false, false, true]);
}

#[test]
fn the_off_delay_switches_on_at_once_and_off_late() {
    let q = outputs(Kind::Tof, 1.0, &[(0.0, false), (0.1, true), (0.2, false), (0.7, false), (1.2, false), (1.3, false), (1.4, true), (1.5, false), (1.6, true), (2.7, false)]);
    assert_eq!(q, [false, true, true, true, false, false, true, true, true, true]);
}

#[test]
fn the_pulse_lasts_its_time_whatever_the_input_does() {
    let q = outputs(Kind::Tp, 1.0, &[(0.0, true), (0.5, false), (0.9, true), (1.0, true), (1.5, true), (1.6, false), (1.7, true), (2.6, false), (2.7, false)]);
    assert_eq!(q, [true, true, true, false, false, false, true, true, false]);
}

#[test]
fn a_timer_shows_the_time_that_passed() {
    let mut b = Block::default();
    b.set(Field::Pt, Value::Time(2.0));
    b.set(Field::In, Value::Bool(true));
    b.call(Kind::Ton, 10.0);
    b.call(Kind::Ton, 10.5);
    assert_eq!((b.get(Field::Et), b.get(Field::Pt)), (Value::Time(0.5), Value::Time(2.0)));
    b.call(Kind::Ton, 99.0);
    assert_eq!(b.get(Field::Et), Value::Time(2.0), "not more than the time set");
    b.set(Field::In, Value::Bool(false));
    b.call(Kind::Ton, 99.1);
    assert_eq!(b.get(Field::Et), Value::Time(0.0));
}

#[test]
fn edges_are_seen_for_one_call() {
    let calls = [(0.0, false), (0.0, true), (0.0, true), (0.0, false), (0.0, false), (0.0, true)];
    assert_eq!(outputs(Kind::RTrig, 0.0, &calls), [false, true, false, false, false, true]);
    assert_eq!(outputs(Kind::FTrig, 0.0, &calls), [false, false, false, true, false, false]);
}

#[test]
fn the_counters_count_rising_edges() {
    let mut up = Block::default();
    up.set(Field::Pv, Value::Int(2));
    let count = |b: &mut Block, input: bool| {
        b.set(Field::In, Value::Bool(input));
        b.call(Kind::Ctu, 0.0);
        (b.get(Field::Cv), b.get(Field::Q).truth())
    };
    assert_eq!(count(&mut up, true), (Value::Int(1), false));
    assert_eq!(count(&mut up, true), (Value::Int(1), false), "no edge");
    assert_eq!(count(&mut up, false), (Value::Int(1), false));
    assert_eq!(count(&mut up, true), (Value::Int(2), true));
    up.set(Field::Reset, Value::Bool(true));
    assert_eq!(count(&mut up, false), (Value::Int(0), false));
    let mut down = Block::default();
    down.set(Field::Pv, Value::Int(2));
    down.set(Field::Load, Value::Bool(true));
    down.call(Kind::Ctd, 0.0);
    assert_eq!((down.get(Field::Cv), down.get(Field::Q)), (Value::Int(2), Value::Bool(false)));
    down.set(Field::Load, Value::Bool(false));
    for input in [true, false, true] {
        down.set(Field::In, Value::Bool(input));
        down.call(Kind::Ctd, 0.0);
    }
    assert_eq!((down.get(Field::Cv), down.get(Field::Q)), (Value::Int(0), Value::Bool(true)));
}

#[test]
fn the_flip_flops_differ_in_what_wins() {
    let state = |kind: Kind, set: bool, reset: bool, before: bool| {
        let mut b = Block::default();
        b.set(Field::Set, Value::Bool(before));
        b.call(kind, 0.0);
        b.set(Field::Set, Value::Bool(set));
        b.set(Field::Reset, Value::Bool(reset));
        b.call(kind, 0.0);
        b.get(Field::Q).truth()
    };
    for kind in [Kind::Sr, Kind::Rs] {
        assert!(state(kind, true, false, false) && state(kind, false, false, true), "set and kept");
        assert!(!state(kind, false, true, true) && !state(kind, false, false, false), "reset and kept");
    }
    assert!(state(Kind::Sr, true, true, false), "set wins");
    assert!(!state(Kind::Rs, true, true, true), "reset wins");
}

#[test]
fn blocks_are_known_by_their_names_and_the_names_of_their_fields() {
    for name in ["TON", "TOF", "TP", "R_TRIG", "F_TRIG", "CTU", "CTD", "SR", "RS"] {
        assert_eq!(Kind::named(name).map(Kind::name), Some(name));
    }
    assert_eq!(Kind::named("PID"), None);
    assert_eq!(Kind::Ton.field("PT"), Some((Field::Pt, Type::Time, true)));
    assert_eq!(Kind::Ton.field("Q"), Some((Field::Q, Type::Bool, false)));
    assert_eq!(Kind::Ctu.field("RESET"), Kind::Ctu.field("R"));
    assert_eq!(Kind::Rs.field("Q1"), Some((Field::Q, Type::Bool, false)));
    assert_eq!(Kind::Sr.field("Q"), None);
    assert_eq!(Kind::RTrig.field("PT"), None);
    let mut b = Block::default();
    b.set(Field::Q, Value::Bool(true));
    assert_eq!(b.get(Field::Q), Value::Bool(false), "outputs are not set");
}
