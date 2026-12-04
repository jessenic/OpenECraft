use super::*;
use crate::netlist::Netlist;
use crate::simulation::{Circuit, Run};

/// The demo project: the inputs I0.0 to I0.2 of -A1 (proximity switch -B1, push
/// button -S4, feedback of -K1) and the outputs Q0.0 and Q0.1 of -A2 (valve -Y1,
/// lamp -P2), with a program.
fn demo(program: &str) -> Run {
    let mut prj = crate::sample::demo_project();
    prj.simulation.program = program.into();
    Run::new(Circuit::build(&prj, &Netlist::build(&prj, true)))
}

fn point(run: &Run, name: &str) -> usize {
    run.circuit().points.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no point {name}"))
}

fn device(run: &Run, tag: &str) -> usize {
    run.circuit().find_device(tag).unwrap_or_else(|| panic!("no device {tag}"))
}

#[test]
fn the_inputs_and_outputs_of_the_plc_are_points_of_the_circuit() {
    let run = demo("");
    let points: Vec<(&str, &str, bool, Type)> = run.circuit().points.iter().map(|p| (p.name.as_str(), p.address.as_str(), p.input, p.ty)).collect();
    let b = Type::Bool;
    assert_eq!(points, [("Part_present", "I0.0", true, b), ("Reset", "I0.1", true, b), ("Motor_running", "I0.2", true, b), ("Valve", "Q0.0", false, b), ("Fault", "Q0.1", false, b)]);
    for p in &run.circuit().points {
        assert_eq!(run.circuit().element(p.symbol).map(|e| run.circuit().elements[e].branches.contains(&p.branch)), Some(true), "{}", p.name);
        assert!((p.rated - 24.0).abs() < 1e-9);
    }
    assert!(!run.plc().running() && run.plc().error().is_none() && run.plc().program().is_none());
}

#[test]
fn an_input_reads_the_voltage_at_its_connection_point() {
    let mut run = demo("");
    let (reset, button) = (point(&run, "Reset"), device(&run, "-S4"));
    assert_eq!(run.point_value(reset), Value::Bool(false));
    assert!(run.operate(button, true));
    assert_eq!(run.point_value(reset), Value::Bool(true));
    let taken = run.current(run.circuit().points[reset].branch).abs();
    assert!((taken - INPUT_POWER / 24.0).abs() < 0.0005, "about 3 mA: {taken}");
    // Forced, the input is what the hand says whatever the circuit does.
    run.force(reset, Some(Value::Bool(false)));
    assert_eq!(run.point_value(reset), Value::Bool(false));
    run.force(reset, None);
    assert_eq!(run.point_value(reset), Value::Bool(true));
}

#[test]
fn without_a_program_the_outputs_are_what_is_forced() {
    let mut run = demo("");
    let (fault, lamp) = (point(&run, "Fault"), device(&run, "-P2"));
    run.advance(1.0);
    assert!(!run.device_works(lamp) && run.plc().scans() == 0);
    let before = run.changes();
    run.force(fault, Some(Value::Bool(true)));
    assert!(run.device_works(lamp) && run.changes() > before);
    assert!((run.voltage(run.circuit().points[fault].node).abs() - 24.0).abs() < 0.5);
    assert_eq!(run.plc().forced(fault), Some(Value::Bool(true)));
    run.force(fault, None);
    assert!(!run.device_works(lamp));
}

#[test]
fn the_program_runs_in_cycles_between_the_inputs_and_the_outputs() {
    let mut run = demo("Fault := Reset;\nValve := Part_present AND NOT Motor_running;");
    let (lamp, button, sensor) = (device(&run, "-P2"), device(&run, "-S4"), device(&run, "-B1"));
    assert!(run.plc().running());
    run.advance(0.05);
    assert!(!run.device_works(lamp));
    assert!((5..=6).contains(&run.plc().scans()), "a cycle every 10 ms: {}", run.plc().scans());
    run.operate(button, true);
    assert!(!run.device_works(lamp), "not before the next cycle");
    run.advance(0.02);
    assert!(run.device_works(lamp));
    run.operate(button, false);
    run.advance(0.02);
    assert!(!run.device_works(lamp));
    run.operate(sensor, true);
    run.advance(0.02);
    assert_eq!(run.point_value(point(&run, "Valve")), Value::Bool(true));
    // A forced output does not follow the program.
    run.force(point(&run, "Valve"), Some(Value::Bool(false)));
    run.advance(0.02);
    assert_eq!(run.point_value(point(&run, "Valve")), Value::Bool(false));
}

