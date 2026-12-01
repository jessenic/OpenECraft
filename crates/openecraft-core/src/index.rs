//! Device / cross-reference index of a project.

use crate::geom::P;
use crate::model::{natural_cmp, DeviceBoxRole, InterruptionMode, PageKind, Project, XrefPage, XrefStructure};
use crate::structure;
use crate::symbols::Func;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, Debug)]
pub struct Loc {
    pub page: usize,
    pub sym_id: u64,
    pub pos: P,
}

impl Loc {
    /// Complete cross reference, e.g. `/3.4` or `=A1+CAB1&EFS/3.4`.
    pub fn reference(&self, prj: &Project) -> String {
        let page = &prj.pages[self.page];
        format!("{}{}", structure::page_designation(page), crate::frame::reference(prj, self.page, self.pos))
    }

    /// Cross reference as shown on page `from`: the designation is left out if both
    /// pages have the same; with [`XrefPage::LocalInSection`] the page is named by its
    /// number within the section if both pages are in the same section and no page
    /// has that number as its full name (a top-level page `19` beside `1.4.19`).
    pub fn reference_from(&self, prj: &Project, from: usize) -> String {
        let (page, here) = (&prj.pages[self.page], &prj.pages[from]);
        let full = match prj.xref.structure {
            XrefStructure::Always => true,
            XrefStructure::Never => false,
            XrefStructure::Different => structure::page_designation(page) != structure::page_designation(here),
        };
        let local = (prj.xref.page == XrefPage::LocalInSection && crate::sections::of_page(prj, self.page) == crate::sections::of_page(prj, from))
            .then(|| crate::sections::local_name(prj, self.page))
            .filter(|n| !prj.pages.iter().any(|p| p.name == *n));
        let name = local.unwrap_or(page.name.as_str());
        let reference = crate::frame::reference_named(prj, self.page, name, self.pos);
        if full {
            format!("{}{reference}", structure::page_designation(page))
        } else {
            reference
        }
    }

    /// Schematic order: page, column, top to bottom, left to right.
    fn order(&self, prj: &Project) -> (usize, usize, i64, i64) {
        let col = crate::frame::of_page(prj, self.page).column_index(self.pos);
        (self.page, col, (self.pos.y * 10.0) as i64, (self.pos.x * 10.0) as i64)
    }
}

#[derive(Clone, Debug, Default)]
pub struct DeviceEntry {
    pub mains: Vec<Loc>,
    pub auxs: Vec<Loc>,
    /// Terminals, PLC points (no main / aux relation).
    pub others: Vec<Loc>,
    /// Single-line / overview representations.
    pub overviews: Vec<Loc>,
    /// Device boxes extending the device or showing its connection points.
    pub boxes: Vec<Loc>,
}

#[derive(Default)]
pub struct Index {
    pub devices: BTreeMap<String, DeviceEntry>,
    pub interruptions: HashMap<String, Vec<Loc>>,
    /// Cable assignments across all pages: page, wire id, core designation.
    pub cable_cores: HashMap<String, Vec<(usize, u64, String)>>,
}

