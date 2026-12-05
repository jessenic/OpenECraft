//! Wire processing machine formats built on the wire processing list
//! ([`crate::harness_export::processing_rows`]): Komax (CSV), Schleuniger (XML) and
//! Rittal Wire Terminal (CSV), one row or element per wire in processing order. Every
//! row names its harness and both ends, so wires that share a number stay apart.
//!
//! The vendors publish no complete file specifications. The column and element layouts
//! below are the commonly documented shape of such import files (one wire per row with
//! length, colour, cross-section, stripping lengths, terminals and seals of both ends);
//! the exact headers of a machine's import profile are not confirmed from public
//! documentation and are mapped in the machine's own import settings.

use crate::analysis::Analysis;
use crate::harness_export::processing_rows;
use crate::model::Project;
use crate::xml::esc;
use openecraft_parts::csv_escape;

// Indices into a row of `processing_rows` (the columns after `sequence`).
const HARNESS: usize = 0;
const WIRE: usize = 1;
const COLOR: usize = 4;
const SECTION: usize = 5;
const CUT: usize = 7;
const FROM: usize = 8;
const STRIP_FROM: usize = 9;
const TERMINAL_FROM: usize = 10;
const SEAL_FROM: usize = 11;
const TO: usize = 12;
const STRIP_TO: usize = 13;
const TERMINAL_TO: usize = 14;
const SEAL_TO: usize = 15;
const MARKING: usize = 16;

/// Columns of the Komax list. `Wire` names the row by its harness and number in the
/// list: wire numbers repeat (a connection looped through several devices, wires
/// without a number, harnesses that reuse numbers), so the number is the `Marking`.
pub const KOMAX_COLUMNS: [&str; 15] = [
    "Nr", "Wire", "Harness", "From", "To", "Color", "CrossSection", "Length", "StripLeft", "TerminalLeft", "SealLeft", "StripRight", "TerminalRight",
    "SealRight", "Marking",
];

/// Columns of the Rittal Wire Terminal list.
pub const RITTAL_COLUMNS: [&str; 10] = ["Nr", "Wire", "Color", "CrossSection", "Length", "From", "FerruleFrom", "To", "FerruleTo", "Marking"];

/// The unique name of the `nr`th row: its harness and number in the list ("-WH1-3").
fn key(r: &[String], nr: usize) -> String {
    if r[HARNESS].is_empty() {
        nr.to_string()
    } else {
        format!("{}-{nr}", r[HARNESS])
    }
}

/// One row per wire: its number in the list, its unique name if `keyed`, the fields.
fn csv(columns: &[&str], rows: &[Vec<String>], keyed: bool, fields: &[usize]) -> String {
    let mut out = columns.join(";") + "\n";
    for (i, r) in rows.iter().enumerate() {
        out.push_str(&(i + 1).to_string());
        if keyed {
            out.push(';');
            out.push_str(&csv_escape(&key(r, i + 1)));
        }
        for f in fields {
            out.push(';');
            out.push_str(&csv_escape(&r[*f]));
        }
        out.push('\n');
    }
    out
}

fn komax_rows(rows: &[Vec<String>]) -> String {
    let fields = [HARNESS, FROM, TO, COLOR, SECTION, CUT, STRIP_FROM, TERMINAL_FROM, SEAL_FROM, STRIP_TO, TERMINAL_TO, SEAL_TO, MARKING];
    csv(&KOMAX_COLUMNS, rows, true, &fields)
}

fn rittal_rows(rows: &[Vec<String>]) -> String {
    csv(&RITTAL_COLUMNS, rows, false, &[WIRE, COLOR, SECTION, CUT, FROM, TERMINAL_FROM, TO, TERMINAL_TO, MARKING])
}

fn schleuniger_rows(rows: &[Vec<String>]) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<WireProcessingList>\n");
    for (i, r) in rows.iter().enumerate() {
        out.push_str(&format!(
            "  <Wire Nr=\"{}\" Name=\"{}\" Harness=\"{}\" From=\"{}\" To=\"{}\" Color=\"{}\" CrossSection=\"{}\" Length=\"{}\" Marking=\"{}\">\n",
            i + 1,
            esc(&key(r, i + 1)),
            esc(&r[HARNESS]),
            esc(&r[FROM]),
            esc(&r[TO]),
            esc(&r[COLOR]),
            esc(&r[SECTION]),
            esc(&r[CUT]),
            esc(&r[MARKING])
        ));
        for (side, strip, terminal, seal) in [("Left", STRIP_FROM, TERMINAL_FROM, SEAL_FROM), ("Right", STRIP_TO, TERMINAL_TO, SEAL_TO)] {
            out.push_str(&format!("    <{side} Strip=\"{}\" Terminal=\"{}\" Seal=\"{}\"/>\n", esc(&r[strip]), esc(&r[terminal]), esc(&r[seal])));
        }
        out.push_str("  </Wire>\n");
    }
    out + "</WireProcessingList>\n"
}

/// The processing list as a Komax CSV (`;`).
pub fn komax(prj: &Project, an: &Analysis, tag: Option<&str>) -> Result<String, String> {
    processing_rows(prj, an, tag).map(|r| komax_rows(&r))
}

/// The processing list as a Schleuniger XML document.
pub fn schleuniger(prj: &Project, an: &Analysis, tag: Option<&str>) -> Result<String, String> {
    processing_rows(prj, an, tag).map(|r| schleuniger_rows(&r))
}

/// The processing list as a Rittal Wire Terminal CSV (`;`).
pub fn rittal(prj: &Project, an: &Analysis, tag: Option<&str>) -> Result<String, String> {
    processing_rows(prj, an, tag).map(|r| rittal_rows(&r))
}

#[cfg(test)]
mod tests;
