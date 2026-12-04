use super::*;
use crate::analysis::Analysis;
use crate::geom::p;
use crate::issue::Severity;
use crate::model::PageKind;
use crate::netlist::Netlist;
use crate::symbols::{ContactKind, Func};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A chunk of a file: its tag, payload and the chunks inside it.
pub(super) fn chunk(tag: &str, data: &[u8], children: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0x99];
    out.extend(tag.as_bytes());
    out.extend((data.len() as u16).to_le_bytes());
    out.extend((!(data.len() as u16)).to_le_bytes());
    out.extend(data);
    out.extend(data.iter().map(|b| *b as i8 as i32).sum::<i32>().to_le_bytes());
    out.extend(children.iter().flatten());
    out.extend(b"\x99END");
    out
}

/// A record of a file, filled field by field.
pub(super) struct Rec(pub Vec<u8>);

impl Rec {
    pub fn new(len: usize) -> Rec {
        Rec(vec![0; len])
    }

    pub fn put(mut self, at: usize, bytes: &[u8]) -> Rec {
        self.0[at..at + bytes.len()].copy_from_slice(bytes);
        self
    }

    pub fn i32(self, at: usize, v: i32) -> Rec {
        self.put(at, &v.to_le_bytes())
    }

    pub fn u8(self, at: usize, v: u8) -> Rec {
        self.put(at, &[v])
    }

    pub fn id(self, at: usize, v: u64) -> Rec {
        self.put(at, &v.to_le_bytes())
    }

    pub fn text(self, at: usize, text: &str) -> Rec {
        let bytes: Vec<u8> = text.chars().map(|c| c as u8).collect();
        self.put(at, &bytes)
    }
}

/// A drawing record: its type, its points and further fields `(offset, value)`.
pub(super) fn record(kind: u8, pts: &[(i32, i32)], fields: &[(usize, i32)]) -> Vec<u8> {
    // Shown from the first variant on, whatever the options are.
    let mut r = Rec::new(80).u8(60, kind).put(70, &1u16.to_le_bytes()).i32(76, -1);
    for (i, q) in pts.iter().enumerate() {
        r = r.i32(i * 8, q.0).i32(i * 8 + 4, q.1);
    }
    for (at, v) in fields {
        r = r.i32(*at, *v);
    }
    r.0
}

pub(super) fn text(tag: &str, text: &str) -> Vec<u8> {
    let bytes: Vec<u8> = text.chars().map(|c| c as u8).chain([0]).collect();
    chunk(tag, &bytes, &[])
}

/// A symbol with two connection points above and below its rectangle.
fn two_pin_symbol(id: u64, name: &str, template: &str, pins: [&str; 2]) -> Vec<u8> {
    let records = [
        record(3, &[(-30, -30), (30, -30), (30, 30), (-30, 30)], &[]),
        record(7, &[(0, -50), (0, -30)], &[(16, 1), (20, 2)]),
        record(7, &[(0, 50), (0, 30)], &[(16, 2), (20, 3)]),
    ]
    .concat();
    let texts = format!("{template}\0{}\0{}\0", pins[0], pins[1]);
    let bytes: Vec<u8> = texts.chars().map(|c| c as u8).collect();
    let grd = chunk("GRD", &Rec::new(8).i32(0, 100).0, &[chunk("GRS", &records, &[]), chunk("STR", &bytes, &[])]);
    chunk("SYM", &Rec::new(116).text(0, name).text(40, template).id(80, id).0, &[grd])
}

fn placed(id: u64, symbol: u64, pos: (i32, i32), turn: u8, children: &[Vec<u8>]) -> Vec<u8> {
    let rec = Rec::new(160).i32(152, 1).i32(40, -60).i32(44, -20).u8(50, 2).i32(52, 40).i32(56, 0).i32(64, pos.0).i32(68, pos.1).u8(72, turn);
    chunk("VSY", &rec.put(76, &1.0f32.to_le_bytes()).id(96, id).id(104, symbol).0, children)
}

