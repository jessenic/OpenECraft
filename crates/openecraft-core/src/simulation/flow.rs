//! Which way the currents run through the wires of a page. The simulation knows the
//! currents through the devices; the wires of a potential on a page form a tree
//! between the connection points, so the current through every piece of wire follows
//! from the currents that enter and leave at its ends. Pieces whose current cannot be
//! told (wires in a ring, more than one place where the potential leaves the page)
//! are left out.

use super::{Phasor, Run};
use crate::geom::{dist_to_segment, P};
use crate::model::{Page, Project};
use crate::netlist::Netlist;
use std::collections::HashMap;

/// Current through a piece of a wire. A direct current runs from `from` to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flow {
    pub wire: u64,
    pub from: P,
    pub to: P,
    pub amps: f64,
    pub alternating: bool,
}

/// Smallest current shown, A.
const MIN: f64 = 1e-4;

/// A place on the page (20 steps per mm) in a net.
type Place = ((i32, i32), usize);

fn place(q: P, net: usize) -> Place {
    (((q.x * 20.0).round() as i32, (q.y * 20.0).round() as i32), net)
}

fn dist(a: P, b: P) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

/// The current a symbol feeds into the wire at one of its connection points.
fn pin_current(run: &Run, element: usize, pin: usize) -> Phasor {
    let c = run.circuit();
    let mut sum = Phasor::ZERO;
    for b in c.elements[element].branches.clone() {
        let pins = c.branches[b].pins;
        if pins.0 == pin {
            sum -= run.current(b);
        }
        if pins.1 == Some(pin) {
            sum += run.current(b);
        }
    }
    sum
}

/// The connection points of the page with the current they feed into their net; none
/// where it is not known (symbols outside the simulation, transformers).
fn feeds(run: &Run, prj: &Project, nl: &Netlist, page: &Page) -> Vec<(P, usize, Option<Phasor>)> {
    let c = run.circuit();
    let mut out = Vec::new();
    for s in &page.symbols {
        let Some(def) = prj.symbol(&s.sym) else { continue };
        // A symbol without paths of its own (a potential) feeds what the others take.
        let element = c.element(s.id).filter(|e| !c.elements[*e].branches.is_empty() && !c.transformers.iter().any(|t| t.element == *e));
        for i in 0..def.pins.len() {
            let Some(&net) = nl.pin_net.get(&(s.id, i)) else { continue };
            out.push((def.pin_world(i, s.pos, s.rot, s.mirror), net, element.map(|e| pin_current(run, e, i))));
        }
    }
    out
}

/// The wires cut where a connection point or the end of another wire of their net
/// lies on them: wire, net and the two ends of each piece.
fn pieces(nl: &Netlist, page: &Page, points: &[(P, usize)]) -> Vec<(u64, usize, P, P)> {
    let mut out = Vec::new();
    for w in &page.wires {
        let Some(&net) = nl.wire_net.get(&w.id) else { continue };
        if nl.nets[net].fluid {
            continue;
        }
        let mut cuts: Vec<(f32, P)> = Vec::new();
        if w.bend.is_none() {
            let inside = |q: P| dist_to_segment(q, w.a, w.b) < 0.03 && dist(q, w.a) > 0.05 && dist(q, w.b) > 0.05;
            cuts = points.iter().filter(|(q, n)| *n == net && inside(*q)).map(|(q, _)| (dist(w.a, *q), *q)).collect();
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            cuts.dedup_by(|a, b| (a.0 - b.0).abs() < 0.05);
        }
        let mut from = w.a;
        for (_, q) in cuts {
            out.push((w.id, net, from, q));
            from = q;
        }
        out.push((w.id, net, from, w.b));
    }
    out
}

