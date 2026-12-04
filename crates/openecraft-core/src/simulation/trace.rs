//! What a running simulation recorded: the states of the devices and the values at
//! the probes over time. The simulation knows steady states only, so every trace is a
//! step function. Drawn as a timing diagram through `render::Draw` and written as CSV.

use super::{Drive, Run};
use crate::geom::{p, P};
use crate::model::VAnchor;
use crate::render::{Draw, Ink};
use crate::symbols::Anchor;

/// What a trace follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Signal {
    /// A device is on: it has left its rest position; one nothing moves: its loads work.
    State(usize),
    /// Voltage of a node, V.
    Voltage(usize),
    /// Largest current through a device, A.
    Current(usize),
    /// Power taken by a device, W.
    Power(usize),
    /// A digital input or output of the PLC is on.
    Point(usize),
    /// Where a motion is on its way, %.
    Position(usize),
    /// Pressure of a hose line, bar.
    Pressure(usize),
}

impl Signal {
    pub fn unit(self) -> &'static str {
        match self {
            Signal::State(_) | Signal::Point(_) => "",
            Signal::Voltage(_) => "V",
            Signal::Current(_) => "A",
            Signal::Power(_) => "W",
            Signal::Position(_) => "%",
            Signal::Pressure(_) => "bar",
        }
    }

    /// Changes evenly between the times it was noted at: a line, not steps.
    pub fn ramp(self) -> bool {
        matches!(self, Signal::Position(_))
    }

    /// On or off, drawn between two levels.
    pub fn digital(self) -> bool {
        matches!(self, Signal::State(_) | Signal::Point(_))
    }

    pub fn value(self, run: &Run) -> f64 {
        match self {
            Signal::State(d) => {
                let on = if run.circuit().devices[d].drive == Drive::None { run.device_works(d) } else { run.is_on(d) };
                f64::from(u8::from(on))
            }
            Signal::Voltage(n) => run.voltage(n).abs(),
            Signal::Current(d) => run.device_current(d),
            Signal::Power(d) => run.device_power(d),
            Signal::Point(i) => f64::from(u8::from(run.point_value(i).truth())),
            Signal::Position(m) => run.position(m) * 100.0,
            Signal::Pressure(line) => run.fluid().pressure.get(line).copied().unwrap_or(0.0),
        }
    }

    /// The tag of the device or the name of the potential, with the letter of the
    /// quantity: `-K1`, `U +24V`, `I -M1`, `P -M1`.
    pub fn name(self, run: &Run) -> String {
        let c = run.circuit();
        match self {
            Signal::State(d) => c.devices[d].tag.clone(),
            Signal::Voltage(n) => format!("U {}", c.nodes[n].name),
            Signal::Current(d) => format!("I {}", c.devices[d].tag),
            Signal::Power(d) => format!("P {}", c.devices[d].tag),
            Signal::Point(i) => format!("{} {}", c.points[i].address, c.points[i].name),
            Signal::Position(m) => c.motions[m].name.clone(),
            Signal::Pressure(line) => format!("p {}", c.fluid.lines[line].name),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Trace {
    pub signal: Signal,
    pub name: String,
    /// Time and the value from then on, in the order of time.
    pub points: Vec<(f64, f64)>,
}

impl Trace {
    /// The value at a time (0 before the trace began).
    pub fn at(&self, time: f64) -> f64 {
        let before = self.points.iter().rev().find(|q| q.0 <= time + 1e-12);
        if let (true, Some(a), Some(b)) = (self.signal.ramp(), before, self.points.iter().find(|q| q.0 > time + 1e-12)) {
            return a.1 + (b.1 - a.1) * (time - a.0) / (b.0 - a.0);
        }
        before.map_or(0.0, |q| q.1)
    }

    pub fn max(&self) -> f64 {
        self.points.iter().map(|q| q.1).fold(0.0, f64::max)
    }

    /// Notes a value that changes evenly: what lies on the line of the two points
    /// before moves the last of them. Another value at the time of the last point is
    /// a step: the value was put there by hand.
    fn ramp(&mut self, time: f64, v: f64) {
        let n = self.points.len();
        let Some(&last) = self.points.last() else { return };
        if last.0 >= time {
            if (last.1 - v).abs() > 1e-9 {
                if n >= 2 && self.points[n - 2].0 >= time {
                    self.points[n - 1].1 = v;
                } else {
                    self.points.push((last.0, v));
                }
            }
            return;
        }
        if n >= 2 {
            let (a, b) = (self.points[n - 2], self.points[n - 1]);
            let off = (b.0 - a.0) * (v - a.1) - (b.1 - a.1) * (time - a.0);
            if off.abs() <= 1e-6 * (time - a.0).max(1.0) {
                self.points[n - 1] = (time, v);
                return;
            }
        }
        self.points.push((time, v));
    }
}

/// The most changes a trace keeps.
const MAX_POINTS: usize = 20_000;

/// The traces of a simulation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recorder {
    pub traces: Vec<Trace>,
}

impl Recorder {
    /// The states of all devices with a tag and of the digital inputs and outputs
    /// of the PLC.
    pub fn states(run: &Run) -> Recorder {
        let mut rec = Recorder::default();
        for (i, d) in run.circuit().devices.iter().enumerate() {
            if !d.tag.is_empty() {
                rec.add(run, Signal::State(i));
            }
        }
        for (i, p) in run.circuit().points.iter().enumerate() {
            if !p.analog() {
                rec.add(run, Signal::Point(i));
            }
        }
        for m in 0..run.circuit().motions.len() {
            rec.add(run, Signal::Position(m));
        }
        rec
    }

    pub fn has(&self, signal: Signal) -> bool {
        self.traces.iter().any(|t| t.signal == signal)
    }

    /// Follows a signal from now on. False if it is followed already.
    pub fn add(&mut self, run: &Run, signal: Signal) -> bool {
        if self.has(signal) {
            return false;
        }
        self.traces.push(Trace { signal, name: signal.name(run), points: vec![(run.time(), signal.value(run))] });
        true
    }

    pub fn remove(&mut self, signal: Signal) {
        self.traces.retain(|t| t.signal != signal);
    }

    /// Notes the values that changed since the last sample.
    pub fn sample(&mut self, run: &Run) {
        let time = run.time();
        for t in &mut self.traces {
            let v = t.signal.value(run);
            if t.signal.ramp() {
                t.ramp(time, v);
            } else {
                let Some(last) = t.points.last_mut() else { continue };
                if (last.1 - v).abs() <= 1e-9 * v.abs().max(1.0) {
                    continue;
                }
                if last.0 >= time {
                    last.1 = v;
                } else {
                    t.points.push((time, v));
                }
            }
            // A simulation left running forgets its oldest changes.
            if t.points.len() > MAX_POINTS {
                t.points.drain(..MAX_POINTS / 2);
            }
        }
    }

    /// The traces as CSV up to the time `end`: a line for every time a value changed.
    pub fn csv(&self, end: f64) -> String {
        let mut times: Vec<f64> = self.traces.iter().flat_map(|t| t.points.iter().map(|q| q.0)).chain([end]).filter(|t| *t <= end).collect();
        times.sort_by(f64::total_cmp);
        times.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        let mut out = String::from("t [s]");
        for t in &self.traces {
            out.push(';');
            out.push_str(&t.name);
            if !t.signal.unit().is_empty() {
                out.push_str(&format!(" [{}]", t.signal.unit()));
            }
        }
        out.push('\n');
        for time in times {
            out.push_str(&format!("{time:.4}"));
            for t in &self.traces {
                out.push_str(&format!(";{}", super::scenario::rounded(t.at(time))));
            }
            out.push('\n');
        }
        out
    }
}

/// Height of the row of a trace, width of the names and height of the time axis (mm).
pub const ROW: f32 = 8.0;
pub const NAMES: f32 = 32.0;
pub const AXIS: f32 = 7.0;
const TEXT: f32 = 2.6;

/// Height of the diagram of `traces` traces, mm.
pub fn height(traces: usize) -> f32 {
    traces as f32 * ROW + AXIS
}

/// A step of the time axis that gives five to ten marks: 1, 2 or 5 times a power of ten.
pub fn tick(span: f64) -> f64 {
    let raw = (span / 8.0).max(1e-6);
    let pow = 10f64.powf(raw.log10().floor());
    [1.0, 2.0, 5.0, 10.0].into_iter().map(|m| m * pow).find(|s| *s >= raw * (1.0 - 1e-9)).unwrap_or(10.0 * pow)
}

/// Draws the traces between the times `from` and `to` as a diagram `width` mm wide:
/// the names at the left, a row per trace, the time axis below.
pub fn draw(d: &mut dyn Draw, rec: &Recorder, from: f64, to: f64, width: f32) {
    let span = (to - from).max(1e-6);
    let x = |t: f64| NAMES + (((t - from) / span).clamp(0.0, 1.0) as f32) * (width - NAMES - 1.0);
    let bottom = rec.traces.len() as f32 * ROW;
    // Time axis with its marks through all rows.
    let step = tick(span);
    let mut t = (from / step).ceil() * step;
    while t <= to + 1e-9 {
        d.line(p(x(t), 0.0), p(x(t), bottom + 1.0), 0.1, Ink::Frame, true);
        d.text(p(x(t), bottom + 1.5), &format!("{} s", super::scenario::rounded(t)), TEXT, Anchor::Center, VAnchor::Top, Ink::Text);
        t += step;
    }
    d.line(p(NAMES, bottom), p(width - 1.0, bottom), 0.18, Ink::Frame, false);
    for (i, trace) in rec.traces.iter().enumerate() {
        let (top, base) = (i as f32 * ROW + 1.6, (i + 1) as f32 * ROW - 1.6);
        d.text(p(1.0, (top + base) / 2.0), &trace.name, TEXT, Anchor::Left, VAnchor::Middle, Ink::Text);
        let max = match trace.signal {
            s if s.digital() => 1.0,
            Signal::Position(_) => 100.0,
            _ => trace.max().max(1e-9),
        };
        let y = |v: f64| base - ((v / max).clamp(0.0, 1.0) as f32) * (base - top);
        // Nothing is known of a probe before it was put.
        let start = trace.points.first().map_or(from, |q| q.0.max(from));
        let mut last = trace.at(start);
        let mut pts: Vec<P> = vec![p(x(start), y(last))];
        for &(time, v) in trace.points.iter().filter(|q| q.0 > start && q.0 <= to) {
            if !trace.signal.ramp() {
                pts.push(p(x(time), y(last)));
            }
            pts.push(p(x(time), y(v)));
            last = v;
        }
        pts.push(p(x(to), y(if trace.signal.ramp() { trace.at(to) } else { last })));
        let ink = if trace.signal.digital() { Ink::Color(super::live::ACTUATED) } else { Ink::Color(super::live::LIVE) };
        if start <= to {
            d.poly(&pts, false, 0.35, ink, false);
        }
        if !trace.signal.digital() {
            d.text(p(width - 1.5, top - 1.2), &format!("{} {}", super::scenario::rounded(max), trace.signal.unit()), TEXT * 0.8, Anchor::Right, VAnchor::Top, Ink::Text);
        }
    }
}

#[cfg(test)]
mod tests;