fn wire(ends: [(u8, u64, i32); 2], points: &[(i32, i32)]) -> Vec<u8> {
    let rec = Rec::new(60).u8(0, ends[0].0).id(8, ends[0].1).i32(16, ends[0].2).u8(20, ends[1].0).id(24, ends[1].1).i32(32, ends[1].2).i32(52, 1);
    let points: Vec<Vec<u8>> = points.iter().map(|q| chunk("VBP", &Rec::new(8).i32(0, q.0).i32(4, q.1).0, &[])).collect();
    chunk("VBG", &rec.0, &points)
}

fn sheet(name: &str, kind: u8, number: u8, children: &[Vec<u8>]) -> Vec<u8> {
    chunk("BLT", &Rec::new(140).text(0, name).text(51, "+EG").id(72, 1).u8(88, kind).u8(93, number).i32(96, 1900).i32(100, -1).0, children)
}

const COIL: u64 = 10;
const CONTACT: u64 = 11;
const BAR: u64 = 20;
const RAIL: u64 = 21;
const TERMINAL: u64 = 22;
const K1: u64 = 30;
const K1_CONTACT: u64 = 31;

/// A project with one plant: a coil between a busbar and a terminal, a contact of
/// the coil, a text and a sheet the old program fills in itself.
pub(super) fn sample() -> Vec<u8> {
    let plan = sheet(
        "Steuerung",
        3,
        1,
        &[
            wire([(2, BAR, 0), (1, K1, 1)], &[(500, 200), (500, 300), (500, 450)]),
            wire([(1, K1, 2), (5, TERMINAL, 0)], &[(500, 550), (500, 692)]),
            placed(K1, COIL, (500, 500), 0, &[text("TIT", "-K%C"), text("WRT", "24V DC"), text("FKT", "Pumpe")]),
            placed(K1_CONTACT, CONTACT, (800, 500), 1, &[text("TIT", "-K1")]),
            chunk("OBJ", &Rec::new(64).id(0, BAR).u8(20, 1).i32(24, 100).i32(28, 200).id(32, RAIL).i32(40, 2000).0, &[]),
            chunk("OBJ", &Rec::new(64).id(0, TERMINAL).i32(24, 500).i32(28, 700).i32(32, 2).i32(36, 1).0, &[text("TIT", "%O%B.%C")]),
            chunk("ZCN", &Rec::new(80).i32(0, 200).i32(4, 1000).i32(8, 600).i32(12, 1050).i32(16, 14).u8(27, 1).u8(60, 11).0, &[text("STL", "Pumpensteuerung\r\n")]),
        ],
    );
    let plant = chunk(
        "ANL",
        &Rec::new(204).text(0, "=HV1 Hauptverteilung").text(66, "Planer").text(116, "ZN-1").id(136, 5).i32(152, 2100).i32(156, 2970).i32(176, 8).0,
        &[
            chunk("KLM", &Rec::new(80).text(0, "Klemme 1").i32(52, 2).0, &[text("TIT", "X1")]),
            chunk("SMS", &Rec::new(76).text(0, "L1").id(32, RAIL).i32(44, 3).0, &[text("TIT", "L1")]),
            plan,
            sheet("Sicherungsübersicht", 5, 2, &[]),
        ],
    );
    let prj = chunk(
        "PRJ",
        &Rec::new(152).text(0, "Pumpenhaus").0,
        &[
            text("WRT", "Kunde GmbH"),
            chunk("LTG", &Rec::new(44).text(0, "H07V-K 1,5").i32(20, 150).i32(36, 1).0, &[]),
            two_pin_symbol(COIL, "Relais", "-K%C", ["A1", "A2"]),
            two_pin_symbol(CONTACT, "Schließer", "-K%C", ["13", "14"]),
            plant,
        ],
    );
    [b"EP16".to_vec(), prj].concat()
}

