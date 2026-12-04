use super::*;

fn io() -> Vec<Io> {
    vec![
        Io { name: "Start".into(), address: "I0.0".into(), ty: Type::Bool },
        Io { name: "Stop".into(), address: "%IX0.1".into(), ty: Type::Bool },
        Io { name: "Motor".into(), address: "Q0.0".into(), ty: Type::Bool },
        Io { name: "Level".into(), address: "IW64".into(), ty: Type::Real },
    ]
}

struct Plc {
    program: Program,
    mem: Memory,
    now: f64,
}

impl Plc {
    fn new(source: &str) -> Plc {
        let program = Program::compile(source, &io()).unwrap_or_else(|e| panic!("line {}: {}", e.line, e.message));
        let mem = program.memory();
        Plc { program, mem, now: 0.0 }
    }

    fn set(&mut self, name: &str, value: Value) {
        let slot = self.program.var(name).unwrap_or_else(|| panic!("no variable {name}"));
        self.mem.values[slot] = value;
    }

    fn get(&self, name: &str) -> Value {
        self.mem.values[self.program.var(name).unwrap_or_else(|| panic!("no variable {name}"))]
    }

    /// A cycle `seconds` later.
    fn scan(&mut self, seconds: f64) {
        self.now += seconds;
        self.program.scan(&mut self.mem, self.now).unwrap();
    }
}

fn error(source: &str) -> Error {
    Program::compile(source, &io()).expect_err("the program is wrong")
}

/// The value a program gives its variable `x`.
fn x(declarations: &str, body: &str) -> Value {
    let mut plc = Plc::new(&format!("VAR {declarations} END_VAR\n{body}"));
    plc.scan(0.01);
    plc.get("x")
}

#[test]
fn a_self_holding_circuit_is_written_with_the_names_of_the_inputs_and_outputs() {
    let mut plc = Plc::new("Motor := (Start OR Motor) AND NOT Stop;");
    plc.scan(0.01);
    assert_eq!(plc.get("Motor"), Value::Bool(false));
    plc.set("Start", Value::Bool(true));
    plc.scan(0.01);
    assert_eq!(plc.get("motor"), Value::Bool(true));
    plc.set("Start", Value::Bool(false));
    plc.scan(0.01);
    assert_eq!(plc.get("%Q0.0"), Value::Bool(true), "it holds itself");
    plc.set("Stop", Value::Bool(true));
    plc.scan(0.01);
    assert_eq!(plc.get("QX0.0"), Value::Bool(false));
}

#[test]
fn addresses_markers_and_names_given_to_addresses_are_variables() {
    let mut plc = Plc::new("VAR\n  Run AT %Q0.0 : BOOL;\n  Seen AT %M1.0 : BOOL;\nEND_VAR\n%M0.0 := %I0.0 & NOT %IX0.1;\nRun := %M0.0;\nSeen := Run;\n%MW10 := 7;");
    plc.set("Start", Value::Bool(true));
    plc.scan(0.01);
    assert_eq!((plc.get("Motor"), plc.get("%M0.0"), plc.get("Seen"), plc.get("%MW10")), (Value::Bool(true), Value::Bool(true), Value::Bool(true), Value::Int(7)));
    assert_eq!(plc.program.var("run"), plc.program.var("Motor"), "a second name for the output");
    let seen = &plc.program.vars[plc.program.var("seen").unwrap()];
    assert_eq!((seen.name.as_str(), seen.address.as_deref()), ("Seen", Some("M1.0")), "named as the program writes it");
    assert_eq!(address_key("%IX0.0"), address_key("i0.0"));
    assert_eq!(address_key("E0.0"), "I0.0");
    assert_eq!(address_key("%AW4"), "QW4");
    assert_eq!(error("Motor := %I9.9;").message, "The PLC has no input or output %I9.9");
}

