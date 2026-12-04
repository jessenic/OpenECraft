//! Device models: what tells the simulation how a placed symbol behaves. The built-in
//! ones are entries like those of plugins (`Registry::device_model`); a plugin written
//! as a program declares its models as data ([`Declared`]).

use super::devices::{self, designation, Drive, Path, Shape};
use crate::model::{Project, SymbolInst};
use crate::params::Text;
use crate::parts::FnKind;
use crate::symbols::SymbolDef;
use openecraft_i18n::{tr_const, tr_fmt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub type ModelFn = dyn Fn(&Project, &SymbolInst, &SymbolDef) -> Option<Shape> + Send + Sync;

#[derive(Clone)]
pub struct Model {
    pub name: String,
    pub title: Text,
    /// The paths and the drive of a placed symbol; `None` for a symbol the model does
    /// not know.
    pub run: Arc<ModelFn>,
}

impl Model {
    pub fn new(name: impl Into<String>, title: impl Into<Text>, run: impl Fn(&Project, &SymbolInst, &SymbolDef) -> Option<Shape> + Send + Sync + 'static) -> Model {
        Model { name: name.into(), title: title.into(), run: Arc::new(run) }
    }
}

/// The models of the symbols of the built-in libraries.
pub fn builtin() -> Vec<Model> {
    vec![
        Model::new("contacts", tr_const!("Contacts of relays, contactors and timers"), devices::contacts),
        Model::new("switches", tr_const!("Push buttons, switches and sensors"), devices::switches),
        Model::new("protective_devices", tr_const!("Circuit breakers, fuses, disconnectors and overload relays"), devices::protection),
        Model::new("loads", tr_const!("Coils, valves, lamps, heaters and motors"), devices::loads),
        Model::new("sources", tr_const!("Power supplies, transformers and batteries"), devices::sources),
        Model::new("passing_devices", tr_const!("Meters, current transformers and drives in the main circuit"), devices::passing),
        Model::new("semiconductors", tr_const!("Diodes and LEDs"), devices::semiconductors),
    ]
}

/// What the models make of a placed symbol. The model registered last is asked
/// first, so that a plugin can replace a built-in model.
pub fn shape(models: &[Model], prj: &Project, s: &SymbolInst, def: &SymbolDef) -> Option<Shape> {
    models.iter().rev().find_map(|m| (m.run)(prj, s, def))
}

/// A connection point of a symbol: its index or its designation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Pin {
    Index(usize),
    Name(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DeclaredPath {
    /// A contact: closed while the device is on (`closes`, the default) or while it
    /// is off.
    Pole {
        a: Pin,
        b: Pin,
        #[serde(default = "yes")]
        closes: bool,
    },
    /// Always conducting.
    Link { a: Pin, b: Pin },
    Load { a: Pin, b: Pin },
    Source { plus: Pin, minus: Pin },
    /// Conducts a direct current from the anode to the cathode only.
    Diode { anode: Pin, cathode: Pin },
}

fn yes() -> bool {
    true
}

/// A device model as data: the symbols it stands for and the paths between their
/// connection points.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Declared {
    pub name: String,
    pub title: String,
    /// Keys of the symbols.
    pub symbols: Vec<String>,
    /// The kind of function, as in the parts (`Coil`, `Signal`, `No`, …).
    pub kind: FnKind,
    /// What moves the device: `none`, `hand`, `sensor`, `overload`, `protection` or
    /// `coil` (its loads are the coil).
    pub drive: Drive,
    /// A device operated by hand stays where it was put.
    pub latching: bool,
    pub paths: Vec<DeclaredPath>,
    /// Power of its loads, W.
    pub power: Option<f64>,
    /// Voltage of its loads or its source, V.
    pub voltage: Option<f64>,
}

impl Declared {
    pub fn model(self) -> Result<Model, String> {
        if self.symbols.is_empty() || self.paths.is_empty() {
            return Err(tr_fmt!("Device model {}: the symbols or the paths are missing", self.name));
        }
        let title = if self.title.is_empty() { self.name.clone() } else { self.title.clone() };
        Ok(Model::new(self.name.clone(), Text::Owned(title), move |_, s, def| self.shape(s, def)))
    }

    fn shape(&self, s: &SymbolInst, def: &SymbolDef) -> Option<Shape> {
        if !self.symbols.contains(&s.sym) {
            return None;
        }
        let pin = |p: &Pin| match p {
            Pin::Index(i) => (*i < def.pins.len()).then_some(*i),
            Pin::Name(name) => (0..def.pins.len()).find(|&i| designation(s, def, i) == name.as_str()),
        };
        let path = |p: &DeclaredPath| {
            Some(match p {
                DeclaredPath::Pole { a, b, closes } => Path::Pole { a: pin(a)?, b: pin(b)?, closes: *closes },
                DeclaredPath::Link { a, b } => Path::Link { a: pin(a)?, b: pin(b)? },
                DeclaredPath::Load { a, b } => Path::Load { a: pin(a)?, b: pin(b)? },
                DeclaredPath::Source { plus, minus } => Path::Source { plus: pin(plus)?, minus: pin(minus)? },
                DeclaredPath::Diode { anode, cathode } => Path::Diode { anode: pin(anode)?, cathode: pin(cathode)? },
            })
        };
        let paths = self.paths.iter().map(path).collect::<Option<Vec<Path>>>()?;
        Some(Shape { latching: self.latching, power: self.power, voltage: self.voltage, ..Shape::new(self.kind, paths, self.drive) })
    }
}

#[cfg(test)]
mod tests;
