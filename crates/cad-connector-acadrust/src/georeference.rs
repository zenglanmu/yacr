//! GEODATA georeference import (acadrust `CadDocument::model_space_geodata`).
//!
//! The drawing's georeference lives in one model-space `GeoData` object linked
//! through the model-space extension dictionary (`ACAD_GEOGRAPHICDATA`). The
//! coordinate system is a MapGuide XML definition on R2010+ (a WKT PROJCS string
//! on R2009); upstream acadrust has no EPSG database, so the EPSG code, name,
//! unit and axes are whatever the definition itself carries. This module parses
//! the short MapGuide form `GeoCoordinateSystem::definition()` writes and keeps
//! the raw definition string verbatim for a re-export; anything it cannot
//! parse is left `None` and reported by name as an `import.geodata.*`
//! diagnostic (which turns completeness `Partial`), never guessed.

use cad_domain::{Diagnostic, GeoReference, GeoReferenceAxis, GeoReferenceKind};

/// Read the model-space georeference from an acadrust document.
///
/// Returns `None` when the drawing has no GEODATA object. A GEODATA whose
/// coordinate type is outside projected/geographic is reported and skipped
/// (it is not a CRS this build can model).
pub(crate) fn read_georeference(
    acad: &acadrust::CadDocument,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<GeoReference> {
    let Some(geodata) = acad.model_space_geodata() else {
        return None;
    };
    let expected_kind = match geodata.coordinate_type {
        2 => GeoReferenceKind::Projected,
        3 => GeoReferenceKind::Geographic,
        other => {
            diagnostics.push(Diagnostic {
                object: None,
                code: "import.geodata.coordinate_type".into(),
                message: format!(
                    "the model-space GEODATA declares coordinate_type {other}, which is neither \
                     projected (2) nor geographic (3); the georeference is not stored rather than \
                     guessing a coordinate system"
                ),
            });
            return None;
        }
    };

    if geodata.version != 3 {
        diagnostics.push(Diagnostic {
            object: None,
            code: "import.geodata.version".into(),
            message: format!(
                "the model-space GEODATA has version {} (not the R2013+ version 3); its fields \
                 were read with acadrust's version-aware layout and a re-export writes version 3, \
                 so the legacy record layout is not preserved verbatim",
                geodata.version
            ),
        });
    }

    let definition = geodata.coordinate_system_definition.clone();
    let parts = parse_definition(&definition);

    let kind = match parts.kind {
        Some(kind) if kind == expected_kind => Some(kind),
        Some(_) => {
            diagnostics.push(Diagnostic {
                object: None,
                code: "import.geodata.kind".into(),
                message: "the GEODATA definition element (projected/geographic) disagrees with \
                          its coordinate_type; the kind is not stored rather than guessing"
                    .into(),
            });
            None
        }
        None => {
            diagnostics.push(Diagnostic {
                object: None,
                code: "import.geodata.kind".into(),
                message: "the GEODATA coordinate-system definition does not name a projected or \
                          geographic system in the supported MapGuide form; the kind is not stored"
                    .into(),
            });
            None
        }
    };
    if parts.name.is_none() {
        diagnostics.push(Diagnostic {
            object: None,
            code: "import.geodata.crs_name".into(),
            message: "the GEODATA coordinate-system definition carries no parseable <Name>; the \
                      CRS name is not stored"
                .into(),
        });
    }
    if parts.unit.is_none() {
        diagnostics.push(Diagnostic {
            object: None,
            code: "import.geodata.unit".into(),
            message: "the GEODATA coordinate-system definition carries no parseable Axis uom; \
                      the unit is not stored"
                .into(),
        });
    }
    if parts.axes.is_none() {
        diagnostics.push(Diagnostic {
            object: None,
            code: "import.geodata.axes".into(),
            message: "the GEODATA coordinate-system definition does not carry two parseable \
                      coordinate-system axes; the axis order is not stored"
                .into(),
        });
    }

    let mut unmodelled: Vec<&str> = Vec::new();
    if geodata.version == 3 {
        if !geodata.geo_rss_tag.is_empty() {
            unmodelled.push("geo_rss_tag");
        }
        if !geodata.observation_from_tag.is_empty() {
            unmodelled.push("observation_from_tag");
        }
        if !geodata.observation_to_tag.is_empty() {
            unmodelled.push("observation_to_tag");
        }
        if !geodata.observation_coverage_tag.is_empty() {
            unmodelled.push("observation_coverage_tag");
        }
        if !geodata.mesh_points.is_empty() {
            unmodelled.push("mesh_points");
        }
        if !geodata.mesh_faces.is_empty() {
            unmodelled.push("mesh_faces");
        }
        if !geodata.civil_trailing_words.is_empty() {
            unmodelled.push("civil_trailing_words");
        }
    }
    if !unmodelled.is_empty() {
        diagnostics.push(Diagnostic {
            object: None,
            code: "import.geodata.fields_not_modelled".into(),
            message: format!(
                "the GEODATA carries field(s) this build does not model ({}); they are not stored \
                 and a re-export writes the modelled fields only",
                unmodelled.join(", ")
            ),
        });
    }

    let wkt = if geodata.coordinate_system_wkt.is_empty() {
        None
    } else {
        Some(geodata.coordinate_system_wkt.clone())
    };

    let georeference = GeoReference {
        is_georeferenced: true,
        kind,
        crs_name: parts.name,
        epsg: parts.epsg,
        unit: parts.unit,
        axes: parts.axes,
        wkt,
        definition,
        design_point: point3(geodata.design_point),
        reference_point: point3(geodata.reference_point),
        north_direction: [geodata.north_direction.x, geodata.north_direction.y],
        up_direction: point3(geodata.up_direction),
        horizontal_unit_scale: geodata.horizontal_unit_scale,
        vertical_unit_scale: geodata.vertical_unit_scale,
        horizontal_units: geodata.horizontal_units,
        vertical_units: geodata.vertical_units,
        scale_estimation_method: geodata.scale_estimation_method,
        user_scale_factor: geodata.user_scale_factor,
        sea_level_correction: geodata.sea_level_correction,
        sea_level_elevation: geodata.sea_level_elevation,
        coordinate_projection_radius: geodata.coordinate_projection_radius,
    };
    if let Err(error) = georeference.validate() {
        diagnostics.push(Diagnostic {
            object: None,
            code: "import.geodata.invalid".into(),
            message: format!("the model-space GEODATA is not stored: {error}"),
        });
        return None;
    }
    Some(georeference)
}

fn point3(point: acadrust::types::Vector3) -> [f64; 3] {
    [point.x, point.y, point.z]
}

/// The structured fields parsed out of the short MapGuide coordinate-system
/// definition.
#[derive(Default)]
struct DefinitionParts {
    kind: Option<GeoReferenceKind>,
    name: Option<String>,
    epsg: Option<u32>,
    unit: Option<String>,
    axes: Option<[GeoReferenceAxis; 2]>,
}

fn parse_definition(definition: &str) -> DefinitionParts {
    let projected = definition.contains("<ProjectedCoordinateSystem");
    let geographic = definition.contains("<GeographicCoordinateSystem");
    let kind = match (projected, geographic) {
        (true, false) => Some(GeoReferenceKind::Projected),
        (false, true) => Some(GeoReferenceKind::Geographic),
        _ => None,
    };
    DefinitionParts {
        kind,
        name: element_text(definition, "Name").and_then(|name| {
            let trimmed = name.trim().to_string();
            (!trimmed.is_empty()).then_some(trimmed)
        }),
        epsg: parse_epsg(definition),
        unit: axis_uom(definition).and_then(|unit| {
            let trimmed = unit.trim().to_string();
            (!trimmed.is_empty()).then_some(trimmed)
        }),
        axes: parse_axes(definition),
    }
}

/// The XML-unescaped text of the first `<tag>...</tag>` element.
fn element_text(text: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = text.find(&open)? + open.len();
    let rest = &text[start..];
    let end = rest.find(&close)?;
    Some(xml_unescape(&rest[..end]))
}

/// The `EPSG:<code>` / `<Alias id="<code>">` code carried by the definition.
fn parse_epsg(definition: &str) -> Option<u32> {
    for marker in ["id=\"EPSG:", "<ObjectId>EPSG:"] {
        let Some(position) = definition.find(marker) else {
            continue;
        };
        let digits: String = definition[position + marker.len()..]
            .chars()
            .take_while(|character| character.is_ascii_digit())
            .collect();
        if let Some(code) = digits.parse::<u32>().ok().filter(|code| *code != 0) {
            return Some(code);
        }
    }
    let alias = definition.find("<Alias id=\"")? + "<Alias id=\"".len();
    let digits: String = definition[alias..]
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .collect();
    digits.parse::<u32>().ok().filter(|code| *code != 0)
}

/// The `uom` attribute of the first `<Axis ...>` element.
fn axis_uom(definition: &str) -> Option<String> {
    let start = definition.find("<Axis ")? + "<Axis ".len();
    let rest = &definition[start..];
    let end = rest.find('>')?;
    let tag = &rest[..end];
    let value_start = tag.find("uom=\"")? + "uom=\"".len();
    let value_rest = &tag[value_start..];
    let value_end = value_rest.find('"')?;
    Some(xml_unescape(&value_rest[..value_end]))
}

/// The first two `<CoordinateSystemAxis>` blocks mapped to their direction.
fn parse_axes(definition: &str) -> Option<[GeoReferenceAxis; 2]> {
    let mut axes: Vec<GeoReferenceAxis> = Vec::new();
    let mut remaining = definition;
    while let Some(start) = remaining.find("<CoordinateSystemAxis>") {
        let after = &remaining[start + "<CoordinateSystemAxis>".len()..];
        let end = after.find("</CoordinateSystemAxis>")?;
        let block = &after[..end];
        let axis = ["AxisName", "AxisAbbreviation", "AxisDirection"]
            .iter()
            .find_map(|tag| element_text(block, tag))
            .and_then(|text| GeoReferenceAxis::parse(text.trim()));
        match axis {
            Some(axis) => axes.push(axis),
            None => return None,
        }
        remaining = &after[end + "</CoordinateSystemAxis>".len()..];
        if axes.len() > 2 {
            return None;
        }
    }
    match axes.as_slice() {
        [first, second] => Some([*first, *second]),
        _ => None,
    }
}

fn xml_unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}
