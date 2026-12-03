//! Level 18: the self-holding relay of level 2 in a cabinet with a second mounting
//! level. The protection and the terminal strip are on the mounting plate, the relay on
//! a plate on stand-offs in front of it (a mounting plane with its own rail and cable
//! duct), the push buttons and lamps in the door; the wires between the two levels are
//! routed in 3D round the edge of the plate.

use super::*;
use crate::panel::{self, Face, ItemKind, MountingPlane, PlaneKind};

/// Name of the plate on stand-offs.
pub(super) const PLANE: &str = "Relay plate";

pub(super) fn project() -> Project {
    let mut prj = relay::project();
    prj.info.name = "Cabinet with mounting planes".into();
    prj.info.description = "Relay circuit on two\nmounting levels".into();
    let mut e = panel::new_enclosure(&mut prj, panel::ENCLOSURE_PART, "+CAB1");
    // Wall mounted, its bottom 1 m above the floor.
    e.elevation = Some(1000.0);
    let enc_id = e.id;
    prj.layout.enclosures.push(e);
    let id = prj.new_id();
    prj.pages.push(Page::new(id, "7", "Mounting layout +CAB1", PageKind::Mounting(enc_id)));

    // The mounting plate: the miniature circuit breaker and the terminal strip, each
    // on its rail, cable ducts at the left and between the rails.
    let profile = |prj: &mut Project, kind: ItemKind, face: Face, a: (f32, f32), b: (f32, f32)| {
        let part = if kind == ItemKind::Duct { panel::DUCT_PART } else { panel::RAIL_PART };
        let item = panel::PanelItem { face, ..panel::new_profile(prj, kind, part, p(a.0, a.1), p(b.0, b.1)) };
        prj.layout.enclosures[0].items.push(item);
    };
    profile(&mut prj, ItemKind::Duct, Face::Plate, (20.0, 0.0), (20.0, 750.0));
    profile(&mut prj, ItemKind::Duct, Face::Plate, (40.0, 420.0), (550.0, 420.0));
    profile(&mut prj, ItemKind::Rail, Face::Plate, (80.0, 250.0), (220.0, 250.0));
    profile(&mut prj, ItemKind::Rail, Face::Plate, (80.0, 580.0), (500.0, 580.0));
    panel::place_device(&mut prj, 0, "-F1", p(100.0, 205.0));
    panel::place_device(&mut prj, 0, "-X1", p(100.0, 550.0));

    // The plate on stand-offs right of the circuit breaker, 90 mm in front of the
    // mounting plate: the relay on its rail, a cable duct below it.
    let plane = MountingPlane { name: PLANE.into(), kind: PlaneKind::Plate, base: Face::Plate, x: 260.0, y: 60.0, w: 270.0, h: 300.0, distance: 90.0, thickness: 3.0, ..Default::default() };
    let plane = panel::add_plane(&mut prj, 0, plane).expect("a cabinet takes a mounting plane");
    let front = Face::Plane(plane, 0);
    profile(&mut prj, ItemKind::Rail, front, (20.0, 110.0), (250.0, 110.0));
    profile(&mut prj, ItemKind::Duct, front, (0.0, 240.0), (270.0, 240.0));
    panel::place_device_on(&mut prj, 0, "-K1", p(60.0, 70.0), front);

    // The door: stop and start push buttons, the two lamps and the handle.
    for (tag, x) in [("-S1", 120.0), ("-S2", 200.0), ("-P1", 300.0), ("-P2", 380.0)] {
        panel::place_device_on(&mut prj, 0, tag, p(x, 560.0), Face::Door);
    }
    panel::place_accessory(&mut prj, 0, "GEN.HANDLE-SWING", Face::Door, p(540.0, 350.0));
    // Mounting planes are written in the newest file format.
    prj.format = prj.file_format();
    prj
}
