use super::*;
use crate::sample::demo_project;

/// Two wires as `processing_rows` gives them (harness, wire, cable, core, colour,
/// mm2, length, cut, from, strip, terminal, seal, to, strip, terminal, seal, marking).
fn rows() -> Vec<Vec<String>> {
    let r = |wire: &str, to: &str| {
        ["-WH1", wire, "", "", "BK", "0.75", "98.2", "100", "-K1:A1", "8", "E0508", "", to, "6", "E0506", "S1", wire].iter().map(|s| s.to_string()).collect()
    };
    vec![r("W1", "-X1:1"), r("W;\"2\"", "-X1:<2>")]
}

#[test]
fn komax_matches_the_reference() {
    let want = "Nr;Wire;Harness;From;To;Color;CrossSection;Length;StripLeft;TerminalLeft;SealLeft;StripRight;TerminalRight;SealRight;Marking\n\
                1;-WH1-1;-WH1;-K1:A1;-X1:1;BK;0.75;100;8;E0508;;6;E0506;S1;W1\n\
                2;-WH1-2;-WH1;-K1:A1;-X1:<2>;BK;0.75;100;8;E0508;;6;E0506;S1;\"W;\"\"2\"\"\"\n";
    assert_eq!(komax_rows(&rows()), want);
}

#[test]
fn rittal_matches_the_reference() {
    let want = "Nr;Wire;Color;CrossSection;Length;From;FerruleFrom;To;FerruleTo;Marking\n\
                1;W1;BK;0.75;100;-K1:A1;E0508;-X1:1;E0506;W1\n\
                2;\"W;\"\"2\"\"\";BK;0.75;100;-K1:A1;E0508;-X1:<2>;E0506;\"W;\"\"2\"\"\"\n";
    assert_eq!(rittal_rows(&rows()), want);
}

#[test]
fn schleuniger_matches_the_reference_and_escapes() {
    let wire = |nr: &str, to: &str, marking: &str| {
        format!("  <Wire Nr=\"{nr}\" Name=\"-WH1-{nr}\" Harness=\"-WH1\" From=\"-K1:A1\" To=\"{to}\" Color=\"BK\" CrossSection=\"0.75\" Length=\"100\" Marking=\"{marking}\">
    <Left Strip=\"8\" Terminal=\"E0508\" Seal=\"\"/>
    <Right Strip=\"6\" Terminal=\"E0506\" Seal=\"S1\"/>
  </Wire>
")
    };
    let want = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<WireProcessingList>
{}{}</WireProcessingList>
", wire("1", "-X1:1", "W1"), wire("2", "-X1:&lt;2&gt;", "W;&quot;2&quot;"));
    assert_eq!(schleuniger_rows(&rows()), want);
    crate::xml::parse(&schleuniger_rows(&rows())).unwrap();
}

#[test]
fn wires_that_share_a_number_stay_apart() {
    // -K1:13 -> -K2:13 -> -X1:1: one connection, two wires numbered 12; a second
    // harness reuses the number, a third wire has none.
    let r = |harness: &str, wire: &str, from: &str, to: &str| {
        [harness, wire, "", "", "BK", "0.75", "98.2", "100", from, "8", "", "", to, "8", "", "", wire].iter().map(|s| s.to_string()).collect::<Vec<_>>()
    };
    let rows = vec![r("-WH1", "12", "-K1:13", "-K2:13"), r("-WH1", "12", "-K2:13", "-X1:1"), r("-WH2", "12", "-K3:1", "-X2:1"), r("", "", "-K4:1", "-X3:1")];
    let komax = komax_rows(&rows);
    let lines: Vec<Vec<&str>> = komax.lines().skip(1).map(|l| l.split(';').collect()).collect();
    let names: Vec<&str> = lines.iter().map(|l| l[1]).collect();
    assert_eq!(names, ["-WH1-1", "-WH1-2", "-WH2-3", "4"]);
    assert_eq!(lines.iter().map(|l| (l[2], l[3], l[4], l[14])).collect::<Vec<_>>(), [
        ("-WH1", "-K1:13", "-K2:13", "12"),
        ("-WH1", "-K2:13", "-X1:1", "12"),
        ("-WH2", "-K3:1", "-X2:1", "12"),
        ("", "-K4:1", "-X3:1", ""),
    ]);
    let xml = schleuniger_rows(&rows);
    for name in names {
        assert_eq!(xml.matches(&format!("Name=\"{name}\"")).count(), 1, "{xml}");
    }
    assert!(xml.contains("Harness=\"-WH1\" From=\"-K2:13\" To=\"-X1:1\""), "{xml}");
}

#[test]
fn the_formats_have_one_entry_per_wire_of_the_project() {
    let prj = demo_project();
    let an = Analysis::checked(&prj);
    let n = processing_rows(&prj, &an, None).unwrap().len();
    assert!(n > 0);
    assert_eq!(komax(&prj, &an, None).unwrap().lines().count(), n + 1);
    assert_eq!(rittal(&prj, &an, None).unwrap().lines().count(), n + 1);
    assert_eq!(schleuniger(&prj, &an, None).unwrap().matches("<Wire ").count(), n);
    assert_eq!(komax(&prj, &an, Some("-X9")).err().as_deref(), Some("No harness -X9"));
}