#[test]
fn numbers_are_calculated_with_the_usual_precedence() {
    assert_eq!(x("x : INT;", "x := 2 + 3 * 4 - 10 / 4;"), Value::Int(12));
    assert_eq!(x("x : INT;", "x := (2 + 3) * 4 MOD 7;"), Value::Int(6));
    assert_eq!(x("x : REAL;", "x := 10 / 4.0;"), Value::Real(2.5));
    assert_eq!(x("x : REAL;", "x := 7 / 2;"), Value::Real(3.0), "whole numbers divide whole");
    assert_eq!(x("x : INT;", "x := 2.6;"), Value::Int(3), "rounded");
    assert_eq!(x("x : INT;", "x := -(3 - 5) + 16#FF + 2#101;"), Value::Int(262));
    assert_eq!(x("x : INT;", "x := 5 / 0 + 7 MOD 0;"), Value::Int(0), "no fault");
    assert_eq!(x("x : BOOL;", "x := 3 < 4 AND 4 <= 4 AND 5 > 4 AND 5 >= 5 AND 1 <> 2 AND 1.0 = 1;"), Value::Bool(true));
    assert_eq!(x("x : BOOL;", "x := TRUE XOR TRUE OR FALSE;"), Value::Bool(false));
    assert_eq!(x("x : BOOL;", "x := NOT FALSE AND NOT (1 = 2);"), Value::Bool(true));
    assert_eq!(x("x : INT;", "x := (12 AND 10) OR 1;"), Value::Int(9), "bit by bit");
    assert_eq!(x("x : REAL := 1.5; y : INT := 2;", "x := x * y + REAL#0.25 + INT#1;"), Value::Real(4.25));
}

#[test]
fn times_are_written_and_calculated() {
    assert_eq!(x("x : TIME;", "x := T#1m30s + TIME#500ms - t#250ms;"), Value::Time(90.25));
    assert_eq!(x("x : TIME;", "x := T#2s * 3 / 4;"), Value::Time(1.5));
    assert_eq!(x("x : BOOL;", "x := T#1h > T#59m59s;"), Value::Bool(true));
    assert_eq!(x("x : REAL;", "x := TIME_TO_REAL(T#1.5s);"), Value::Real(1.5));
    assert_eq!(Value::Time(1.5).text(), "T#1.5s");
    assert_eq!(Value::parse("t#1m", Type::Time), Some(Value::Time(60.0)));
    assert_eq!(Value::parse("2,5", Type::Time), Some(Value::Time(2.5)));
    assert_eq!(error("VAR x : TIME; END_VAR x := T#5parsecs;").message, "T#5parsecs is not a time");
    assert_eq!(error("VAR x : TIME; END_VAR x := T#1s + 1;").message, "+ does not take TIME and INT");
}

#[test]
fn functions_work_on_numbers_and_times() {
    assert_eq!(x("x : REAL;", "x := ABS(-2.5) + SQRT(16) + MAX(1, 2.5) + MIN(4, 3);"), Value::Real(12.0));
    assert_eq!(x("x : INT;", "x := LIMIT(0, 12, 10) + LIMIT(0, -3, 10) + ABS(-4) + TRUNC(2.9);"), Value::Int(16));
    assert_eq!(x("x : INT;", "x := SEL(Start, 1, 2) + SEL(NOT Start, 10, 20);"), Value::Int(21));
    assert_eq!(x("x : TIME;", "x := MAX(T#1s, T#3s);"), Value::Time(3.0));
    assert_eq!(x("x : INT;", "x := REAL_TO_INT(2.4) + BOOL_TO_INT(TRUE);"), Value::Int(3));
    assert_eq!(x("x : REAL;", "x := SQRT(-1) + LN(0);"), Value::Real(0.0), "no fault");
    assert_eq!(error("VAR x : INT; END_VAR x := MAX(1);").message, "MAX takes 2 values");
    assert_eq!(error("VAR x : INT; END_VAR x := SEL(1, 2, 3);").message, "SEL does not take these values");
    assert_eq!(error("VAR x : INT; END_VAR x := HYPOT(1, 2);").message, "Unknown function HYPOT");
}

