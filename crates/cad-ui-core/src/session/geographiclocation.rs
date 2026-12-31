//! Typed-argument forms of `GEOGRAPHICLOCATION` (Round 59).
//!
//! `GEOGRAPHICLOCATION` was a Wave 22 named refusal (`geographiclocation.
//! unsupported: this build has no geographic/GIS or online-map model`). It is
//! now a bounded typed command over the **stored** document georeference
//! (`tables/georeference.json`, `.ymodel` minor 117), the record the Round 55
//! GEODATA lane imports/exports:
//!
//! * bare `GEOGRAPHICLOCATION` / `GEOGRAPHICLOCATION REPORT` — read-only report
//!   of the stored record (the bare selector never reaches this parser; it
//!   keeps the name-only funnel and answers the report in `cad-app`);
//! * `GEOGRAPHICLOCATION RESET` / `CLEAR` — clear the stored georeference;
//! * `GEOGRAPHICLOCATION SET <crs_name> [options]` — replace the whole record:
//!   `[EPSG <code>] [KIND PROJECTED|GEOGRAPHIC] [UNIT <unit>] [AXES <a1> <a2>]
//!   [NORTH <deg>] [UP <x> <y> <z>] [DESIGN <x> <y> <z>] [REFERENCE <x> <y> <z>]
//!   [SCALE <factor>]`.
//!
//! This module owns the **syntax** (token shape, option names, duplicates,
//! missing values) and the per-field value checks so a command-line error names
//! its field: `geographiclocation.argument` for an unknown/duplicate/malformed
//! line, `geographiclocation.<field>` for a field value outside its domain.
//! Every refusal says `nothing was written`. `cad-app::app_geographiclocation`
//! re-checks the same field domain for direct payload callers and owns the
//! one-revision/one-undo-step write and the Viewer refusal.
//!
//! `<crs_name>` is one token or one double-quoted run (`"S-JTSK / Krovak East
//! North"`); the tokenizer is the shared quote-aware one (`split_quoted_tokens`),
//! the same `RENAME`/`LINETYPE` use. `NORTH <deg>` is degrees clockwise from
//! drawing +Y (0 = +Y, 90 = +X), stored as the unit vector `(sin, cos)` — the
//! R2009 GEODATA north-angle convention. No projection, coordinate
//! transformation, geodetic calculation or GIS/map lookup is performed.

use cad_app::{CommandId, CommandPayload, GeoReferenceSpec, GeographicLocationCommand};
use cad_domain::georeference::{
    GeoReferenceAxis, GeoReferenceKind, GEOREFERENCE_NAME_MAX_CHARS, GEOREFERENCE_UNIT_MAX_CHARS,
};

use super::commands::{parse_signed_decimal, split_quoted_tokens};

/// The typed georeference selector.
pub const GEOGRAPHICLOCATION_SELECTOR: &str = "GEOGRAPHICLOCATION";

/// The `SET` option keywords in their documented order (each at most once).
const SET_OPTIONS: [&str; 9] = [
    "EPSG",
    "KIND",
    "UNIT",
    "AXES",
    "NORTH",
    "UP",
    "DESIGN",
    "REFERENCE",
    "SCALE",
];

fn argument_error(detail: &str) -> String {
    format!("geographiclocation.argument: {detail}; nothing was written")
}

fn field_error(field: &str, detail: impl Into<String>) -> String {
    format!(
        "geographiclocation.{field}: {}; nothing was written",
        detail.into()
    )
}

fn parse_axis(token: &str) -> Option<GeoReferenceAxis> {
    match token.to_ascii_uppercase().as_str() {
        "EAST" => Some(GeoReferenceAxis::East),
        "WEST" => Some(GeoReferenceAxis::West),
        "NORTH" => Some(GeoReferenceAxis::North),
        "SOUTH" => Some(GeoReferenceAxis::South),
        _ => None,
    }
}

fn parse_point3(values: &[String], field: &'static str) -> Result<[f64; 3], String> {
    let parsed = parse_signed_decimal(&values[0])
        .zip(parse_signed_decimal(&values[1]))
        .zip(parse_signed_decimal(&values[2]))
        .map(|((x, y), z)| [x, y, z]);
    parsed.ok_or_else(|| {
        field_error(
            field,
            format!("expected three finite decimal coordinates, got {values:?}"),
        )
    })
}

