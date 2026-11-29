#![allow(unused_imports, unused_macros)]
use super::*;

/// Resolve the project's declared length unit without inventing a default.
pub(crate) fn resolve_units(decoder: &mut EntityDecoder<'_>) -> Units {
    let Some(project) = decoder.project_id() else {
        return Units::Unknown;
    };
    let declared = declares_length_unit(decoder, project);
    match resolve_length_unit(decoder, project) {
        Ok(unit) if unit.unusable_factor.is_some() => Units::Refused,
        // `extract_length_unit_scale` answers `1.0` both for a declared metre
        // and for a project with no length unit at all. Only the former is a
        // known unit; an absent assignment stays unknown (raw file numbers).
        Ok(unit) if declared && unit.scale.is_finite() && unit.scale > 0.0 => {
            Units::Canonical(unit.scale)
        }
        _ => Units::Unknown,
    }
}
/// Whether the project's `IfcUnitAssignment` actually lists a length unit.
///
/// `ifc_lite_core::extract_length_unit_scale` defaults to `1.0` when the
/// assignment is absent; a metre default there is not a declaration, and this
/// adapter must not report it as one.
pub(crate) fn declares_length_unit(decoder: &mut EntityDecoder<'_>, project: u32) -> bool {
    use ifc_lite_core::slot;
    let Ok(entity) = decoder.decode_by_id(project) else {
        return false;
    };
    let Some(assignment_ref) = entity.ref_at(slot::IfcProject::UNITS_IN_CONTEXT) else {
        return false;
    };
    let Ok(assignment) = decoder.decode_by_id(assignment_ref) else {
        return false;
    };
    let Some(units) = assignment
        .attr(slot::IfcUnitAssignment::UNITS)
        .and_then(|value| value.as_list())
    else {
        return false;
    };
    let references: Vec<u32> = units
        .iter()
        .filter_map(|value| value.as_entity_ref())
        .collect();
    for unit_ref in references {
        let Ok(unit) = decoder.decode_by_id(unit_ref) else {
            continue;
        };
        if matches!(
            unit.ifc_type.as_str(),
            "IFCSIUNIT" | "IFCCONVERSIONBASEDUNIT"
        ) && unit.enum_at(slot::IfcNamedUnit::UNIT_TYPE) == Some("LENGTHUNIT")
        {
            return true;
        }
    }
    false
}
/// Stored coordinates are metres; display follows the authored unit when it is
/// representable by [`Unit`], otherwise it stays metres.
pub(crate) fn unit_context(units: Units) -> UnitContext {
    let Units::Canonical(scale) = units else {
        return UnitContext::drawing_units();
    };
    let (display, display_per_source, _) = unit_display(scale);
    UnitContext {
        source: Unit::Meter,
        display,
        display_per_source: Some(display_per_source),
        decimal_places: 3,
    }
}
/// The display unit and its ratio from stored metres, for the four units the
/// domain models. The flag is `false` for a declared unit outside that set
/// (yard, kilometre, …), whose lengths then display as metres.
pub(crate) fn unit_display(scale: f64) -> (Unit, f64, bool) {
    let matches = |target: f64| (scale - target).abs() <= target.abs() * 1e-9;
    if matches(0.001) {
        (Unit::Millimeter, 1000.0, true)
    } else if matches(1.0) {
        (Unit::Meter, 1.0, true)
    } else if matches(0.0254) {
        (Unit::Inch, 1.0 / 0.0254, true)
    } else if matches(0.3048) {
        (Unit::Foot, 1.0 / 0.3048, true)
    } else {
        (Unit::Meter, 1.0, false)
    }
}
/// Record the unit behaviour as a diagnostic, marking `Partial` when unknown.
pub(crate) fn record_units(import: &mut MeshImport, units: Units) {
    match units {
        Units::Canonical(scale) => {
            let (_, _, representable) = unit_display(scale);
            let note = if representable {
                String::new()
            } else {
                "; this declared unit is not representable by the domain's unit set, so lengths \
                 display as metres"
                    .to_string()
            };
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_UNITS_CANONICALISED.into(),
                    message: format!(
                        "ifc-lite-geometry scales every position and placement from the IFC \
                         declared length unit ({scale} m per file unit) to metres; the database \
                         stores metres{note}"
                    ),
                },
                None,
            );
        }
        Units::Refused => {
            // The caller refuses the whole import before this point.
        }
        Units::Unknown => {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_UNITS_UNKNOWN.into(),
                    message: "the IFC project's length unit did not resolve; coordinates were \
                              left unscaled in the file's own numbers and are reported as \
                              drawing units, never assumed to be millimetres"
                        .into(),
                },
                Some(
                    "the IFC length unit did not resolve; coordinates are drawing units, not a \
                     known length unit"
                        .to_string(),
                ),
            );
        }
    }
}
/// Drain the router's own failure channel into stable diagnostics.
pub(crate) fn drain_router_diagnostics(router: &GeometryRouter, import: &mut MeshImport) {
    // Item-level drops inside a partially successful element are invisible in
    // the returned mesh; the router counts them by IFC type.
    let mut unsupported: Vec<(String, u64)> = router.take_unsupported_items().into_iter().collect();
    unsupported.sort_by(|left, right| left.0.cmp(&right.0));
    let mut unsupported_total = 0u64;
    for (type_name, count) in unsupported {
        unsupported_total += count;
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_ITEM_UNSUPPORTED.into(),
                message: format!(
                    "{count} {type_name} representation item(s) had no geometry processor or \
                     failed to mesh and were dropped from their product"
                ),
            },
            None,
        );
    }
    if unsupported_total > 0 {
        import.note_partial(format!(
            "{unsupported_total} IFC representation item(s) were unsupported or failed to mesh"
        ));
    }

    let mut failures = 0usize;
    let mut products = 0usize;
    for (product, product_failures) in router.take_csg_failures() {
        products += 1;
        for failure in product_failures {
            failures += 1;
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_CSG_FAILURE.into(),
                    message: format!("IFC product #{product}: {failure}"),
                },
                None,
            );
        }
    }
    if failures > 0 {
        import.note_partial(format!(
            "{failures} IFC opening/CSG operation(s) failed on {products} product(s); the \
             affected meshes may be uncut or partially cut"
        ));
    }
    let oversized = router.take_content_hash_oversized_ref_drops();
    if oversized > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_CONTENT_HASH_DROP.into(),
                message: format!(
                    "{oversized} IFC geometry reference(s) above the u32 mesh index range were \
                     refused by content dedup; the affected geometry may be incomplete"
                ),
            },
            Some(format!(
                "{oversized} IFC geometry reference(s) were refused above the u32 index range"
            )),
        );
    }
}
/// The IFC connector descriptor (IFC2X3 / IFC4 / IFC4X3).
///
/// Import is owned by this crate. Export is the [`export`] module of the same
/// connector: it projects model-space meshes into a fresh IFC4 file, so it is L1
/// and lossy (analytic geometry, layers, blocks and paper space are not
/// represented; every drop is reported).
///
/// `spec` is [`SpecVisibility::Public`]: IFC2X3/IFC4/IFC4X3 are published
/// buildingSMART schemas (`THIRD_PARTY_NOTICES.md`:39-40).
pub const DESCRIPTOR_IFC: ConnectorDescriptor = ConnectorDescriptor {
    id: "ifc",
    name_key: "connector.ifc.name",
    extensions: &["ifc"],
    spec: SpecVisibility::Public,
    import: Some(ImportCapability {
        versions: "IFC2X3 / IFC4 / IFC4X3",
        container: "step",
    }),
    export: Some(ExportCapability {
        versions: "IFC4",
        level: FidelityLevel::L1,
        lossy: true,
        experimental: false,
    }),
    declared_classes: &[],
};
