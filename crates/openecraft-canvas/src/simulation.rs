//! What the page editor shows of a running simulation, for the editor and the
//! website alike: the page in the colours of its state, read only, and the reading of
//! an instrument at the wire or the symbol under the pointer. The simulation itself is
//! the application's (`openecraft_session::simulator`).

use crate::editor::Editor;
use openecraft_core::model::simulation::Fault;
use openecraft_core::model::Project;
use openecraft_core::simulation::live::{self, Live};
use openecraft_core::simulation::probe::Reading;
use openecraft_core::simulation::scenario;
use openecraft_i18n::{tr, tr_fmt};

/// What a fault is called.
pub fn fault_title(fault: Fault) -> &'static str {
    match fault {
        Fault::Short => tr("Short circuit"),
        Fault::Open => tr("Interruption"),
        Fault::Earth => tr("Earth fault"),
        Fault::Blocked => tr("Blocked"),
    }
}

/// A colour of the simulation (`live`) for egui.
pub fn rgb(c: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(c[0], c[1], c[2])
}

/// What the page says while it shows a simulation.
pub fn hint() -> &'static str {
    tr("Simulation: click a push button or a switch to operate it, with Shift a push button stays pressed")
}

impl Editor {
    /// Shows a running simulation on the page (called before every frame, after
    /// `read_only` is set): with `live` the page takes its colours and cannot be
    /// edited; `phase` says where the beads on the wires are (0 to 1).
    pub fn show_live(&mut self, live: Option<Live>, phase: f32) {
        self.live = live;
        self.live_phase = Some(phase);
        if self.live.is_some() {
            self.selection.clear();
            self.read_only = true;
            self.read_only_reason = hint().to_string();
        }
    }

    /// The wire or the symbol under the pointer.
    pub fn hovered(&self, prj: &Project, page: usize) -> Option<u64> {
        self.hover.and_then(|at| self.hit(prj, page, at))
    }
}

/// The reading of an instrument as lines of a tooltip.
pub fn reading_ui(ui: &mut egui::Ui, r: &Reading) {
    if !r.name.is_empty() {
        ui.strong(&r.name);
    }
    let actuated = |ui: &mut egui::Ui| match r.actuated {
        Some(true) => drop(ui.colored_label(rgb(live::ACTUATED), tr("Actuated"))),
        Some(false) => drop(ui.weak(tr("At rest"))),
        None => {}
    };
    if let Some(position) = r.position {
        ui.label(tr_fmt!("Position: {} %", scenario::rounded(position)));
    }
    // A hose or a device of a fluid power plan.
    if let Some(pressure) = r.pressure {
        ui.label(tr_fmt!("Pressure: {} bar", scenario::rounded(pressure)));
        if let Some(flow) = r.flow {
            ui.label(tr_fmt!("Flow: {} l/min", scenario::rounded(flow)));
        }
        if let Some(v) = r.velocity {
            ui.label(tr_fmt!("Piston speed: {} m/s", scenario::rounded(v)));
        }
        actuated(ui);
        return;
    }
    if r.position.is_some() {
        return;
    }
    match r.voltage {
        Some(v) if r.alternating => ui.label(tr_fmt!("Voltage: {} V AC", scenario::rounded(v))),
        Some(v) => ui.label(tr_fmt!("Voltage: {} V DC", scenario::rounded(v))),
        None => ui.label(tr("No voltage: no source reaches this wire")),
    };
    if let Some(i) = r.current {
        ui.label(tr_fmt!("Current: {} A", scenario::rounded(i)));
    }
    if let Some((lost, percent)) = r.drop {
        ui.label(tr_fmt!("Voltage drop: {} V ({} %)", scenario::rounded(lost), scenario::rounded(percent)));
    }
    if let Some(p) = r.power {
        ui.label(tr_fmt!("Power: {} W", scenario::rounded(p)));
    }
    if let Some(speed) = r.speed {
        ui.label(tr_fmt!("Speed: {} %", speed.round()));
    }
    if let Some(forward) = r.forward {
        ui.label(if forward { tr("Turns forward") } else { tr("Turns in reverse") });
    }
    if let Some(fault) = r.fault {
        ui.colored_label(rgb(live::FAULT), fault_title(fault));
    }
    if let Some(heat) = r.heat.filter(|h| *h > 0.005) {
        ui.label(tr_fmt!("Heated to {} % of what trips it", (heat * 100.0).round()));
    }
    if let Some(works) = r.works {
        if works {
            ui.colored_label(rgb(live::WORKING), tr("Working"));
        } else {
            ui.weak(tr("Not working"));
        }
    }
    actuated(ui);
}

#[cfg(test)]
mod tests;