fn parse_set(tokens: &[String]) -> Result<GeographicLocationCommand, String> {
    let Some((name, rest)) = tokens.split_first() else {
        return Err(argument_error(
            "SET needs a <crs_name> (quote a name that contains spaces)",
        ));
    };
    let crs_name = name.trim();
    if crs_name.is_empty() || crs_name.chars().count() > GEOREFERENCE_NAME_MAX_CHARS {
        return Err(field_error(
            "crs_name",
            format!(
                "expected 1..={GEOREFERENCE_NAME_MAX_CHARS} non-blank characters, got {name:?}"
            ),
        ));
    }
    let mut spec = GeoReferenceSpec {
        crs_name: crs_name.to_string(),
        epsg: None,
        kind: None,
        unit: None,
        axes: None,
        north_degrees: None,
        up_direction: None,
        design_point: None,
        reference_point: None,
        user_scale_factor: None,
    };
    let mut seen = [false; SET_OPTIONS.len()];
    let mut index = 0;
    while index < rest.len() {
        let keyword = rest[index].to_ascii_uppercase();
        let Some(slot) = SET_OPTIONS.iter().position(|option| *option == keyword) else {
            return Err(argument_error(&format!(
                "unknown SET option {keyword:?}; the options are EPSG, KIND, UNIT, AXES, NORTH, \
                 UP, DESIGN, REFERENCE and SCALE"
            )));
        };
        if seen[slot] {
            return Err(argument_error(&format!(
                "duplicate {keyword} option; each option may appear at most once"
            )));
        }
        seen[slot] = true;
        let arity = match keyword.as_str() {
            "AXES" => 2,
            "UP" | "DESIGN" | "REFERENCE" => 3,
            _ => 1,
        };
        let values = rest
            .get(index + 1..index + 1 + arity)
            .ok_or_else(|| argument_error(&format!("{keyword} needs {arity} value(s)")))?;
        match keyword.as_str() {
            "EPSG" => {
                let token = &values[0];
                let code = if !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_digit()) {
                    token.parse::<u32>().ok()
                } else {
                    None
                };
                match code {
                    Some(code) if code > 0 => spec.epsg = Some(code),
                    _ => {
                        return Err(field_error(
                            "epsg",
                            format!("expected a positive integer, got {token:?}"),
                        ))
                    }
                }
            }
            "KIND" => {
                let token = &values[0];
                match GeoReferenceKind::parse(token) {
                    Some(kind) => spec.kind = Some(kind),
                    None => {
                        return Err(field_error(
                            "kind",
                            format!("expected PROJECTED or GEOGRAPHIC, got {token:?}"),
                        ))
                    }
                }
            }
            "UNIT" => {
                let token = &values[0];
                let unit = token.trim();
                if unit.is_empty() || unit.chars().count() > GEOREFERENCE_UNIT_MAX_CHARS {
                    return Err(field_error(
                        "unit",
                        format!(
                            "expected 1..={GEOREFERENCE_UNIT_MAX_CHARS} non-blank characters, \
                             got {token:?}"
                        ),
                    ));
                }
                spec.unit = Some(unit.to_string());
            }
            "AXES" => {
                let axes = parse_axis(&values[0]).zip(parse_axis(&values[1]));
                match axes {
                    Some(axes) => spec.axes = Some([axes.0, axes.1]),
                    None => {
                        return Err(field_error(
                            "axes",
                            format!(
                                "expected two axes of EAST|WEST|NORTH|SOUTH, got {:?} and {:?}",
                                values[0], values[1]
                            ),
                        ))
                    }
                }
            }
            "NORTH" => {
                let token = &values[0];
                let degrees = parse_signed_decimal(token).ok_or_else(|| {
                    field_error(
                        "north",
                        format!("expected a finite decimal degree angle, got {token:?}"),
                    )
                })?;
                spec.north_degrees = Some(degrees);
            }
            "UP" => spec.up_direction = Some(parse_point3(values, "up")?),
            "DESIGN" => spec.design_point = Some(parse_point3(values, "design")?),
            "REFERENCE" => spec.reference_point = Some(parse_point3(values, "reference")?),
            "SCALE" => {
                let token = &values[0];
                let factor = parse_signed_decimal(token)
                    .filter(|value| *value > 0.0)
                    .ok_or_else(|| {
                        field_error(
                            "scale",
                            format!("expected a positive finite scale factor, got {token:?}"),
                        )
                    })?;
                spec.user_scale_factor = Some(factor);
            }
            _ => unreachable!("the keyword came from SET_OPTIONS"),
        }
        index += 1 + arity;
    }
    Ok(GeographicLocationCommand::Set(spec))
}

/// Parse one typed `GEOGRAPHICLOCATION` argument.
///
/// Returns the typed payload for `REPORT`, `RESET`/`CLEAR` and `SET ...`, or the
/// stable refusal reason (`geographiclocation.argument` for an unknown,
/// duplicate or malformed line; `geographiclocation.<field>` for a field value
/// outside its domain). A bare `GEOGRAPHICLOCATION` never reaches this parser.
pub fn parse_geographiclocation_argument(
    argument: &str,
) -> Result<GeographicLocationCommand, String> {
    let tokens = split_quoted_tokens(argument)
        .ok_or_else(|| argument_error("the double quotes are unbalanced"))?;
    let Some(head) = tokens.first() else {
        return Err(argument_error(
            "the argument is empty; the forms are REPORT, RESET, CLEAR and SET <crs_name> \
             [options]",
        ));
    };
    match head.to_ascii_uppercase().as_str() {
        "REPORT" => {
            if tokens.len() != 1 {
                return Err(argument_error("REPORT takes no further tokens"));
            }
            Ok(GeographicLocationCommand::Report)
        }
        "RESET" | "CLEAR" => {
            if tokens.len() != 1 {
                return Err(argument_error("RESET/CLEAR takes no further tokens"));
            }
            Ok(GeographicLocationCommand::Reset)
        }
        "SET" => parse_set(&tokens[1..]),
        other => Err(argument_error(&format!(
            "unknown option {other:?}; the forms are REPORT, RESET, CLEAR and SET <crs_name> \
             [EPSG <code>] [KIND PROJECTED|GEOGRAPHIC] [UNIT <unit>] [AXES <a1> <a2>] \
             [NORTH <deg>] [UP <x> <y> <z>] [DESIGN <x> <y> <z>] \
             [REFERENCE <x> <y> <z>] [SCALE <factor>]"
        ))),
    }
}

impl super::CadSession {
    /// Dispatch one typed `GEOGRAPHICLOCATION <argument>` line.
    ///
    /// A malformed line is refused before IPC with the parser's stable reason;
    /// a valid line dispatches the typed payload to `cad-app`, which owns the
    /// Viewer refusal, the one-revision/one-undo-step write and the report.
    pub(super) fn geographiclocation_argument(&self, argument: &str) -> Result<(), String> {
        let input = match parse_geographiclocation_argument(argument) {
            Ok(input) => input,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.dispatch_typed_argument(
            GEOGRAPHICLOCATION_SELECTOR,
            CommandId::GeographicLocation,
            CommandPayload::GeographicLocation(input),
        )
    }
}
