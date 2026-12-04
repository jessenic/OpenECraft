use super::*;
use crate::builtin::testing::*;
use crate::{DeclaredDeviceModel, Origin, Text};
use openecraft_core::analysis::Analysis;
use openecraft_core::sample;

fn relay() -> Session {
    with_project(sample::example("self_holding_relay").unwrap())
}

fn device(list: &Value, tag: &str) -> Value {
    list.as_array().unwrap().iter().find(|d| d["tag"].as_str().unwrap().ends_with(tag)).unwrap_or_else(|| panic!("no device {tag}")).clone()
}

#[test]
fn scenarios_are_set_listed_renamed_and_deleted() {
    let mut s = relay();
    let v = run(&mut s, "set_simulation_scenario", json!({ "name": "Start", "steps": "press -S2; wait 0.2; expect -K1 on" })).unwrap();
    assert_eq!(v["steps"], json!(["set -S2 on", "wait 0.2", "expect -K1 on"]));
    assert!(run(&mut s, "set_simulation_scenario", json!({ "name": "Start", "steps": "jump" })).unwrap_err().contains("Cannot read the simulation step"));
    run(&mut s, "set_simulation_scenario", json!({ "name": "Stop", "description": "Stops the motor" })).unwrap();
    assert!(run(&mut s, "set_simulation_scenario", json!({ "name": "Stop", "new_name": "Start" })).unwrap_err().contains("already exists"));
    run(&mut s, "set_simulation_scenario", json!({ "name": "Stop", "new_name": "Halt" })).unwrap();
    let list = run(&mut s, "list_simulation_scenarios", json!({})).unwrap();
    let names: Vec<&str> = list["scenarios"].as_array().unwrap().iter().map(|x| x["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Start", "Halt"]);
    assert_eq!(list["scenarios"][1]["description"], "Stops the motor");
    // The scenarios are part of the project file.
    let prj = s.project().unwrap();
    assert_eq!(Project::from_json(&prj.to_json()).unwrap().simulation, prj.simulation);
    run(&mut s, "delete_simulation_scenario", json!({ "name": "Halt" })).unwrap();
    assert!(run(&mut s, "delete_simulation_scenario", json!({ "name": "Halt" })).unwrap_err().contains("No scenario named Halt"));
}

#[test]
fn simulate_plays_steps_and_returns_the_state() {
    let mut s = relay();
    let v = run(&mut s, "simulate", json!({ "steps": "press -S2; wait 0.2; release -S2; wait 0.5; expect -K1 on; expect -P2 works; expect -K1 current > 100; press -X9" })).unwrap();
    assert_eq!(v["passed"], false);
    let passed: Vec<bool> = v["steps"].as_array().unwrap().iter().map(|x| x["passed"].as_bool().unwrap()).collect();
    assert_eq!(passed, [true, true, true, true, true, false, false, false]);
    assert_eq!(v["steps"][4], json!({ "step": "expect -K1 on", "time": 0.7, "passed": true }));
    assert!(v["steps"][6]["found"].as_f64().unwrap() > 0.0);
    assert_eq!(v["steps"][7]["error"], "unknown_device");
    let k1 = device(&v["state"]["devices"], "-K1");
    assert_eq!(k1["on"], true);
    assert!(k1["current"].as_f64().unwrap() > 0.0 && k1["power"].as_f64().unwrap() > 0.0);
    assert_eq!(v["state"]["time"], 0.7);
    let events = v["state"]["events"].as_array().unwrap();
    assert!(events.iter().any(|e| e["device"].as_str().unwrap().ends_with("-K1") && e["on"] == true));
    assert!(v["state"]["potentials"].as_array().unwrap().iter().any(|p| p["fed"] == true && p["voltage"].as_f64().unwrap() > 0.0));
    // Without steps: the circuit at rest.
    let rest = run(&mut s, "simulate", json!({})).unwrap();
    assert_eq!((rest["passed"].clone(), rest["state"]["time"].clone()), (json!(true), json!(0.0)));
    assert_eq!(device(&rest["state"]["devices"], "-K1")["on"], false);
    // A scenario of the project.
    run(&mut s, "set_simulation_scenario", json!({ "name": "Start", "steps": "press -S2; wait 0.2; expect -K1 on" })).unwrap();
    assert_eq!(run(&mut s, "simulate", json!({ "scenario": "Start" })).unwrap()["passed"], true);
    assert!(run(&mut s, "simulate", json!({ "scenario": "Nope" })).unwrap_err().contains("No scenario named Nope"));
}

