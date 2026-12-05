use super::*;
use openecraft_i18n::{with_lang, Lang};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

fn unit(group: UnitGroup, symbol: &str) -> &'static Unit {
    group.unit(symbol).unwrap()
}

#[test]
fn every_group_has_a_base_unit_with_factor_one() {
    for &g in UnitGroup::ALL {
        let base = g.base();
        assert!(near(base.factor, 1.0) && base.offset == 0.0 || g == UnitGroup::Temperature, "{:?}", g);
        assert!(g.units().all(|u| u.group == g));
    }
}

#[test]
fn symbols_are_unique_within_a_group() {
    for &g in UnitGroup::ALL {
        let mut seen = std::collections::HashSet::new();
        for u in g.units() {
            assert!(seen.insert(u.symbol), "{} twice", u.symbol);
            assert!(u.aliases.iter().all(|a| seen.insert(a)), "alias of {} twice", u.symbol);
        }
    }
}

#[test]
fn round_trip_of_every_unit() {
    for u in UNITS {
        let back = u.from_si(u.to_si(12.5));
        assert!(near(back, 12.5), "{}", u.symbol);
    }
}

#[test]
fn power_units() {
    let g = UnitGroup::Power;
    assert!(near(parse("1,5 kW", g).unwrap(), 1500.0));
    assert!(near(parse("1500 W", g).unwrap(), 1500.0));
    assert!(near(parse("1500", g).unwrap(), 1500.0));
    assert!(near(parse("1 hp", g).unwrap(), 745.699872));
    assert!(near(convert(1.0, unit(g, "kW"), unit(g, "W")).unwrap(), 1000.0));
    assert!(near(convert(1.0, unit(g, "hp"), unit(g, "kW")).unwrap(), 0.745699872));
}

#[test]
fn temperature_offsets() {
    let g = UnitGroup::Temperature;
    assert!(near(parse("0 degC", g).unwrap(), 273.15));
    assert!(near(parse("20 °C", g).unwrap(), 293.15));
    assert!(near(convert(100.0, unit(g, "degC"), unit(g, "K")).unwrap(), 373.15));
    assert!(near(convert(32.0, unit(g, "degF"), unit(g, "degC")).unwrap(), 0.0) || convert(32.0, unit(g, "degF"), unit(g, "degC")).unwrap().abs() < 1e-9);
    assert!(near(convert(212.0, unit(g, "degF"), unit(g, "degC")).unwrap(), 100.0));
}

#[test]
fn bad_input_is_rejected() {
    let g = UnitGroup::Power;
    assert_eq!(parse("5 furlong", g), Err(UnitError::UnknownUnit("furlong".into())));
    assert_eq!(parse("5 m", g), Err(UnitError::UnknownUnit("m".into())));
    assert!(matches!(parse("kW", g), Err(UnitError::NoNumber(_))));
    assert!(matches!(parse("", g), Err(UnitError::NoNumber(_))));
    assert!(convert(1.0, unit(g, "kW"), unit(UnitGroup::Length, "m")).is_none());
}

#[test]
fn decimal_point_and_comma() {
    let g = UnitGroup::Length;
    assert!(near(parse("1,5 m", g).unwrap(), 1.5));
    assert!(near(parse("1.5 m", g).unwrap(), 1.5));
    assert!(near(parse("1.234,5 m", g).unwrap(), 1234.5));
    assert!(near(parse("1,234.5 m", g).unwrap(), 1234.5));
    assert!(near(parse("-2,5mm", g).unwrap(), -0.0025));
}

#[test]
fn grouped_thousands() {
    let g = UnitGroup::Length;
    assert!(near(parse("1.234.567 m", g).unwrap(), 1234567.0));
    assert!(near(parse("1,234,567 m", g).unwrap(), 1234567.0));
    assert!(near(parse("1.234.567,5 m", g).unwrap(), 1234567.5));
    assert!(near(parse("1,234,567.5 m", g).unwrap(), 1234567.5));
}


#[test]
fn malformed_numbers_are_rejected() {
    let g = UnitGroup::Length;
    for text in ["1.2.3", "1,2,3", "1.2.3,4", "1,2.3,4", "1.234,5,6", "1234.567.890", "1.,2.3", "1.2,5", "12.34,5", "1,5.3"] {
        assert!(matches!(parse(text, g), Err(UnitError::NoNumber(_))), "{text}");
    }
}