#[test]
fn timers_of_the_program_run_with_the_time_of_the_simulation() {
    let mut run = demo("VAR t : TON; END_VAR\nt(IN := Reset, PT := T#500ms);\nFault := t.Q;");
    let (lamp, button) = (device(&run, "-P2"), device(&run, "-S4"));
    run.operate(button, true);
    let mut lit = None;
    run.advance_observed(2.0, &mut |r| {
        if lit.is_none() && r.device_works(lamp) {
            lit = Some(r.time());
        }
    });
    let lit = lit.expect("the lamp is lit");
    assert!((0.5..0.53).contains(&lit), "{lit}");
    // A long wait is not cut short by the cycles of the PLC.
    run.advance(1000.0);
    assert!((run.time() - 1002.0).abs() < 1e-6 && run.plc().scans() > 90_000);
}

#[test]
fn a_program_with_an_error_leaves_the_plc_stopped() {
    let mut run = demo("Fault := ;");
    assert!(!run.plc().running() && run.plc().error().is_some_and(|e| e.line == 1));
    run.advance(0.1);
    assert_eq!(run.plc().scans(), 0);
    // A loop that does not end stops the PLC and switches its outputs off.
    let mut run = demo("Fault := TRUE;\nIF Reset THEN\n  WHILE TRUE DO\n  END_WHILE;\nEND_IF;");
    let (lamp, button) = (device(&run, "-P2"), device(&run, "-S4"));
    run.advance(0.05);
    assert!(run.device_works(lamp));
    run.operate(button, true);
    run.advance(0.05);
    assert!(!run.plc().running() && run.plc().error().is_some());
    assert!(!run.device_works(lamp));
    let scans = run.plc().scans();
    run.advance(0.05);
    assert_eq!(run.plc().scans(), scans);
}

#[test]
fn the_watch_table_lists_points_and_variables_and_sets_them() {
    let mut run = demo("VAR count : INT; t : TON; END_VAR\nt(IN := Reset, PT := T#1s);\nIF Reset THEN count := count + 1; END_IF;\nFault := count > 100;");
    run.advance(0.05);
    let rows = run.watch();
    let names: Vec<&str> = rows.iter().map(|w| w.name.as_str()).collect();
    assert_eq!(names, ["Part_present", "Reset", "Motor_running", "Valve", "Fault", "count", "t"]);
    assert_eq!((rows[1].input, rows[3].input, rows[5].input), (Some(true), Some(false), None));
    assert!(rows[6].block.contains("Q FALSE") && rows[6].block.contains("ET"), "{}", rows[6].block);
    assert_eq!((rows[1].type_name, rows[5].type_name, rows[6].type_name), ("BOOL", "INT", "TON"));
    // By name, in any case, or by address.
    assert_eq!(run.variable("reset"), Some(Variable::Point(1)));
    assert_eq!(run.variable("%QX0.1"), Some(Variable::Point(4)));
    assert_eq!(run.variable("COUNT"), Some(Variable::Slot(5)));
    assert_eq!(run.variable("nothing"), None);
    run.set_variable(Variable::Slot(5), Value::Int(200));
    run.advance(0.02);
    assert!(run.device_works(device(&run, "-P2")));
    run.set_variable(Variable::Point(1), Value::Bool(true));
    run.advance(0.05);
    let rows = run.watch();
    assert!(rows[1].forced && rows[1].value == Value::Bool(true));
    assert!(matches!(rows[5].value, Value::Int(n) if n > 200), "{:?}", rows[5].value);
}

#[test]
fn analog_points_take_ten_volts_as_their_whole_range() {
    let p = |ty: Type| Point { name: String::new(), address: String::new(), card: String::new(), input: true, ty, symbol: 0, pin: 0, node: 0, branch: 0, rated: VOLTS_FULL };
    assert_eq!(p(Type::Int).reads(5.0, true), Value::Int(13824));
    assert_eq!(p(Type::Real).reads(5.0, true), Value::Real(5.0));
    assert_eq!(p(Type::Int).volts(Value::Int(27648)), 10.0);
    assert_eq!(p(Type::Real).volts(Value::Real(2.5)), 2.5);
    let digital = Point { rated: 24.0, ..p(Type::Bool) };
    assert_eq!((digital.reads(11.0, true), digital.reads(13.0, true), digital.reads(24.0, false)), (Value::Bool(false), Value::Bool(true), Value::Bool(false)));
    assert_eq!((digital.volts(Value::Bool(true)), digital.volts(Value::Bool(false))), (24.0, 0.0));
    assert_eq!((type_of(None), type_of(Some("Int")), type_of(Some("Real")), type_of(Some("Word"))), (Type::Bool, Type::Int, Type::Real, Type::Int));
}