impl Index {
    pub fn build(prj: &Project) -> Index {
        let mut idx = Index::default();
        for (pi, page) in prj.pages.iter().enumerate() {
            for w in &page.wires {
                if !w.cable.is_empty() {
                    idx.cable_cores.entry(w.cable.clone()).or_default().push((pi, w.id, w.core.clone()));
                }
            }
            // Overview pages are not evaluated, only their single-line representations
            // belong to the devices.
            if !matches!(page.kind, PageKind::Schematic | PageKind::Overview) {
                continue;
            }
            for s in &page.symbols {
                let Some(def) = prj.symbol(&s.sym) else { continue };
                let loc = Loc { page: pi, sym_id: s.id, pos: s.pos };
                if page.kind == PageKind::Overview && def.func != Func::Overview {
                    continue;
                }
                match def.func {
                    Func::Interruption => idx.interruptions.entry(s.interruption_key()).or_default().push(loc),
                    Func::Potential | Func::Junction | Func::Graphic => {}
                    _ if s.tag.is_empty() => {}
                    Func::Main { .. } if s.box_role != DeviceBoxRole::Device => idx.devices.entry(s.tag.clone()).or_default().boxes.push(loc),
                    Func::Main { .. } => idx.devices.entry(s.tag.clone()).or_default().mains.push(loc),
                    Func::Aux(_) | Func::Auxiliary => idx.devices.entry(s.tag.clone()).or_default().auxs.push(loc),
                    Func::Terminal | Func::Plc | Func::Plug(_) | Func::Connection => idx.devices.entry(s.tag.clone()).or_default().others.push(loc),
                    Func::Overview => idx.devices.entry(s.tag.clone()).or_default().overviews.push(loc),
                }
            }
        }
        // Sort aux functions by page and position for a stable contact image.
        for dev in idx.devices.values_mut() {
            dev.auxs.sort_by(|a, b| {
                a.page.cmp(&b.page).then(a.pos.x.total_cmp(&b.pos.x)).then(a.pos.y.total_cmp(&b.pos.y))
            });
        }
        idx
    }

    /// The counterparts an interruption point refers to (see [`InterruptionMode`]), in
    /// schematic order.
    pub fn interruption_targets(&self, prj: &Project, name: &str, me: u64) -> Vec<Loc> {
        let Some(locs) = self.interruptions.get(name) else { return Vec::new() };
        let mut all: Vec<Loc> = locs.clone();
        all.sort_by_key(|l| l.order(prj));
        let Some(at) = all.iter().position(|l| l.sym_id == me) else { return Vec::new() };
        match prj.xref.interruptions {
            InterruptionMode::All => all.into_iter().filter(|l| l.sym_id != me).collect(),
            InterruptionMode::Star if at == 0 => all.into_iter().skip(1).collect(),
            InterruptionMode::Star => vec![all[0]],
            InterruptionMode::Pairs => {
                let partner = if at % 2 == 0 { at + 1 } else { at - 1 };
                all.get(partner).copied().into_iter().collect()
            }
            InterruptionMode::Chain => {
                let here = all[at].page;
                let mut pages: Vec<usize> = all.iter().map(|l| l.page).collect();
                pages.dedup();
                let Some(k) = pages.iter().position(|p| *p == here) else { return Vec::new() };
                let (prev, next) = (k.checked_sub(1).map(|i| pages[i]), pages.get(k + 1).copied());
                // The first page goes on, the last one comes from before.
                let forward = match (prev, next) {
                    (None, _) => true,
                    (_, None) => false,
                    _ => outgoing(prj, &all[at]),
                };
                let Some(page) = (if forward { next } else { prev }) else {
                    // All on one page: they refer to each other.
                    return all.into_iter().filter(|l| l.sym_id != me).collect();
                };
                let there: Vec<Loc> = all.into_iter().filter(|l| l.page == page).collect();
                let ends: Vec<Loc> = there.iter().filter(|l| outgoing(prj, l) != forward).copied().collect();
                if ends.is_empty() { there } else { ends }
            }
        }
    }

    /// Device tags in natural order.
    pub fn sorted_tags(&self) -> Vec<&String> {
        let mut v: Vec<&String> = self.devices.keys().collect();
        v.sort_by(|a, b| natural_cmp(a, b));
        v
    }
}

/// Does the arrow of an interruption point run to the right or down, so that the
/// conductor goes on at a later page?
fn outgoing(prj: &Project, l: &Loc) -> bool {
    let Some(s) = prj.pages[l.page].symbols.iter().find(|s| s.id == l.sym_id) else { return true };
    let Some(def) = prj.symbol(&s.sym) else { return true };
    let (_, dir) = def.arrow(s.pos, s.rot, s.mirror);
    if dir.x.abs() > dir.y.abs() { dir.x > 0.0 } else { dir.y > 0.0 }
}

#[cfg(test)]
mod tests;
