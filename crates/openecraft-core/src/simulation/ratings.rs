//! The electrical data of the devices: from their properties, otherwise from their
//! parts, otherwise an assumed value that the circuit lists.

use crate::loads::{demand, parse_apparent, parse_power};
use crate::electrical::value_with_unit;
use crate::model::Project;
use crate::parts::{FnKind, Part};
use crate::properties::{stored, Object};
use crate::sizing::{device_parts, parse_current, parse_voltage};
use openecraft_i18n::tr;

/// Power of a load.
pub(super) struct Rating {
    /// Apparent power, VA.
    pub power: f64,
    pub cos: f64,
    /// Rated voltage of the data, V.
    pub voltage: Option<f64>,
    /// The power is a default of its kind, not data of the device.
    pub assumed: bool,
}

/// The value a device assumes without data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assumed {
    /// Power of a load, W.
    Power,
    /// Voltage of a source or a load, V.
    Voltage,
    /// Time setting of a timer, s.
    Time,
    /// Secondary voltage of a transformer, V.
    Secondary,
    /// Starting current of a motor, as a multiple of its rated one.
    Starting,
    /// Time a motor takes to its speed, s.
    RunUp,
    /// Diameter of the piston of a cylinder, mm.
    Piston,
    /// Stroke of a cylinder, mm.
    Stroke,
    /// Pressure of a source, bar.
    Pressure,
    /// What a flow control valve lets through at a pressure loss of 1 bar, l/min.
    Flow,
}

impl Assumed {
    pub fn title(self) -> &'static str {
        match self {
            Assumed::Power => tr("Power"),
            Assumed::Voltage => tr("Voltage"),
            Assumed::Time => tr("Time setting"),
            Assumed::Secondary => tr("Secondary voltage"),
            Assumed::Starting => tr("Starting current ratio"),
            Assumed::RunUp => tr("Run-up time"),
            Assumed::Piston => tr("Piston diameter"),
            Assumed::Stroke => tr("Stroke"),
            Assumed::Pressure => tr("Operating pressure"),
            Assumed::Flow => tr("Flow rate"),
        }
    }

    /// The name in machine readable output.
    pub fn name(self) -> &'static str {
        match self {
            Assumed::Power => "power",
            Assumed::Voltage => "voltage",
            Assumed::Time => "time_setting",
            Assumed::Secondary => "secondary_voltage",
            Assumed::Starting => "starting_ratio",
            Assumed::RunUp => "runup_time",
            Assumed::Piston => "piston_diameter",
            Assumed::Stroke => "stroke",
            Assumed::Pressure => "operating_pressure",
            Assumed::Flow => "flow_rate",
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Assumed::Power => "W",
            Assumed::Voltage | Assumed::Secondary => "V",
            Assumed::Time | Assumed::RunUp => "s",
            Assumed::Starting => "",
            Assumed::Piston | Assumed::Stroke => "mm",
            Assumed::Pressure => "bar",
            Assumed::Flow => "l/min",
        }
    }
}

/// A value of the simulation that no data of the project gives.
#[derive(Clone, Debug, PartialEq)]
pub struct Assumption {
    pub device: String,
    pub what: Assumed,
    pub value: f64,
}

pub(super) fn number(prj: &Project, tag: &str, key: &str) -> Option<f64> {
    stored(prj, &Object::Device(tag.into()), key)?.trim().replace(',', ".").parse().ok()
}

/// The part of a device with a function of this kind, otherwise its first part.
fn part_of<'a>(prj: &'a Project, tag: &str, kind: FnKind) -> Option<&'a Part> {
    let parts = device_parts(prj, tag);
    parts.iter().find(|p| p.functions.iter().any(|f| f.kind == kind)).or(parts.first()).copied()
}

/// Power without data: what a device of the kind typically takes.
fn typical(kind: FnKind) -> (f64, f64) {
    match kind {
        FnKind::Coil => (3.0, 1.0),
        FnKind::Valve | FnKind::Brake => (5.0, 1.0),
        FnKind::Signal => (1.0, 1.0),
        FnKind::Heater => (1000.0, 1.0),
        FnKind::Motor3 => (750.0, 0.8),
        FnKind::Motor1 => (250.0, 0.8),
        FnKind::MotorDc => (100.0, 1.0),
        _ => (10.0, 1.0),
    }
}

fn coil_power(prj: &Project, tag: &str, p: Option<&Part>) -> Option<f64> {
    number(prj, tag, "device.holding_power").or_else(|| p?.tech_value("Coil power").and_then(parse_power).map(f64::from))
}

/// Power of a signal device, a valve or a brake from its data, at the voltage `u`.
fn small_power(p: &Part, u: f64) -> Option<f64> {
    let consumption = || {
        let v = p.tech_value("Current consumption")?;
        value_with_unit(v, "mA").map(|ma| ma / 1000.0).or_else(|| parse_current(v)).map(|a| f64::from(a) * u)
    };
    parse_power(&p.power).or_else(|| p.tech_value("Coil power").and_then(parse_power)).map(f64::from).or_else(consumption)
}