#[test]
fn a_project_becomes_pages_devices_and_connections() {
    let got = import(&sample()).unwrap();
    let prj = &got.project;
    assert_eq!((prj.info.name.as_str(), prj.info.creator.as_str()), ("Pumpenhaus", "Planer"));
    assert_eq!(prj.info.properties.get("project.customer").map(String::as_str), Some("Kunde GmbH"));
    assert_eq!(prj.info.properties.get("project.number").map(String::as_str), Some("ZN-1"));
    // The plant is the function of its pages; the fuse overview is the distribution board overview.
    assert_eq!(prj.pages.len(), 2);
    assert_eq!((prj.pages[1].description.as_str(), prj.pages[1].kind), ("Sicherungsübersicht", PageKind::Report(crate::model::ReportKind::BoardOverview.into())));
    assert_eq!(prj.structures.entries[0].description, "Hauptverteilung");
    let page = &prj.pages[0];
    assert_eq!((page.name.as_str(), page.description.as_str(), page.function.as_str(), page.location.as_str()), ("1", "Steuerung", "HV1", "EG"));
    assert_eq!(page.kind, PageKind::Schematic);
    let frame = crate::frame::of_page(prj, 0);
    assert_eq!((frame.paper, frame.landscape, frame.columns), (crate::frame::Paper::A4, true, 8));
    assert!(got.left_out.is_empty(), "{:?}", got.left_out);
    assert_eq!(page.values["page.drawing_number"], "ZN-1");

    // The coil is the main function of -K1, the contact with its tag an auxiliary one.
    let coil = &page.symbols[0];
    let contact = &page.symbols[1];
    assert!(coil.tag.ends_with("-K1") && coil.tag == contact.tag, "{} {}", coil.tag, contact.tag);
    assert_eq!(prj.symbol(&coil.sym).unwrap().func, Func::Main { mirror: true });
    assert_eq!(prj.symbol(&contact.sym).unwrap().func, Func::Aux(ContactKind::No));
    assert_eq!((coil.function_text.as_str(), coil.pins.as_slice()), ("Pumpe", ["A1".to_string(), "A2".to_string()].as_slice()));
    assert_eq!(prj.devices[&coil.tag].values["device.technical"], "24V DC");
    assert_eq!(coil.props[0].key, "device.technical");
    // Turned by a quarter: the connection points lie left and right.
    let def = prj.symbol(&contact.sym).unwrap();
    assert_eq!((def.pin_world(0, contact.pos, contact.rot, contact.mirror), def.pin_world(1, contact.pos, contact.rot, contact.mirror)), (p(85.0, 50.0), p(75.0, 50.0)));

    // The terminal of strip -X1 and the busbar L1.
    let terminal = page.symbols.iter().find(|s| prj.symbol(&s.sym).is_some_and(|d| d.func == Func::Terminal)).unwrap();
    assert!(terminal.tag.ends_with("-X1") && terminal.label == "1", "{} {}", terminal.tag, terminal.label);
    let rail = page.symbols.iter().find(|s| prj.symbol(&s.sym).is_some_and(|d| d.func == Func::Potential)).unwrap();
    assert_eq!((rail.label.as_str(), rail.pos), ("L1", p(10.0, 20.0)));

    // A1 is on L1, A2 on the terminal; the point on the straight wire is no wire end.
    let nl = Netlist::build(prj, false);
    let net = |sym: usize, pin: usize| nl.nets.iter().find(|n| n.pins.iter().any(|q| q.sym == sym && q.pin == pin)).unwrap();
    assert_eq!(net(0, 0).name, "L1");
    let terminal_i = page.symbols.iter().position(|s| s.id == terminal.id).unwrap();
    assert!(net(0, 1).pins.iter().any(|q| q.sym == terminal_i));
    assert!(!page.wires.iter().any(|w| w.a.same(p(50.0, 30.0)) || w.b.same(p(50.0, 30.0))));
    assert!(page.wires.iter().all(|w| w.cross_section == "1.5 mm²" || w.wire_type.is_empty()));

    let text = &page.texts[0];
    assert_eq!((text.text.as_str(), text.pos, text.bold), ("Pumpensteuerung", p(20.0, 100.0), true));
    assert!((text.size - 14.0 * 25.4 / 72.0).abs() < 0.001);

    let an = Analysis::checked(prj);
    let errors: Vec<String> = an.issues.iter().filter(|i| i.severity == Severity::Error).map(|i| i.message()).collect();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_wire_end_only_joins_what_the_file_names() {
    // A second wire runs through the start of the busbar without being connected.
    let mut bytes = sample();
    let crossing = wire([(0, 0, 0), (0, 0, 0)], &[(100, 100), (100, 300)]);
    let at = bytes.windows(4).position(|w| w == b"\x99OBJ").unwrap();
    bytes.splice(at..at, crossing);
    let prj = import(&bytes).unwrap().project;
    let page = &prj.pages[0];
    let crossing = page.wires.iter().find(|w| w.a.same(p(10.0, 10.0))).unwrap().id;
    let nl = Netlist::build(&prj, false);
    let l1 = nl.nets.iter().find(|n| n.name == "L1").unwrap();
    assert!(!l1.wires.iter().any(|(_, id)| *id == crossing));
    // The name of the busbar moved to its other end, away from the crossing wire.
    let rail = page.symbols.iter().find(|s| s.label == "L1").unwrap();
    assert_eq!((rail.pos, rail.mirror), (p(210.0, 20.0), true));
}

#[test]
fn the_sheets_that_do_not_fit_are_named_before_the_import() {
    // The fuse overview has no drawing of its own.
    assert_eq!(notes(&sample()).unwrap(), ["0 of 1 sheets do not fit the drawing area of their page".to_string()]);
    // A wire 108 mm over the right edge of a drawing area 282 mm wide.
    let mut bytes = sample();
    let at = bytes.windows(4).position(|w| w == b"\x99OBJ").unwrap();
    bytes.splice(at..at, wire([(0, 0, 0), (0, 0, 0)], &[(100, 100), (4000, 100)]));
    // The sheets follow their sentence line by line.
    let expected = ["1 of 1 sheets do not fit the drawing area of their page: they reach over it by up to 38 %\n1 Steuerung: 38 %".to_string()];
    assert_eq!(notes(&bytes).unwrap(), expected);
    assert!(import(&bytes).unwrap().left_out.iter().any(|l| l.contains("1 sheets is larger")));
    // No sheets: nothing to say; no project: no notes.
    let empty = [b"EP16".to_vec(), chunk("PRJ", &Rec::new(152).text(0, "Leer").0, &[])].concat();
    assert!(notes(&empty).unwrap().is_empty() && notes(b"{}").is_err());
}

#[test]
fn other_files_are_refused() {
    assert!(!is_epr(b"{\"format\": 3}") && is_epr(&sample()));
    assert!(import(b"{}").is_err());
    let bytes = sample();
    assert!(import(&bytes[..bytes.len() - 6]).is_err());
    // A project without sheets still has a page.
    let empty = [b"EP16".to_vec(), chunk("PRJ", &Rec::new(152).text(0, "Leer").0, &[])].concat();
    assert_eq!(import(&empty).unwrap().project.pages.len(), 1);
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|e| e == "epr") {
            out.push(path);
        }
    }
}

