//! `GEOGRAPHICLOCATION [REPORT|RESET|CLEAR|SET ...]` typed-argument grammar
//! (Round 59).
//!
//! The session parser owns the syntax and the per-field value checks:
//! `geographiclocation.argument` for an unknown/duplicate/malformed line and
//! `geographiclocation.<field>` for a value outside its domain; every refusal
//! says `nothing was written`. The host (`cad-app`) remains the semantic
//! authority for the Viewer refusal and the one-revision/one-undo-step write.

use super::super::super::*;
use crate::session::geographiclocation::{
    parse_geographiclocation_argument, GEOGRAPHICLOCATION_SELECTOR,
};
use cad_app::{CommandId, GeoReferenceSpec, GeographicLocationCommand};
use cad_domain::georeference::{GeoReferenceAxis, GeoReferenceKind};

fn field(err: String) -> String {
    err.split(':').next().unwrap_or_default().to_string()
}

#[test]
pub(crate) fn geographiclocation_is_an_admitted_typed_argument_selector() {
    assert!(ARGUMENT_SELECTORS.contains(&GEOGRAPHICLOCATION_SELECTOR));
    assert_eq!(
        normalize_command("GEOGRAPHICLOCATION"),
        Some(CommandId::GeographicLocation),
        "GEOGRAPHICLOCATION is a real command, not the named refusal it used to be"
    );
    assert_eq!(
        canonical_command_name("GEOGRAPHICLOCATION"),
        Some("GEOGRAPHICLOCATION")
    );
    assert_eq!(
        command_name(CommandId::GeographicLocation),
        Some("GEOGRAPHICLOCATION")
    );
    assert_eq!(
        typed_command_argument("GEOGRAPHICLOCATION REPORT"),
        Some(("GEOGRAPHICLOCATION", "REPORT"))
    );
    assert_eq!(
        typed_command_argument("  geographiclocation\tSET \"A B\" EPSG 1  "),
        Some(("GEOGRAPHICLOCATION", "SET \"A B\" EPSG 1"))
    );
    // A bare GEOGRAPHICLOCATION is never split: it keeps the name-only funnel
    // and the handler's read-only report.
    assert_eq!(typed_command_argument("GEOGRAPHICLOCATION"), None);
    assert!(!crate::session::commands::REFUSAL_TABLE
        .iter()
        .any(|(name, _)| *name == "GEOGRAPHICLOCATION"));
}

#[test]
pub(crate) fn geographiclocation_parses_report_reset_and_set() {
    assert_eq!(
        parse_geographiclocation_argument("REPORT"),
        Ok(GeographicLocationCommand::Report)
    );
    assert_eq!(
        parse_geographiclocation_argument("report"),
        Ok(GeographicLocationCommand::Report)
    );
    assert_eq!(
        parse_geographiclocation_argument("RESET"),
        Ok(GeographicLocationCommand::Reset)
    );
    assert_eq!(
        parse_geographiclocation_argument("clear"),
        Ok(GeographicLocationCommand::Reset)
    );
    assert_eq!(
        parse_geographiclocation_argument("SET crs"),
        Ok(GeographicLocationCommand::Set(GeoReferenceSpec {
            crs_name: "crs".into(),
            epsg: None,
            kind: None,
            unit: None,
            axes: None,
            north_degrees: None,
            up_direction: None,
            design_point: None,
            reference_point: None,
            user_scale_factor: None,
        }))
    );
    assert_eq!(
        parse_geographiclocation_argument(
            "set \"S-JTSK / Krovak East North\" EPSG 5514 KIND projected UNIT m AXES EAST NORTH \
             NORTH 90 UP 0 0 1 DESIGN 1 2 3 REFERENCE -742900 -1043000 0 SCALE 2.5"
        ),
        Ok(GeographicLocationCommand::Set(GeoReferenceSpec {
            crs_name: "S-JTSK / Krovak East North".into(),
            epsg: Some(5514),
            kind: Some(GeoReferenceKind::Projected),
            unit: Some("m".into()),
            axes: Some([GeoReferenceAxis::East, GeoReferenceAxis::North]),
            north_degrees: Some(90.0),
            up_direction: Some([0.0, 0.0, 1.0]),
            design_point: Some([1.0, 2.0, 3.0]),
            reference_point: Some([-742_900.0, -1_043_000.0, 0.0]),
            user_scale_factor: Some(2.5),
        }))
    );
    // Options are order-free; KIND is ASCII case-insensitive.
    assert_eq!(
        parse_geographiclocation_argument("SET crs SCALE 1 KIND Geographic"),
        Ok(GeographicLocationCommand::Set(GeoReferenceSpec {
            crs_name: "crs".into(),
            epsg: None,
            kind: Some(GeoReferenceKind::Geographic),
            unit: None,
            axes: None,
            north_degrees: None,
            up_direction: None,
            design_point: None,
            reference_point: None,
            user_scale_factor: Some(1.0),
        }))
    );
}