/// The currents through the edges of a forest from the currents fed in at its nodes
/// (`feed`; none: not known): per edge the current from its first to its second node.
/// None for the edges of a part with a ring or with more than one unknown.
fn solve(nodes: usize, edges: &[(usize, usize)], feed: &mut [Option<Phasor>]) -> Vec<Option<Phasor>> {
    let mut uf = super::Uf::new(nodes);
    let mut ring = vec![false; nodes];
    for &(a, b) in edges {
        if uf.find(a) == uf.find(b) {
            let root = uf.find(a);
            ring[root] = true;
        } else {
            let (was_a, was_b) = (ring[uf.find(a)], ring[uf.find(b)]);
            uf.union(a, b);
            let root = uf.find(a);
            ring[root] = was_a || was_b;
        }
    }
    // The one unknown of a part takes what the others leave.
    let roots: Vec<usize> = (0..nodes).map(|n| uf.find(n)).collect();
    let mut unknown: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut sum: HashMap<usize, Phasor> = HashMap::new();
    for (n, fed) in feed.iter().enumerate() {
        match fed {
            Some(i) => {
                let s = sum.entry(roots[n]).or_insert(Phasor::ZERO);
                *s += *i;
            }
            None => unknown.entry(roots[n]).or_default().push(n),
        }
    }
    for (root, list) in &unknown {
        if let [one] = list.as_slice() {
            feed[*one] = Some(Phasor::ZERO - sum.get(root).copied().unwrap_or(Phasor::ZERO));
        } else {
            ring[*root] = true;
        }
    }
    // Leaves hand their current to the node they hang on.
    let mut degree = vec![0usize; nodes];
    for &(a, b) in edges {
        degree[a] += 1;
        degree[b] += 1;
    }
    let mut out: Vec<Option<Phasor>> = vec![None; edges.len()];
    let mut open: Vec<bool> = edges.iter().map(|e| !ring[roots[e.0]]).collect();
    let mut leaves: Vec<usize> = (0..nodes).filter(|n| degree[*n] == 1).collect();
    while let Some(n) = leaves.pop() {
        let Some(e) = (0..edges.len()).find(|&e| open[e] && (edges[e].0 == n || edges[e].1 == n)) else { continue };
        open[e] = false;
        let other = if edges[e].0 == n { edges[e].1 } else { edges[e].0 };
        let i = feed[n].unwrap_or(Phasor::ZERO);
        out[e] = Some(if edges[e].0 == n { i } else { Phasor::ZERO - i });
        feed[other] = Some(feed[other].unwrap_or(Phasor::ZERO) + i);
        degree[other] -= 1;
        if degree[other] == 1 {
            leaves.push(other);
        }
    }
    out
}

/// The currents through the pieces of the wires of a page.
pub fn page(run: &Run, prj: &Project, nl: &Netlist, page_i: usize) -> Vec<Flow> {
    let Some(page) = prj.pages.get(page_i) else { return Vec::new() };
    let feeds = feeds(run, prj, nl, page);
    let mut points: Vec<(P, usize)> = feeds.iter().map(|f| (f.0, f.1)).collect();
    for w in &page.wires {
        if let Some(&net) = nl.wire_net.get(&w.id) {
            points.extend([(w.a, net), (w.b, net)]);
        }
    }
    let pieces = pieces(nl, page, &points);
    let mut index: HashMap<Place, usize> = HashMap::new();
    let mut node = |q: P, net: usize| {
        let n = index.len();
        *index.entry(place(q, net)).or_insert(n)
    };
    let edges: Vec<(usize, usize)> = pieces.iter().map(|&(_, net, a, b)| (node(a, net), node(b, net))).collect();
    let fed: Vec<(usize, Option<Phasor>)> = feeds.iter().map(|&(q, net, i)| (node(q, net), i)).collect();
    let mut feed: Vec<Option<Phasor>> = vec![Some(Phasor::ZERO); index.len()];
    for (n, i) in fed {
        feed[n] = match (feed[n], i) {
            (Some(a), Some(b)) => Some(a + b),
            _ => None,
        };
    }
    let currents = solve(feed.len(), &edges, &mut feed);
    let c = run.circuit();
    let mut out = Vec::new();
    for (&(wire, net, a, b), i) in pieces.iter().zip(currents) {
        let Some(i) = i.filter(|i| i.abs() >= MIN) else { continue };
        let alternating = run.alternating(c.net_node(net));
        let (from, to) = if !alternating && i.re < 0.0 { (b, a) } else { (a, b) };
        out.push(Flow { wire, from, to, amps: i.abs(), alternating });
    }
    out
}

#[cfg(test)]
mod tests;