/// Every wire end that names a connection point of a placed symbol has to end on it.
fn named_ends(root: &chunk::Chunk, prj: &crate::model::Project) -> (usize, Vec<String>) {
    let file = file::File::read(root);
    let symbols: BTreeMap<u64, &file::Symbol> = file.symbols.iter().map(|s| (s.id, s)).collect();
    let (mut checked, mut missing) = (0, Vec::new());
    let mut pages = prj.pages.iter();
    for sh in file.plants.iter().flat_map(|a| &a.sheets).filter(|s| s.kind <= 6) {
        let page = pages.next().unwrap();
        for w in &sh.wires {
            for e in w.ends.iter().filter(|e| e.kind == file::end::SYMBOL) {
                let Some(i) = sh.placed.iter().position(|pl| pl.id == e.id) else { continue };
                let (pl, s) = (&sh.placed[i], &page.symbols[i]);
                let drawn = symbol::draw(symbols[&pl.symbol], pl.variant, pl.options, pl.alternative, &file.pens);
                let Some(pin) = drawn.pins.iter().position(|q| q.number == e.pin) else { continue };
                let at = prj.symbol(&s.sym).unwrap().pin_world(pin, s.pos, s.rot, s.mirror);
                checked += 1;
                if !page.wires.iter().any(|w| w.a.same(at) || w.b.same(at)) {
                    missing.push(format!("{} {} pin {}", page.name, s.tag, e.pin));
                }
            }
        }
    }
    (checked, missing)
}

