//! The standard function blocks of IEC 61131-3 a program can declare: timers, edge
//! detection, counters and flip-flops. A block keeps its state between the cycles.

use super::{Type, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// On delay.
    Ton,
    /// Off delay.
    Tof,
    /// Pulse.
    Tp,
    /// Rising edge.
    RTrig,
    /// Falling edge.
    FTrig,
    /// Up counter.
    Ctu,
    /// Down counter.
    Ctd,
    /// Flip-flop, set dominant.
    Sr,
    /// Flip-flop, reset dominant.
    Rs,
}

/// An input or output of a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// IN of the timers, CLK of the edge detection, CU and CD of the counters.
    In,
    Pt,
    Q,
    Et,
    Reset,
    Load,
    Set,
    Pv,
    Cv,
}

impl Kind {
    pub fn named(name: &str) -> Option<Kind> {
        Some(match name {
            "TON" => Kind::Ton,
            "TOF" => Kind::Tof,
            "TP" => Kind::Tp,
            "R_TRIG" => Kind::RTrig,
            "F_TRIG" => Kind::FTrig,
            "CTU" => Kind::Ctu,
            "CTD" => Kind::Ctd,
            "SR" => Kind::Sr,
            "RS" => Kind::Rs,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Ton => "TON",
            Kind::Tof => "TOF",
            Kind::Tp => "TP",
            Kind::RTrig => "R_TRIG",
            Kind::FTrig => "F_TRIG",
            Kind::Ctu => "CTU",
            Kind::Ctd => "CTD",
            Kind::Sr => "SR",
            Kind::Rs => "RS",
        }
    }

    /// The input or output with the name (in capitals): the field, its type and
    /// whether the program sets it.
    pub fn field(self, name: &str) -> Option<(Field, Type, bool)> {
        use Kind::*;
        Some(match (self, name) {
            (Ton | Tof | Tp, "IN") | (RTrig | FTrig, "CLK") | (Ctu, "CU") | (Ctd, "CD") => (Field::In, Type::Bool, true),
            (Ton | Tof | Tp, "PT") => (Field::Pt, Type::Time, true),
            (Ton | Tof | Tp, "ET") => (Field::Et, Type::Time, false),
            (Ton | Tof | Tp | RTrig | FTrig | Ctu | Ctd, "Q") | (Sr | Rs, "Q1") => (Field::Q, Type::Bool, false),
            (Ctu, "R" | "RESET") | (Sr, "R" | "RESET") | (Rs, "R1" | "RESET1") => (Field::Reset, Type::Bool, true),
            (Ctd, "LD" | "LOAD") => (Field::Load, Type::Bool, true),
            (Sr, "S1" | "SET1") | (Rs, "S" | "SET") => (Field::Set, Type::Bool, true),
            (Ctu | Ctd, "PV") => (Field::Pv, Type::Int, true),
            (Ctu | Ctd, "CV") => (Field::Cv, Type::Int, false),
            _ => return None,
        })
    }
}

/// The state of a block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Block {
    input: bool,
    pt: f64,
    q: bool,
    et: f64,
    reset: bool,
    load: bool,
    set: bool,
    pv: i64,
    cv: i64,
    /// The input at the last call.
    before: bool,
    /// The time runs since `start`.
    timing: bool,
    start: f64,
}

impl Block {
    pub fn get(&self, field: Field) -> Value {
        match field {
            Field::In => Value::Bool(self.input),
            Field::Pt => Value::Time(self.pt),
            Field::Q => Value::Bool(self.q),
            Field::Et => Value::Time(self.et),
            Field::Reset => Value::Bool(self.reset),
            Field::Load => Value::Bool(self.load),
            Field::Set => Value::Bool(self.set),
            Field::Pv => Value::Int(self.pv),
            Field::Cv => Value::Int(self.cv),
        }
    }

    pub fn set(&mut self, field: Field, value: Value) {
        match field {
            Field::In => self.input = value.truth(),
            Field::Pt => self.pt = value.number(),
            Field::Reset => self.reset = value.truth(),
            Field::Load => self.load = value.truth(),
            Field::Set => self.set = value.truth(),
            Field::Pv => self.pv = value.number().round() as i64,
            // Outputs are not set.
            Field::Q | Field::Et | Field::Cv => {}
        }
    }

    /// The time since the start, at most the time set.
    fn elapsed(&self, now: f64) -> f64 {
        (now - self.start).clamp(0.0, self.pt.max(0.0))
    }

    fn timer(&mut self, kind: Kind, now: f64) {
        // A hair less than the time set counts: the cycles do not add up exactly.
        let over = |b: &Block| b.elapsed(now) >= b.pt - 1e-9;
        match kind {
            Kind::Ton if self.input => {
                if !self.timing {
                    (self.timing, self.start) = (true, now);
                }
                (self.et, self.q) = (self.elapsed(now), over(self));
            }
            Kind::Ton => (self.timing, self.et, self.q) = (false, 0.0, false),
            Kind::Tof if self.input => (self.timing, self.et, self.q) = (false, 0.0, true),
            Kind::Tof if self.q => {
                if !self.timing {
                    (self.timing, self.start) = (true, now);
                }
                (self.et, self.q) = (self.elapsed(now), !over(self));
                self.timing = self.q;
            }
            Kind::Tp if self.timing => {
                self.et = self.elapsed(now);
                self.q = !over(self);
                if !self.q && !self.input {
                    (self.timing, self.et) = (false, 0.0);
                }
            }
            Kind::Tp if self.input && !self.before => (self.timing, self.start, self.q, self.et) = (true, now, self.pt > 0.0, 0.0),
            _ => {}
        }
    }

    /// Calls the block at the time `now` (s).
    pub fn call(&mut self, kind: Kind, now: f64) {
        match kind {
            Kind::Ton | Kind::Tof | Kind::Tp => self.timer(kind, now),
            Kind::RTrig => self.q = self.input && !self.before,
            Kind::FTrig => self.q = !self.input && self.before,
            Kind::Ctu => {
                if self.reset {
                    self.cv = 0;
                } else if self.input && !self.before {
                    self.cv = self.cv.saturating_add(1);
                }
                self.q = self.cv >= self.pv;
            }
            Kind::Ctd => {
                if self.load {
                    self.cv = self.pv;
                } else if self.input && !self.before {
                    self.cv = self.cv.saturating_sub(1);
                }
                self.q = self.cv <= 0;
            }
            Kind::Sr => self.q = self.set || (!self.reset && self.q),
            Kind::Rs => self.q = !self.reset && (self.set || self.q),
        }
        self.before = self.input;
    }
}

#[cfg(test)]
mod tests;