#[test]
fn one_separator_before_three_digits_follows_the_language() {
    let g = UnitGroup::Power;
    // a decimal point: "1,500" groups thousands like "1,500,000"
    assert!(near(parse_with("1,500 W", g, false).unwrap(), 1500.0));
    assert!(near(parse_with("1,500,000 W", g, false).unwrap(), 1500000.0));
    assert!(near(parse_with("1.500 W", g, false).unwrap(), 1.5));
    // a decimal comma: "1.500" groups thousands like "1.500.000"
    assert!(near(parse_with("1.500 W", g, true).unwrap(), 1500.0));
    assert!(near(parse_with("1.500.000 W", g, true).unwrap(), 1500000.0));
    assert!(near(parse_with("1,500 W", g, true).unwrap(), 1.5));
    // not ambiguous in either language
    for comma in [false, true] {
        assert!(near(parse_with("0,500 W", g, comma).unwrap(), 0.5));
        assert!(near(parse_with("0.500 W", g, comma).unwrap(), 0.5));
        assert!(near(parse_with("1234,567 W", g, comma).unwrap(), 1234.567));
        assert!(near(parse_with("1,5 W", g, comma).unwrap(), 1.5));
        assert!(near(parse_with("1.25 W", g, comma).unwrap(), 1.25));
        assert!(near(parse_with("-1.234,5 W", g, comma).unwrap(), -1234.5));
    }
    assert!(near(with_lang(Lang::En, || parse("1,500 W", g)).unwrap(), 1500.0));
    assert!(near(with_lang(Lang::De, || parse("1,500 W", g)).unwrap(), 1.5));
}

#[test]
fn thousands_grouped_with_spaces() {
    let g = UnitGroup::Length;
    for comma in [false, true] {
        assert!(near(parse_with("1 234,5 m", g, comma).unwrap(), 1234.5));
        assert!(near(parse_with("1 234.5 m", g, comma).unwrap(), 1234.5));
        assert!(near(parse_with("1\u{202F}234\u{202F}567 m", g, comma).unwrap(), 1234567.0));
        assert!(near(parse_with("-12\u{00A0}345,25 m", g, comma).unwrap(), -12345.25));
        assert!(near(parse_with("1 500", g, comma).unwrap(), 1500.0));
        assert!(near(parse_with("1 500 mm", g, comma).unwrap(), 1.5));
        for text in ["1 23 m", "1 2345 m", "1234 567 m", "1 234,5 6 m", "1 234.567,5 m", "1  234 m"] {
            assert!(matches!(parse_with(text, g, comma), Err(UnitError::NoNumber(_))), "{text}");
        }
    }
}

#[test]
fn format_shows_the_unit() {
    let g = UnitGroup::Power;
    with_lang(Lang::En, || {
        assert_eq!(format(1500.0, unit(g, "kW"), 2), "1.50 kW");
        assert_eq!(format(1500.0, unit(g, "W"), 0), "1500 W");
        assert_eq!(format(293.15, unit(UnitGroup::Temperature, "degC"), 1), "20.0 °C");
        assert_eq!(format(1.5, unit(UnitGroup::Area, "m2"), 1), "1.5 m²");
        assert_eq!(format(4700.0, unit(UnitGroup::Resistance, "kohm"), 1), "4.7 kΩ");
        assert_eq!(format(10.0 / 3600.0, unit(UnitGroup::Flow, "m3/h"), 1), "10.0 m³/h");
        assert_eq!(format(std::f64::consts::FRAC_PI_2, unit(UnitGroup::Angle, "deg"), 0), "90°");
    });
    with_lang(Lang::De, || assert_eq!(format(1500.0, unit(g, "kW"), 3), "1,500 kW"));
}

#[test]
fn what_format_shows_is_read_back() {
    for lang in [Lang::En, Lang::De, Lang::Fr] {
        with_lang(lang, || {
            for u in UNITS {
                assert_eq!(u.group.unit(u.display), Some(u), "{}", u.display);
                let si = u.to_si(1.5);
                let back = parse(&format(si, u, 3), u.group).unwrap();
                assert!(near(back, si), "{} in {:?}", u.symbol, lang);
            }
        });
    }
}

#[test]
fn aliases_and_names() {
    assert_eq!(UnitGroup::Resistance.unit("kΩ").unwrap().symbol, "kohm");
    assert_eq!(UnitGroup::Length.unit("\"").unwrap().symbol, "in");
    assert_eq!(UnitGroup::Power.base().name(), "Watt");
    assert_eq!(UnitGroup::Length.unit("ft").unwrap().name(), "International foot");
}

#[test]
fn common_spellings_of_area_and_flow() {
    assert!(near(parse("2 cm²", UnitGroup::Area).unwrap(), 0.0002));
    assert!(near(parse("10 m³/h", UnitGroup::Flow).unwrap(), 10.0 / 3600.0));
    assert!(near(parse("1 m³/s", UnitGroup::Flow).unwrap(), 1.0));
    assert!(near(parse("5 L/min", UnitGroup::Flow).unwrap(), 5.0 / 60000.0));
    assert!(near(parse("2 L/s", UnitGroup::Flow).unwrap(), 0.002));
}