/// The example projects of issue #277; they are not part of the repository
/// (`OPENECRAFT_EPR_DIR=<folder with .epr files>`). Every file has to be read, the
/// wire ends that name a connection point have to lie on it, and the project check
/// finds no error in the large projects. `OPENECRAFT_EPR_SVG=<folder>` writes the
/// pages of the files whose name contains `OPENECRAFT_EPR_SHOW`; with
/// `OPENECRAFT_EPR_FIT` the sheets are scaled down to their pages.
#[test]
fn example_projects() {
    let Ok(dir) = std::env::var("OPENECRAFT_EPR_DIR") else { return };
    let mut paths = Vec::new();
    files(Path::new(&dir), &mut paths);
    paths.sort();
    assert!(!paths.is_empty());
    let show = std::env::var("OPENECRAFT_EPR_SHOW").unwrap_or_default();
    let svg = std::env::var("OPENECRAFT_EPR_SVG").ok();
    let mut issues: BTreeMap<String, usize> = BTreeMap::new();
    let (mut ends, mut pages) = (0, 0);
    for path in &paths {
        let bytes = std::fs::read(path).unwrap();
        assert!(is_epr(&bytes));
        let options = Options { fit: std::env::var("OPENECRAFT_EPR_FIT").is_ok(), rooms: std::env::var("OPENECRAFT_EPR_ROOMS").is_ok(), ..Default::default() };
        let got = import_with(&bytes, options).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let prj = &got.project;
        pages += prj.pages.len();
        let (checked, missing) = named_ends(&chunk::read(&bytes).unwrap(), prj);
        assert!(missing.is_empty(), "{}: {missing:?}", path.display());
        ends += checked;
        let stem = path.file_stem().unwrap().to_string_lossy().to_string();
        let shown = !show.is_empty() && stem.contains(&show);
        if shown || paths.len() < 50 || stem.contains("komplett") || stem.ends_with("artikelliste") {
            let an = Analysis::checked(prj);
            for i in an.issues.iter().filter(|i| i.severity <= Severity::Warning) {
                assert!(i.severity != Severity::Error, "{}: {}", path.display(), i.message());
                let text: String = i.message().chars().map(|c| if c.is_ascii_digit() { '#' } else { c }).collect();
                *issues.entry(text).or_default() += 1;
            }
        }
        if let (true, Some(out)) = (shown, &svg) {
            eprintln!("{stem}: {:?}\n{:?}", got.left_out, notes(&bytes).unwrap());
            for b in &prj.layout.buildings {
                for l in &b.levels {
                    let rooms: Vec<String> = crate::panel::buildings::rooms_on(&prj.layout, l.id).iter().map(|ri| &prj.layout.enclosures[*ri]).map(|e| format!("{} {}", e.name, e.items.len())).collect();
                    let doors = crate::panel::buildings::rooms_on(&prj.layout, l.id).iter().flat_map(|ri| &prj.layout.enclosures[*ri].items).filter(|i| i.opening == crate::model::panel::Opening::Door).count();
                    let read = file::File::read(&chunk::read(&bytes).unwrap());
                    let curves = read.plants.iter().flat_map(|a| &a.sheets).find(|s| s.name.trim().ends_with(l.name.as_str())).map_or(0, |s| s.drawings.iter().filter(|d| d.record.kind == file::kind::CURVE).count());
                    eprintln!("{} {} at {}: {doors} doors of {curves} curves, {rooms:?}", b.name, l.name, l.elevation);
                }
            }
            for i in 0..prj.pages.len() {
                std::fs::write(Path::new(out).join(format!("{stem}_{i}.svg")), crate::svg::page_svg(prj, i)).unwrap();
            }
        }
    }
    eprintln!("{} files, {pages} pages, {ends} wire ends on connection points", paths.len());
    let mut issues: Vec<_> = issues.into_iter().collect();
    issues.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    for (text, n) in issues.iter().take(30) {
        eprintln!("{n:6} {text}");
    }
}
