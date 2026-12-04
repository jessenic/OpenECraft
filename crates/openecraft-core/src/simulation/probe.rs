//! What a measuring instrument would show at a wire or a symbol of a page of the
//! running simulation, and the signal a probe there follows over time.

use super::flow::Flow;
use super::pressure::Spot;
use super::trace::Signal;
use super::Run;
use crate::model::simulation::Fault;
use crate::netlist::Netlist;

/// The values at a wire or a symbol. A value that makes no sense there is none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    /// Name of the potential or tag of the device.
    pub name: String,
    /// Of a wire: its voltage against earth or the reference of its circuit; of a
    /// symbol: the largest voltage across its paths. V.
    pub voltage: Option<f64>,
    pub alternating: bool,
    /// A.
    pub current: Option<f64>,
    /// Power taken by the loads of a symbol, W.
    pub power: Option<f64>,
    /// A symbol that switches: it has left its rest position.
    pub actuated: Option<bool>,
    /// A symbol with loads: they have the voltage to work.
    pub works: Option<bool>,
    /// A motor that runs: it turns forward.
    pub forward: Option<bool>,
    /// What is wrong with the device of a symbol.
    pub fault: Option<Fault>,
    /// A protective device with data: what it has taken of the heat that trips it
    /// (0 to 1).
    pub heat: Option<f64>,
    /// A motion: where it is on its way, %.
    pub position: Option<f64>,
    /// A wire that is the core of a cable: the voltage it loses, V, and that in
    /// percent of the voltage it is fed with.
    pub drop: Option<(f64, f64)>,
    /// A motor: its speed, % of the one it runs at.
    pub speed: Option<f64>,
    /// A hose or a fluid power device: its pressure, bar.
    pub pressure: Option<f64>,
    /// What runs through a hose or a fluid power device, l/min.
    pub flow: Option<f64>,
    /// A cylinder: the speed of its piston, m/s.
    pub velocity: Option<f64>,
}

/// The reading at the symbol of a motion: a cylinder with its tag.
pub fn motion(run: &Run, tag: &str) -> Option<Reading> {
    let m = run.circuit().motions.iter().position(|m| m.name == tag)?;
    Some(Reading { name: tag.to_string(), position: Some(run.position(m) * 100.0), ..Default::default() })
}

/// The reading at a wire: no voltage where no source reaches, the current where the
/// wires of the page tell it (`flows`: `flow::page`).
pub fn wire(run: &Run, nl: &Netlist, flows: &[Flow], wire: u64) -> Option<Reading> {
    let net = *nl.wire_net.get(&wire)?;
    if nl.nets[net].fluid {
        return None;
    }
    let c = run.circuit();
    let node = c.wire_node(wire, net);
    let lead = c.wire_lead(wire);
    let current = flows.iter().filter(|f| f.wire == wire).map(|f| f.amps).fold(None, |m: Option<f64>, a| Some(m.map_or(a, |m| m.max(a))));
    let drop = lead.map(|l| run.lead_drop(l)).filter(|_| run.fed(node)).map(|(lost, fed)| (lost, if fed > 1e-9 { lost / fed * 100.0 } else { 0.0 }));
    Some(Reading {
        name: lead.map_or_else(|| c.nodes[node].name.clone(), |l| format!("{} ({})", c.nodes[node].name, c.leads[l].name())),
        voltage: run.fed(node).then(|| run.voltage(node).abs()),
        alternating: run.alternating(node),
        current: lead.map(|l| run.lead_current(l).abs()).or(current),
        drop,
        ..Default::default()
    })
}

/// The reading at a symbol that takes part in the simulation.
pub fn symbol(run: &Run, symbol: u64) -> Option<Reading> {
    let c = run.circuit();
    let e = c.element(symbol)?;
    let element = &c.elements[e];
    let kinds = || element.branches.clone().map(|b| c.branches[b].kind);
    let loads = kinds().any(|k| matches!(k, super::Kind::Load { .. } | super::Kind::Input { .. }));
    let poles = kinds().any(|k| matches!(k, super::Kind::Pole { .. }));
    let paths = !element.branches.is_empty();
    Some(Reading {
        name: element.tag.clone(),
        voltage: paths.then(|| run.element_voltage(e)),
        alternating: element.branches.clone().any(|b| run.alternating(c.branches[b].a) || run.alternating(c.branches[b].b)),
        current: paths.then(|| run.element_current(e)),
        power: loads.then(|| run.power(e)),
        actuated: poles.then(|| run.actuated(e)),
        works: loads.then(|| run.works(e)),
        forward: run.rotation(e),
        fault: run.fault(element.device),
        heat: run.heat(element.device),
        speed: c.machine(e).map(|m| run.speed(m) * 100.0),
        ..Default::default()
    })
}

/// The reading at a hose or a symbol of a fluid power plan.
pub fn fluid(run: &Run, nl: &Netlist, id: u64) -> Option<Reading> {
    let (plan, state) = (&run.circuit().fluid, run.fluid());
    let line = |l: usize| Reading { name: plan.lines[l].name.clone(), pressure: state.pressure.get(l).copied(), flow: state.flow.get(l).copied(), ..Default::default() };
    if let Some(&net) = nl.wire_net.get(&id) {
        return plan.line(net).map(line);
    }
    let at = |l: usize| state.pressure.get(l).copied().unwrap_or(0.0);
    let highest = |lines: &mut dyn Iterator<Item = usize>| lines.map(at).fold(None, |m: Option<f64>, p| Some(m.map_or(p, |m| m.max(p))));
    let mut r = match plan.spot(id)? {
        Spot::Line(l) => Reading { flow: None, ..line(l) },
        Spot::Passage(i) => Reading { pressure: highest(&mut [plan.passages[i].a.line, plan.passages[i].b.line].into_iter()), ..Default::default() },
        Spot::Source(i) => Reading { pressure: Some(at(plan.sources[i].port.line)), ..Default::default() },
        Spot::Valve(i) => Reading { pressure: highest(&mut plan.valves[i].ports.iter().flatten().map(|p| p.line)), actuated: Some(run.valve(i)), ..Default::default() },
        Spot::Cylinder(i) => {
            let (cap, rod) = state.chambers.get(i).copied().unwrap_or_default();
            let c = &plan.cylinders[i];
            Reading { pressure: Some(cap.max(rod)), velocity: state.speed.get(i).map(|v| v.abs()), position: c.motion.map(|m| run.position(m) * 100.0), ..Default::default() }
        }
    };
    if !matches!(plan.spot(id), Some(Spot::Line(_))) {
        r.flow = Some(state.through(id));
    }
    r.name = plan.tag(id).to_string();
    Some(r)
}

/// The reading at whatever of a page has the id: a wire, a hose or a symbol.
pub fn at(run: &Run, nl: &Netlist, flows: &[Flow], id: u64) -> Option<Reading> {
    wire(run, nl, flows, id).or_else(|| symbol(run, id)).or_else(|| fluid(run, nl, id))
}

/// What a probe at a wire or a symbol follows: the voltage of the wire, the current
/// through the device of the symbol.
pub fn signal(run: &Run, nl: &Netlist, id: u64) -> Option<Signal> {
    let c = run.circuit();
    if let Some(&net) = nl.wire_net.get(&id) {
        return if nl.nets[net].fluid { c.fluid.line(net).map(Signal::Pressure) } else { Some(Signal::Voltage(c.wire_node(id, net))) };
    }
    c.element(id).map(|e| Signal::Current(c.elements[e].device))
}

#[cfg(test)]
mod tests;
