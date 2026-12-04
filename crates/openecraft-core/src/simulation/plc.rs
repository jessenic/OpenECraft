//! The PLC of the simulation: its inputs and outputs as points of the circuit, the
//! program it runs cycle by cycle (`super::st`) and the values forced by hand.
//!
//! A digital input reads the voltage at its connection point, an output is a source
//! of the control voltage while it is on; analog points take 0 to 10 V as 0 to 27648
//! (a real number: the volts). Without a program the outputs are what is forced.

use super::st::{self, Io, Memory, Program, Type, Value};

/// What a digital input takes at its rated voltage, W: about 3 mA at 24 V.
pub const INPUT_POWER: f64 = 0.07;
/// Resistance of an analog input, Ω.
pub const ANALOG_INPUT: f64 = 100_000.0;
/// Resistance of an output that is on, Ω.
pub const OUTPUT_R: f64 = 0.1;
/// A digital input is on from this part of its rated voltage.
pub const HIGH: f64 = 0.5;
/// The whole range of an analog point: its number and its voltage.
pub const RAW_FULL: f64 = 27648.0;
pub const VOLTS_FULL: f64 = 10.0;
/// Cycle time of a PLC that has none set, s.
pub const CYCLE: f64 = 0.01;

/// An input or output of the PLC in the circuit.
#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    /// Name of its variable in the program.
    pub name: String,
    pub address: String,
    pub card: String,
    pub input: bool,
    pub ty: Type,
    /// Id of its symbol and the connection point of the signal.
    pub symbol: u64,
    pub pin: usize,
    pub node: usize,
    pub branch: usize,
    /// Voltage of the signal: a digital point is on with it.
    pub rated: f64,
}

impl Point {
    pub fn analog(&self) -> bool {
        self.ty != Type::Bool
    }

    /// The voltage an output gives for a value.
    pub fn volts(&self, value: Value) -> f64 {
        match (self.ty, value) {
            (Type::Bool, v) => {
                if v.truth() {
                    self.rated
                } else {
                    0.0
                }
            }
            (Type::Real, v) => v.number(),
            (_, v) => v.number() / RAW_FULL * VOLTS_FULL,
        }
    }

    /// The value an input reads from a voltage; `fed`: a source reaches the point.
    pub fn reads(&self, volts: f64, fed: bool) -> Value {
        match self.ty {
            Type::Bool => Value::Bool(fed && volts >= HIGH * self.rated),
            Type::Real => Value::Real(volts),
            _ => Value::Int((volts / VOLTS_FULL * RAW_FULL).round() as i64),
        }
    }
}

/// The type of the variable of a point with the data type of a PLC tool.
pub fn type_of(analog: Option<&str>) -> Type {
    match analog.map(str::to_uppercase).as_deref() {
        None => Type::Bool,
        Some("REAL" | "LREAL" | "FLOAT") => Type::Real,
        Some(_) => Type::Int,
    }
}

/// A variable of the PLC: an input or output, or one of its program.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Variable {
    Point(usize),
    /// Index into the variables of the program.
    Slot(usize),
}

/// A row of the watch table.
#[derive(Clone, Debug, PartialEq)]
pub struct Watch {
    pub variable: Variable,
    pub name: String,
    pub address: String,
    pub ty: Type,
    /// What the type is called: `BOOL`, or `TON` for a function block.
    pub type_name: &'static str,
    pub value: Value,
    /// An input (`true`) or an output of the PLC; none: a variable of the program.
    pub input: Option<bool>,
    pub forced: bool,
    /// What a function block shows: `Q TRUE, ET T#0.5s`.
    pub block: String,
}

/// The PLC of a running simulation.
pub struct Controller {
    program: Option<Program>,
    memory: Memory,
    error: Option<st::Error>,
    /// Per point: its value, and the one forced by hand.
    values: Vec<Value>,
    forced: Vec<Option<Value>>,
    cycle: f64,
    /// When the next cycle starts.
    next: f64,
    scans: u64,
}

impl Controller {
    /// The PLC before its first cycle; a program that cannot be read leaves it
    /// stopped with the error.
    pub fn new(points: &[Point], source: &str, cycle: f64) -> Controller {
        let io: Vec<Io> = points.iter().map(|p| Io { name: p.name.clone(), address: p.address.clone(), ty: p.ty }).collect();
        let (program, error) = if source.trim().is_empty() {
            (None, None)
        } else {
            match Program::compile(source, &io) {
                Ok(p) => (Some(p), None),
                Err(e) => (None, Some(e)),
            }
        };
        let memory = program.as_ref().map(Program::memory).unwrap_or_default();
        Controller {
            program,
            memory,
            error,
            values: points.iter().map(|p| Value::zero(p.ty)).collect(),
            forced: vec![None; points.len()],
            cycle: if cycle > 0.0 { cycle.max(0.001) } else { CYCLE },
            next: 0.0,
            scans: 0,
        }
    }