#[test]
fn branches_and_cases_choose_what_runs() {
    let body = "IF Level < 10.0 THEN x := 1; ELSIF Level < 20.0 THEN x := 2; ELSE x := 3; END_IF;";
    let mut plc = Plc::new(&format!("VAR x : INT; END_VAR {body}"));
    for (level, expected) in [(5.0, 1), (15.0, 2), (25.0, 3)] {
        plc.set("Level", Value::Real(level));
        plc.scan(0.01);
        assert_eq!(plc.get("x"), Value::Int(expected));
    }
    let case = "CASE step OF\n 0: x := 10;\n 1, 2: x := 20;\n 3..5: x := 30; step := 0;\n -1: x := -10;\nELSE x := 99;\nEND_CASE";
    let mut plc = Plc::new(&format!("VAR x, step : INT; END_VAR {case}"));
    for (step, expected) in [(0, 10), (2, 20), (4, 30), (-1, -10), (7, 99)] {
        plc.set("step", Value::Int(step));
        plc.scan(0.01);
        assert_eq!(plc.get("x"), Value::Int(expected), "step {step}");
    }
    assert_eq!(plc.get("step"), Value::Int(7));
}

#[test]
fn loops_run_until_they_are_done_or_left() {
    assert_eq!(x("x, i : INT;", "FOR i := 1 TO 10 DO x := x + i; END_FOR;"), Value::Int(55));
    assert_eq!(x("x, i : INT;", "FOR i := 10 TO 1 BY -3 DO x := x + i; END_FOR"), Value::Int(22));
    assert_eq!(x("x, i : INT;", "FOR i := 1 TO 10 DO IF i > 3 THEN EXIT; END_IF; x := x + i; END_FOR; x := x + 100;"), Value::Int(106));
    assert_eq!(x("x : INT;", "WHILE x < 5 DO x := x + 2; END_WHILE;"), Value::Int(6));
    assert_eq!(x("x : INT;", "REPEAT x := x + 1; UNTIL x >= 3 END_REPEAT;"), Value::Int(3));
    assert_eq!(x("x : INT;", "x := 1; RETURN; x := 2;"), Value::Int(1));
    let mut plc = Plc::new("VAR x : INT; END_VAR WHILE TRUE DO\n x := x + 1;\nEND_WHILE;");
    let fault = plc.program.scan(&mut plc.mem, 0.01).expect_err("the loop does not end");
    assert_eq!((fault.line, fault.message.as_str()), (1, "The loop does not end within a cycle"));
}

#[test]
fn a_timer_delays_and_a_counter_counts_the_edges() {
    let source = "VAR\n  Delay : TON;\n  Count : CTU;\n  Edge : R_TRIG;\n  n : INT;\n  done : BOOL;\nEND_VAR\nDelay(IN := Start, PT := T#1s);\nMotor := Delay.Q;\nEdge(CLK := Motor);\nCount(CU := Edge.Q, R := Stop, PV := 2, Q => done, CV => n);";
    let mut plc = Plc::new(source);
    plc.set("Start", Value::Bool(true));
    for _ in 0..50 {
        plc.scan(0.01);
    }
    assert_eq!(plc.get("Motor"), Value::Bool(false), "half a second is not enough");
    let delay = plc.program.var("delay").unwrap();
    let elapsed = plc.mem.field(&plc.program, delay, "ET").unwrap();
    assert!(elapsed.ty() == Type::Time && (elapsed.number() - 0.49).abs() < 1e-6, "{elapsed:?}");
    for _ in 0..60 {
        plc.scan(0.01);
    }
    assert_eq!((plc.get("Motor"), plc.get("n"), plc.get("done")), (Value::Bool(true), Value::Int(1), Value::Bool(false)));
    plc.set("Start", Value::Bool(false));
    plc.scan(0.01);
    plc.set("Start", Value::Bool(true));
    for _ in 0..110 {
        plc.scan(0.01);
    }
    assert_eq!((plc.get("n"), plc.get("done")), (Value::Int(2), Value::Bool(true)), "the second rising edge");
    plc.set("Stop", Value::Bool(true));
    plc.scan(0.01);
    assert_eq!(plc.get("n"), Value::Int(0));
    assert_eq!(plc.mem.field(&plc.program, delay, "Q"), Some(Value::Bool(true)));
    assert_eq!(plc.mem.field(&plc.program, delay, "CV"), None);
    assert_eq!(plc.mem.field(&plc.program, plc.program.var("n").unwrap(), "Q"), None);
}