#[test]
fn the_devices_of_the_circuit_are_listed() {
    let mut s = relay();
    let v = run(&mut s, "list_simulation_devices", json!({})).unwrap();
    let (start, k1) = (device(&v["devices"], "-S2"), device(&v["devices"], "-K1"));
    assert_eq!((start["drive"].as_str(), start["operable"].as_bool(), start["latching"].as_bool()), (Some("hand"), Some(true), Some(false)));
    assert_eq!((k1["drive"].as_str(), k1["operable"].as_bool()), (Some("coil"), Some(false)));
    assert!(k1["functions"].as_array().unwrap().contains(&json!("Coil")));
    assert!(v["assumptions"].is_array());
}

#[test]
fn the_check_plays_the_scenarios_and_the_reports_show_them() {
    let mut s = relay();
    run(&mut s, "set_simulation_scenario", json!({ "name": "Start", "steps": "expect -K1 on" })).unwrap();
    let prj = s.project().unwrap();
    let an = Analysis::build(prj);
    let found = s.plugins.check(prj, &an);
    assert!(found.iter().any(|i| i.check == "simulation_scenarios" && i.message().ends_with("-K1 is off, expected on")));
    for (name, rows) in [("simulation_operating_point", true), ("simulation_assumptions", false), ("simulation_scenarios", true)] {
        let table = (s.plugins.report(name).unwrap().run)(prj, &an).unwrap();
        assert!(!rows || !table.rows.is_empty(), "{name}");
    }
}

/// A plugin whose model makes the start button of the example a normally closed one.
struct Opener(String);

impl Plugin for Opener {
    fn info(&self) -> Info {
        Info { id: "opener".into(), name: Text::Owned("Opener".into()), version: "1".into(), description: Text::Owned(String::new()) }
    }

    fn register(&self, reg: &mut Registry) -> Result<(), String> {
        let model: DeclaredDeviceModel = serde_json::from_value(json!({ "name": "opener", "symbols": [self.0], "kind": "PushbuttonNc", "drive": "hand", "paths": [{ "type": "pole", "a": 0, "b": 1, "closes": false }] })).map_err(|e| e.to_string())?;
        reg.device_model(model.model()?);
        Ok(())
    }
}

#[test]
fn a_simulation_is_exported_as_pictures_and_values() {
    let mut s = relay();
    run(&mut s, "set_simulation_scenario", json!({ "name": "Start", "steps": "press -S2; wait 0.5; release -S2; wait 0.5" })).unwrap();
    let prj = s.project().unwrap();
    let an = Analysis::build(prj);
    let export = |name: &str, args: Value| {
        let e = s.plugins.exporter(name).unwrap_or_else(|| panic!("no export {name}"));
        (e.run)(prj, &an, &Args(args.as_object().unwrap())).map(|x| x.text().unwrap())
    };
    let page = openecraft_core::structure::page_full_name(prj.pages.iter().find(|p| p.symbols.iter().any(|x| x.tag.ends_with("-K1"))).unwrap());
    let rest = export("simulation_svg", json!({ "page": page })).unwrap();
    let on = export("simulation_svg", json!({ "page": page, "scenario": "Start" })).unwrap();
    assert!(rest.starts_with("<svg") && on.starts_with("<svg") && rest != on, "the scenario changes the picture");
    assert!(export("simulation_svg", json!({ "page": "no such page" })).is_err());
    assert!(export("simulation_svg", json!({ "page": page, "scenario": "Stop" })).unwrap_err().contains("Stop"));
    assert!(export("simulation_pdf", json!({ "steps": "press -S2" })).unwrap().starts_with("%PDF"));
    let csv = export("simulation_traces", json!({ "scenario": "Start" })).unwrap();
    let head = csv.lines().next().unwrap();
    assert!(head.starts_with("t [s];") && head.contains("-K1") && head.contains("-S2"), "{head}");
    assert!(csv.lines().count() >= 4 && csv.lines().last().unwrap().starts_with("1.0000;"), "{csv}");
    assert_eq!(export("simulation_traces", json!({})).unwrap(), "t [s]\n0.0000\n", "nothing changes at rest");
    let timing = export("simulation_timing", json!({ "scenario": "Start" })).unwrap();
    assert!(timing.starts_with("<svg") && timing.contains("-K1"));
}