#[test]
pub(crate) fn a_minimal_set_builds_the_documented_default_record() {
    let GeographicLocationCommand::Set(spec) =
        parse_geographiclocation_argument("SET crs").unwrap()
    else {
        panic!("SET parses into the Set arm");
    };
    let georeference = spec.into_georeference().expect("valid record");
    assert!(georeference.is_georeferenced);
    assert_eq!(georeference.crs_name.as_deref(), Some("crs"));
    assert_eq!(georeference.kind, None, "no CRS kind is guessed");
    assert_eq!(georeference.epsg, None, "no EPSG code is guessed");
    assert_eq!(georeference.unit, None, "no unit is guessed");
    assert_eq!(georeference.axes, None, "no axes are guessed");
    assert_eq!(georeference.wkt, None);
    assert!(georeference.definition.is_empty());
    assert_eq!(georeference.design_point, [0.0, 0.0, 0.0]);
    assert_eq!(georeference.reference_point, [0.0, 0.0, 0.0]);
    assert_eq!(georeference.north_direction, [0.0, 1.0]);
    assert_eq!(georeference.up_direction, [0.0, 0.0, 1.0]);
    assert_eq!(georeference.horizontal_unit_scale, 1.0);
    assert_eq!(georeference.vertical_unit_scale, 1.0);
    assert_eq!(georeference.horizontal_units, 0);
    assert_eq!(georeference.vertical_units, 0);
    assert_eq!(georeference.scale_estimation_method, 1);
    assert_eq!(georeference.user_scale_factor, 1.0);
    assert!(!georeference.sea_level_correction);
    assert_eq!(georeference.sea_level_elevation, 0.0);
    assert_eq!(georeference.coordinate_projection_radius, 0.0);
}

#[test]
pub(crate) fn north_degrees_convert_clockwise_from_plus_y() {
    let build = |north: &str| {
        let line = format!("SET crs NORTH {north}");
        let GeographicLocationCommand::Set(spec) =
            parse_geographiclocation_argument(&line).unwrap()
        else {
            panic!("SET parses into the Set arm");
        };
        spec.into_georeference()
            .expect("valid record")
            .north_direction
    };
    let assert_vector = |got: [f64; 2], want: [f64; 2]| {
        assert!(
            (got[0] - want[0]).abs() < 1e-12 && (got[1] - want[1]).abs() < 1e-12,
            "got {got:?}, want {want:?}"
        );
    };
    assert_vector(build("0"), [0.0, 1.0]);
    assert_vector(build("90"), [1.0, 0.0]);
    assert_vector(build("180"), [0.0, -1.0]);
    assert_vector(build("270"), [-1.0, 0.0]);
    assert_vector(build("-90"), [-1.0, 0.0]);
}

#[test]
pub(crate) fn malformed_lines_are_geographiclocation_argument() {
    for bad in [
        "",
        " ",
        "REPORT x",
        "RESET 1",
        "CLEAR x",
        "BOGUS",
        "SET",
        "SET crs EPSG",
        "SET crs EPSG 1 EPSG 2",
        "SET crs UNIT m UNIT m",
        "SET crs KIND PROJECTED KIND geographic",
        "SET crs AXES EAST",
        "SET crs AXES EAST NORTH WEST",
        "SET crs NORTH",
        "SET crs NORTH 1 2",
        "SET crs UP 1 2",
        "SET crs DESIGN 1 2",
        "SET crs DESIGN 1 2 3 4",
        "SET crs REFERENCE 1 2",
        "SET crs SCALE",
        "SET crs SCALE 1 2",
        "SET crs ORIENTATION 90",
        "SET crs TRANSFORM 1",
        "SET crs \"unbalanced",
    ] {
        let error = parse_geographiclocation_argument(bad).unwrap_err();
        assert!(
            error.starts_with("geographiclocation.argument:"),
            "{bad:?}: {error}"
        );
        assert!(error.contains("nothing was written"), "{bad:?}: {error}");
    }
}

#[test]
pub(crate) fn out_of_domain_field_values_name_their_field() {
    let too_long = "x".repeat(257);
    let too_long_unit = "u".repeat(65);
    let cases: Vec<(String, &str)> = vec![
        (format!("SET \"{too_long}\""), "geographiclocation.crs_name"),
        ("SET \"\"".into(), "geographiclocation.crs_name"),
        ("SET crs EPSG 0".into(), "geographiclocation.epsg"),
        ("SET crs EPSG -1".into(), "geographiclocation.epsg"),
        ("SET crs EPSG abc".into(), "geographiclocation.epsg"),
        ("SET crs EPSG 4294967296".into(), "geographiclocation.epsg"),
        ("SET crs KIND FOO".into(), "geographiclocation.kind"),
        ("SET crs UNIT \"\"".into(), "geographiclocation.unit"),
        (
            format!("SET crs UNIT {too_long_unit}"),
            "geographiclocation.unit",
        ),
        ("SET crs AXES EAST UP".into(), "geographiclocation.axes"),
        ("SET crs NORTH nan".into(), "geographiclocation.north"),
        ("SET crs NORTH 1e3".into(), "geographiclocation.north"),
        ("SET crs UP 1 2 x".into(), "geographiclocation.up"),
        ("SET crs DESIGN 1 x 3".into(), "geographiclocation.design"),
        (
            "SET crs REFERENCE 1 2 nan".into(),
            "geographiclocation.reference",
        ),
        ("SET crs SCALE 0".into(), "geographiclocation.scale"),
        ("SET crs SCALE -1".into(), "geographiclocation.scale"),
        ("SET crs SCALE abc".into(), "geographiclocation.scale"),
    ];
    for (bad, want) in cases {
        let error = parse_geographiclocation_argument(&bad).unwrap_err();
        assert_eq!(field(error.clone()), want, "{bad}: {error}");
        assert!(error.contains("nothing was written"), "{bad}: {error}");
    }
}