#[test]
fn the_inputs_of_a_block_can_be_set_one_by_one() {
    let mut plc = Plc::new("VAR Hold : RS; END_VAR\nHold.S := Start;\nHold.R1 := Stop;\nHold();\nMotor := Hold.Q1;");
    plc.set("Start", Value::Bool(true));
    plc.scan(0.01);
    plc.set("Start", Value::Bool(false));
    plc.scan(0.01);
    assert_eq!(plc.get("Motor"), Value::Bool(true));
    plc.set("Stop", Value::Bool(true));
    plc.scan(0.01);
    assert_eq!(plc.get("Motor"), Value::Bool(false));
}

#[test]
fn comments_and_the_frame_of_a_program_are_skipped() {
    let source = "PROGRAM Main\n(* a comment\n over two lines *)\nVAR x : INT := 4; END_VAR // the rest of the line\nx := x /* inside */ + 1;\nEND_PROGRAM";
    let mut plc = Plc::new(source);
    plc.scan(0.01);
    plc.scan(0.01);
    assert_eq!(plc.get("X"), Value::Int(6), "the variable keeps its value between the cycles");
    assert_eq!(error("x := 1; (* open").message, "The comment does not end");
}

#[test]
fn what_is_wrong_is_named_with_its_line() {
    for (source, line, message) in [
        ("Motor := Start\nMotor := Stop;", 2, "; expected instead of MOTOR"),
        ("Motor := Start", 1, "; expected at the end of the program"),
        ("\n\nLamp := TRUE;", 3, "Unknown variable LAMP"),
        ("Motor := Lamp;", 1, "Unknown variable LAMP"),
        ("Motor := 5;", 1, "INT found where BOOL is expected"),
        ("VAR x : INT; END_VAR\nx := Start + 1;", 2, "+ does not take BOOL and INT"),
        ("VAR x : STRING; END_VAR", 1, "Unknown type STRING"),
        ("VAR x : INT; x : BOOL; END_VAR", 1, "X is declared twice"),
        ("VAR Start : BOOL; END_VAR", 1, "START is declared twice"),
        ("VAR t : TON; END_VAR\nt(IN := Start, PV := 3);", 2, "TON has no input or output PV"),
        ("VAR t : TON; END_VAR\nt.Q := TRUE;", 2, "TON has no input Q"),
        ("VAR t : TON; END_VAR\nMotor := t.CV;", 2, "TON has no input or output CV"),
        ("VAR r : REAL; END_VAR\nFOR r := 1 TO 3 DO END_FOR;", 2, "R is not a variable for whole numbers"),
        ("IF Start THEN Motor := TRUE;", 1, "END_IF expected at the end of the program"),
        ("END_IF;", 1, "Unexpected END_IF"),
        ("Motor := ;", 1, "A value expected instead of ;"),
        ("Motor := Start ?", 1, "Unexpected ?"),
        ("VAR x : INT := Level; END_VAR", 1, "The first value of a variable has to be a constant"),
        ("VAR x : INT; END_VAR CASE x OF 1: x := 2; END_IF", 1, "END_CASE expected instead of END_IF"),
    ] {
        let found = error(source);
        assert_eq!((found.line, found.message.as_str()), (line, message), "{source}");
    }
}

#[test]
fn values_are_written_and_read_as_text() {
    assert_eq!([Value::Bool(true).text(), Value::Int(-5).text(), Value::Real(2.50).text(), Value::Real(3.0).text()], ["TRUE", "-5", "2.5", "3"]);
    assert_eq!(Value::parse(" on ", Type::Bool), Some(Value::Bool(true)));
    assert_eq!(Value::parse("0", Type::Bool), Some(Value::Bool(false)));
    assert_eq!(Value::parse("maybe", Type::Bool), None);
    assert_eq!(Value::parse("2,6", Type::Int), Some(Value::Int(3)));
    assert_eq!(Value::parse("2,6", Type::Real), Some(Value::Real(2.6)));
    assert_eq!(Value::Real(2.6).cast(Type::Int).cast(Type::Bool).cast(Type::Real), Value::Real(1.0));
    assert_eq!(Value::zero(Type::Time).ty(), Type::Time);
}