#[test]
fn the_device_models_of_other_plugins_reach_the_simulation() {
    let mut s = relay();
    let k1_at_rest = |s: &mut Session| device(&run(s, "simulate", json!({})).unwrap()["state"]["devices"], "-K1")["on"].clone();
    assert_eq!(k1_at_rest(&mut s), false);
    let start = s.project().unwrap().pages.iter().flat_map(|p| &p.symbols).find(|x| x.tag.ends_with("-S2")).unwrap().sym.clone();
    s.plugins.add(&Opener(start), Origin::External("opener".into())).unwrap();
    assert!(s.plugins.device_models().any(|m| m.name == "opener") && s.plugins.device_models().next().unwrap().name == "contacts");
    assert_eq!(k1_at_rest(&mut s), true, "the start button is closed at rest");
    run(&mut s, "set_simulation_scenario", json!({ "name": "Rest", "steps": "expect -K1 off" })).unwrap();
    let issues = |s: &Session| {
        let prj = s.project().unwrap();
        s.plugins.check(prj, &Analysis::build(prj)).into_iter().filter(|i| i.check == "simulation_scenarios").count()
    };
    assert_eq!(issues(&s), 1);
    s.plugins.set_enabled("opener", false);
    assert_eq!(issues(&s), 0);
    assert_eq!(k1_at_rest(&mut s), false);
}