    /// The program runs: there is one and no error has stopped it.
    pub fn running(&self) -> bool {
        self.program.is_some() && self.error.is_none()
    }

    pub fn program(&self) -> Option<&Program> {
        self.program.as_ref()
    }

    /// Why the PLC is stopped.
    pub fn error(&self) -> Option<&st::Error> {
        self.error.as_ref()
    }

    /// Cycles so far.
    pub fn scans(&self) -> u64 {
        self.scans
    }

    /// Cycle time, s.
    pub fn cycle(&self) -> f64 {
        self.cycle
    }

    /// The value of a point after the last cycle.
    pub fn value(&self, point: usize) -> Value {
        self.values[point]
    }

    pub fn forced(&self, point: usize) -> Option<Value> {
        self.forced[point]
    }

    pub(super) fn next_scan(&self) -> Option<f64> {
        self.running().then_some(self.next)
    }

    /// The voltage an output gives now; 0: it is off.
    pub(super) fn drive(&self, points: &[Point], point: usize) -> f64 {
        points[point].volts(self.values[point])
    }

    fn output(&self, points: &[Point], point: usize) -> Value {
        let ty = points[point].ty;
        self.forced[point].unwrap_or_else(|| if self.running() { self.memory.values[point].cast(ty) } else { Value::zero(ty) })
    }

    /// Sets the outputs from the program and what is forced. True if one changed.
    fn write(&mut self, points: &[Point]) -> bool {
        let mut changed = false;
        for i in (0..points.len()).filter(|&i| !points[i].input) {
            let value = self.output(points, i);
            changed |= value != self.values[i];
            self.values[i] = value;
        }
        changed
    }

    /// One cycle at the time `now`: the inputs are read (`inputs`: what each point
    /// measures), the program runs, the outputs are set. True if an output changed.
    pub(super) fn scan(&mut self, points: &[Point], inputs: &[Value], now: f64) -> bool {
        self.next = if self.next + self.cycle > now { self.next + self.cycle } else { now + self.cycle };
        self.scans += 1;
        for i in (0..points.len()).filter(|&i| points[i].input) {
            self.values[i] = self.forced[i].unwrap_or(inputs[i]);
            if let Some(slot) = self.memory.values.get_mut(i) {
                *slot = self.values[i];
            }
        }
        if let Some(program) = &self.program {
            if let Err(e) = program.scan(&mut self.memory, now) {
                self.error = Some(e);
            }
        }
        self.write(points)
    }

    /// Forces a point to a value, or lets it go. True if an output changed.
    pub(super) fn force(&mut self, points: &[Point], point: usize, value: Option<Value>) -> bool {
        self.forced[point] = value.map(|v| v.cast(points[point].ty));
        self.write(points)
    }

    /// Writes a variable of the program; the program may write it again.
    pub(super) fn set(&mut self, slot: usize, value: Value) {
        if let Some(var) = self.program.as_ref().and_then(|p| p.vars.get(slot)) {
            self.memory.values[slot] = value.cast(var.ty);
        }
    }

    /// The value of a variable of the program.
    pub fn get(&self, slot: usize) -> Option<Value> {
        self.program.as_ref().filter(|p| slot < p.vars.len()).map(|_| self.memory.values[slot])
    }

    /// The variable of the program with a name or an address.
    pub fn find(&self, points: &[Point], name: &str) -> Option<Variable> {
        let (plain, key) = (name.trim(), st::address_key(name));
        if let Some(i) = points.iter().position(|p| p.name.eq_ignore_ascii_case(plain) || st::address_key(&p.address) == key) {
            return Some(Variable::Point(i));
        }
        let slot = self.program.as_ref()?.var(name)?;
        Some(if slot < points.len() { Variable::Point(slot) } else { Variable::Slot(slot) })
    }

    /// What a function block shows of itself.
    fn block(&self, program: &Program, slot: usize) -> String {
        ["Q", "Q1", "ET", "CV"].into_iter().filter_map(|f| self.memory.field(program, slot, f).map(|v| format!("{f} {}", v.text()))).collect::<Vec<_>>().join(", ")
    }

    /// The variables of the program after the points, as the watch table lists them.
    pub(super) fn variables(&self, points: usize) -> Vec<Watch> {
        let Some(program) = &self.program else { return Vec::new() };
        program
            .vars
            .iter()
            .enumerate()
            .skip(points)
            .map(|(slot, var)| Watch {
                variable: Variable::Slot(slot),
                name: var.name.clone(),
                address: var.address.clone().unwrap_or_default(),
                ty: var.ty,
                type_name: var.block.map_or(var.ty.name(), |kind| kind.name()),
                value: self.memory.values[slot],
                input: None,
                forced: false,
                block: if var.block.is_some() { self.block(program, slot) } else { String::new() },
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