/// The power and rated voltage of a load. `u` is the voltage of its circuit, for
/// data given as a current.
pub(super) fn of_load(prj: &Project, tag: &str, kind: FnKind, u: f64, three_phase: bool) -> Rating {
    let part = part_of(prj, tag, kind);
    let voltage = match kind {
        FnKind::Coil | FnKind::Valve | FnKind::Brake => number(prj, tag, "device.coil_voltage"),
        _ => None,
    }
    .or_else(|| number(prj, tag, "device.rated_voltage"))
    .or_else(|| part.and_then(|p| parse_voltage(&p.voltage)).map(f64::from));
    let at = voltage.unwrap_or(u);
    let found = match kind {
        FnKind::Coil => coil_power(prj, tag, part).map(|w| (w, 1.0)),
        FnKind::Valve | FnKind::Brake | FnKind::Signal => coil_power(prj, tag, None).or_else(|| small_power(part?, at)).map(|w| (w, 1.0)),
        FnKind::Heater => part.and_then(|p| parse_power(&p.power)).map(|w| (f64::from(w), 1.0)),
        _ => part.and_then(|p| demand(p, kind, u as f32, three_phase)).filter(|d| d.1 > 0.0).map(|(w, va)| (f64::from(va), f64::from(w / va).clamp(0.05, 1.0))),
    };
    let (power, cos) = found.unwrap_or_else(|| typical(kind));
    Rating { power: power.max(1e-6), cos, voltage, assumed: found.is_none() }
}

/// Starting current of a motor as a multiple of its rated one and the time it takes
/// to its speed in s, as far as the device or its part tells them.
pub(super) fn start(prj: &Project, tag: &str, kind: FnKind) -> (Option<f64>, Option<f64>) {
    let locked = || {
        let part = part_of(prj, tag, kind)?;
        let text = part.tech_value("Locked rotor current")?;
        let rated = parse_current(&part.current).map(f64::from);
        match (value_with_unit(text, "A").map(f64::from), rated) {
            (Some(amps), Some(rated)) if amps > rated => Some(amps / rated),
            _ => {
                let from = text.find(|c: char| c.is_ascii_digit())?;
                text[from..].chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ',')).collect::<String>().replace(',', ".").parse().ok()
            }
        }
    };
    let ratio = number(prj, tag, "device.starting_ratio").or_else(locked).filter(|r| *r >= 1.0);
    (ratio, number(prj, tag, "device.runup_time").filter(|t| *t > 0.0))
}

/// Voltage of a battery or a generator.
pub(super) fn source_voltage(prj: &Project, tag: &str, kind: FnKind) -> Option<f64> {
    number(prj, tag, "device.rated_voltage").or_else(|| part_of(prj, tag, kind).and_then(|p| parse_voltage(&p.voltage)).map(f64::from))
}

pub(super) struct ConverterData {
    /// Rated input voltage, V.
    pub input: Option<f64>,
    /// Output voltage, V.
    pub output: Option<f64>,
    /// Rated output current, A.
    pub current: Option<f64>,
    pub efficiency: f64,
}

/// The voltages of a text like "230 V AC / 24 V DC".
fn two_voltages(text: &str) -> (Option<f64>, Option<f64>) {
    match text.split_once('/') {
        Some((a, b)) => (parse_voltage(a.trim()).map(f64::from), parse_voltage(b.trim()).map(f64::from)),
        None => (None, parse_voltage(text).map(f64::from)),
    }
}

pub(super) fn converter(prj: &Project, tag: &str) -> ConverterData {
    let part = part_of(prj, tag, FnKind::PowerSupply);
    let (input, output) = part.map(|p| two_voltages(&p.voltage)).unwrap_or((None, None));
    let efficiency = part.and_then(|p| p.tech_value("Efficiency")).and_then(|v| value_with_unit(v, "%")).map(|v| f64::from(v) / 100.0).filter(|e| (0.1..=1.0).contains(e)).unwrap_or(0.9);
    ConverterData { input, output, current: part.and_then(|p| parse_current(&p.current)).map(f64::from), efficiency }
}

pub(super) struct TransformerData {
    pub primary: Option<f64>,
    pub secondary: Option<f64>,
    /// Rated power, VA.
    pub power: f64,
}

pub(super) fn transformer(prj: &Project, tag: &str) -> TransformerData {
    let part = part_of(prj, tag, FnKind::Transformer);
    let text = part.map(|p| if p.voltage.contains('/') { p.voltage.as_str() } else { p.description.as_str() }).unwrap_or("");
    let (primary, secondary) = match two_voltages(text) {
        (Some(a), Some(b)) => (Some(a), Some(b)),
        _ => (None, None),
    };
    let power = part.and_then(|p| parse_apparent(&p.power).or_else(|| parse_apparent(&p.description))).map(f64::from).unwrap_or(100.0);
    TransformerData { primary, secondary, power }
}

/// Pick-up and drop-out time of a relay in s, and its time setting if it has one.
pub(super) fn times(prj: &Project, tag: &str) -> (f64, f64, Option<f64>) {
    let ms = |key: &str, default: f64| number(prj, tag, key).map(|v| v / 1000.0).unwrap_or(default).max(0.001);
    (ms("device.pickup_time", 0.02), ms("device.dropout_time", 0.01), number(prj, tag, "device.time_setting").filter(|t| *t >= 0.0))
}

/// Time the contacts of a device bounce for when they close, s: the one set on it,
/// otherwise a typical one of what moves it.
pub(super) fn bounce(prj: &Project, tag: &str, drive: super::Drive) -> f64 {
    let typical = match drive {
        super::Drive::Coil => 0.003,
        super::Drive::Hand => 0.005,
        _ => 0.0,
    };
    number(prj, tag, "device.bounce_time").map(|ms| ms / 1000.0).unwrap_or(typical).max(0.0)
}

/// The time function set on a device: `Some(true)` on-delay, `Some(false)` off-delay.
pub(super) fn time_function(prj: &Project, tag: &str) -> Option<bool> {
    match stored(prj, &Object::Device(tag.into()), "device.time_function")? {
        "On-delay" | "Star-delta" => Some(true),
        "Off-delay" => Some(false),
        _ => None,
    }
}