#[test]
fn the_program_of_the_plc_is_set_and_runs_in_the_simulation() {
    // The demo comes with a program.
    let mut prj = sample::demo_project();
    assert_eq!(run(&mut with_project(prj.clone()), "get_plc_program", json!({})).unwrap()["program"], sample::DEMO_PROGRAM);
    prj.simulation.program.clear();
    let mut s = with_project(prj);
    let empty = run(&mut s, "get_plc_program", json!({})).unwrap();
    assert_eq!((empty["program"].clone(), empty["cycle_ms"].clone(), empty["ok"].clone()), (json!(""), json!(10.0), json!(true)));
    let points: Vec<&str> = empty["points"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(points, ["Part_present", "Reset", "Motor_running", "Valve", "Fault"]);
    let bad = run(&mut s, "set_plc_program", json!({ "program": "Fault := Nothing;" })).unwrap();
    assert_eq!((bad["ok"].clone(), bad["error"]["line"].clone()), (json!(false), json!(1)));
    assert!(run(&mut s, "set_plc_program", json!({ "cycle_ms": 0 })).is_err());
    let set = run(&mut s, "set_plc_program", json!({ "program": "Fault := Reset;\r\n", "cycle_ms": 20 })).unwrap();
    assert_eq!((set["ok"].clone(), set["program"].clone(), set["cycle_ms"].clone()), (json!(true), json!("Fault := Reset;"), json!(20.0)));
    // The button -S4 at the input Reset lights the lamp at the output Fault.
    let v = run(&mut s, "simulate", json!({ "steps": "press -S4; wait 0.1; expect -P2 works; expect Fault on; set Reset off; wait 0.1; expect -P2 idle; free Reset; wait 0.1; expect Fault = 1" })).unwrap();
    assert_eq!(v["passed"], true, "{v}");
    let plc = &v["state"]["plc"];
    assert_eq!(plc["running"], true);
    let fault = plc["variables"].as_array().unwrap().iter().find(|x| x["name"] == "Fault").unwrap();
    assert_eq!((fault["value"].clone(), fault["io"].clone(), fault["address"].clone(), fault["forced"].clone()), (json!(true), json!("output"), json!("Q0.1"), json!(false)));
}

#[test]
fn faults_trips_and_the_direction_of_motors_are_part_of_the_steps_and_the_state() {
    let mut s = relay();
    let v = run(&mut s, "simulate", json!({ "steps": "fault -K1 short; wait 0.1; expect -F1 off" })).unwrap();
    assert_eq!(v["passed"], true, "{v}");
    assert_eq!(device(&v["state"]["devices"], "-K1")["fault"], "short");
    assert!(device(&v["state"]["devices"], "-F1").get("fault").is_none());
    let trips = v["state"]["trips"].as_array().unwrap();
    assert_eq!(trips.len(), 1);
    assert!(trips[0]["device"].as_str().unwrap().ends_with("-F1") && trips[0]["current"].as_f64().unwrap() > 60.0, "{trips:?}");
    assert_eq!(trips[0]["time"], 0.01);
    // At rest nothing has tripped.
    assert!(run(&mut s, "simulate", json!({})).unwrap()["state"].get("trips").is_none());
    // A motor that runs says how it turns.
    let mut s = with_project(sample::demo_project());
    let v = run(&mut s, "simulate", json!({ "steps": "press -S3; wait 0.2; release -S3; wait 0.5; expect -M1 forward" })).unwrap();
    assert_eq!(v["passed"], true, "{v}");
    assert_eq!(device(&v["state"]["devices"], "-M1")["turns"], "forward");
    assert!(device(&v["state"]["devices"], "-K1").get("turns").is_none());
}

#[test]
fn motions_are_listed_set_and_deleted_and_the_state_tells_where_they_are() {
    let mut s = with_project(sample::example("pneumatic_press").unwrap());
    let list = run(&mut s, "list_simulation_motions", json!({})).unwrap();
    let motions = list["motions"].as_array().unwrap();
    assert_eq!(motions.len(), 2);
    let names: Vec<String> = motions.iter().map(|m| m["name"].as_str().unwrap().to_string()).collect();
    let press = &motions[1];
    assert!(names[1].ends_with("-MM2") && press["derived"] == true && press["returns"] == true && press["time"] == 1.0, "{press}");
    assert!(press["forward"][0].as_str().unwrap().ends_with("-MB2") && press["switches"].as_array().unwrap().len() == 2, "{press}");
    let v = run(&mut s, "simulate", json!({ "steps": "set -S2 on; wait 0.5; expect -MM1 forward; wait 1.5; expect -MM1 on; expect -BG1 on" })).unwrap();
    assert_eq!(v["passed"], true, "{v}");
    assert_eq!(v["state"]["motions"], json!([{ "name": names[0], "position": 100.0, "moves": "rest" }, { "name": names[1], "position": 0.0, "moves": "rest" }]));
    let v = run(&mut s, "simulate", json!({ "steps": "set -S2 on; wait 0.5" })).unwrap();
    assert_eq!(v["state"]["motions"][0]["moves"], "forward");
    // A motion of the project with the name of a cylinder takes the place of the one made for it.
    let set = run(&mut s, "set_simulation_motion", json!({ "name": names[1], "forward": "-MB2", "returns": true, "time": 4, "switches": "-BG3 0-5, -BG2 95-100" })).unwrap();
    assert_eq!(set, json!({ "name": names[1], "forward": ["-MB2"], "back": [], "returns": true, "time": 4.0, "switches": [{ "device": "-BG3", "from": 0.0, "to": 5.0 }, { "device": "-BG2", "from": 95.0, "to": 100.0 }] }));
    let list = run(&mut s, "list_simulation_motions", json!({})).unwrap();
    let stored = list["motions"].as_array().unwrap().iter().find(|m| m["name"] == names[1].as_str()).unwrap();
    assert!(stored["derived"] == false && stored["time"] == 4.0 && list["motions"].as_array().unwrap().len() == 2, "{list}");
    let v = run(&mut s, "simulate", json!({ "steps": "set -S2 on; wait 1.5; press -S3; wait 2; expect -MM2 > 40; expect -MM2 < 60; expect -MM2 forward" })).unwrap();
    assert_eq!(v["passed"], true, "{v}");
    for (args, error) in [
        (json!({ "name": "Slide", "time": 0 }), "between 0.01 and 3600 s"),
        (json!({ "name": "Slide", "switches": "-BG1" }), "Cannot read the position switch: -BG1"),
        (json!({ "name": " " }), "name"),
    ] {
        assert!(run(&mut s, "set_simulation_motion", args).unwrap_err().contains(error), "{error}");
    }
    assert_eq!(s.project().unwrap().simulation.motions.len(), 1);
    // What the circuit lacks is told by the check.
    run(&mut s, "set_simulation_motion", json!({ "name": "Slide", "forward": "-MB9" })).unwrap();
    let prj = s.project().unwrap();
    let an = Analysis::build(prj);
    let found = s.plugins.check(prj, &an);
    let told: Vec<String> = found.iter().filter(|i| i.check == "simulation_motions").map(|i| i.message()).collect();
    assert_eq!(told, ["Motion Slide of the simulation: no device -MB9 in the circuit"]);
    assert_eq!(Project::from_json(&prj.to_json()).unwrap().simulation, prj.simulation);
    assert!(run(&mut s, "set_simulation_motion", json!({ "name": "Slide", "new_name": names[1] })).unwrap_err().contains("already exists"));
    assert_eq!(run(&mut s, "set_simulation_motion", json!({ "name": "Slide", "new_name": "Lift" })).unwrap()["name"], "Lift");
    run(&mut s, "delete_simulation_motion", json!({ "name": "Lift" })).unwrap();
    assert!(run(&mut s, "delete_simulation_motion", json!({ "name": "Lift" })).unwrap_err().contains("No motion named Lift"));
}

#[test]
fn the_options_are_set_and_the_state_tells_cables_motors_and_hoses() {
    let mut s = with_project(sample::example("pneumatic_press").unwrap());
    assert_eq!(run(&mut s, "set_simulation_options", json!({})).unwrap(), json!({ "contact_bounce": false }));
    assert_eq!(run(&mut s, "set_simulation_options", json!({ "contact_bounce": true })).unwrap(), json!({ "contact_bounce": true }));
    assert!(s.project().unwrap().simulation.bounce);
    assert_eq!(run(&mut s, "set_simulation_options", json!({ "contact_bounce": false })).unwrap(), json!({ "contact_bounce": false }));
    // The clamp on its way: its hoses carry a flow, the press stands.
    let v = run(&mut s, "simulate", json!({ "steps": "set -S2 on; wait 0.5" })).unwrap();
    let state = &v["state"];
    let hoses = state["hoses"].as_array().unwrap();
    assert!(hoses.iter().all(|h| h["name"].as_str().unwrap().starts_with('H')), "{hoses:?}");
    assert!(hoses.iter().any(|h| h["pressure"].as_f64().unwrap() > 5.0) && hoses.iter().any(|h| h["flow"].as_f64().unwrap() > 0.0), "{hoses:?}");
    let cylinders = state["cylinders"].as_array().unwrap();
    assert_eq!(cylinders.len(), 2);
    assert!(cylinders[0]["tag"].as_str().unwrap().ends_with("-MM1") && cylinders[0]["speed"].as_f64().unwrap() > 0.05 && cylinders[1]["speed"] == 0.0, "{cylinders:?}");
    let prj = s.project().unwrap();
    let an = Analysis::build(prj);
    let pressures = (s.plugins.report("simulation_pressures").unwrap().run)(prj, &an).unwrap();
    assert!(pressures.rows.len() >= hoses.len() && pressures.rows[0][0] == "At rest", "{:?}", pressures.rows.first());
    // The conveyor: its motor at its speed behind 15 m of cable.
    let mut s = with_project(sample::demo_project());
    let v = run(&mut s, "simulate", json!({ "steps": "press -S3; wait 0.2; release -S3; wait 2; expect -M1 forward" })).unwrap();
    assert_eq!(v["passed"], true, "{v}");
    assert_eq!(device(&v["state"]["devices"], "-M1")["speed"], 100.0);
    assert!(device(&v["state"]["devices"], "-K1").get("speed").is_none());
    let cables = v["state"]["cables"].as_array().unwrap();
    assert!(cables.iter().all(|c| c["cable"].as_str().unwrap().ends_with("-W1")), "{cables:?}");
    let loaded: Vec<&Value> = cables.iter().filter(|c| c["current"].as_f64().unwrap() > 0.1).collect();
    assert!(loaded.len() >= 3 && loaded.iter().all(|c| c["voltage_drop"].as_f64().unwrap() > 0.0), "{cables:?}");
    let prj = s.project().unwrap();
    let an = Analysis::build(prj);
    let drop = (s.plugins.report("simulation_voltage_drop").unwrap().run)(prj, &an).unwrap();
    assert!(drop.rows.iter().any(|r| r[1].ends_with("-W1") && r[3] == "15 m"), "{:?}", drop.rows.first());
    assert!(run(&mut s, "simulate", json!({})).unwrap()["state"].get("hoses").is_none(), "no fluid power plan");
}
