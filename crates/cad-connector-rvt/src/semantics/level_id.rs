#![allow(unused_imports, unused_macros)]
use super::*;

/// `level:rvt:<GlobalId-or-name>`, with `#<index>` only when two same-named
/// storeys carry no GlobalId and different elevations.
pub(crate) fn level_id(
    definitions: &BimDefinitions,
    index: usize,
    key: &str,
    elevation: Option<f64>,
) -> String {
    let base = format!("level:{CONNECTOR}:{key}");
    match definitions.get(&base) {
        None => base,
        Some(BimDefinition::Level {
            elevation: existing,
            ..
        }) if *existing == elevation => base,
        _ => format!("{base}#{index}"),
    }
}

// ---------------------------------------------------------------------------
// Types.
// ---------------------------------------------------------------------------
pub(crate) fn resolve_type(
    model: &IfcModel,
    element_id: Option<u32>,
    element_name: Option<&str>,
    category: Option<&str>,
    definitions: &mut BimDefinitions,
    counts: &mut SemanticsCounts,
) -> Option<String> {
    let type_element_id = model.element_type_ids.get(&element_id?)?.to_owned();
    // Revit names an instance `Family:Type`; only the Type half names the type
    // object. No colon means no honest type name: no definition is invented.
    let Some(type_name) = element_name
        .and_then(|name| name.rsplit_once(':'))
        .map(|(_, tail)| tail.trim())
        .filter(|tail| !tail.is_empty())
    else {
        counts.type_name_missing += 1;
        return None;
    };
    let id = format!("type:{CONNECTOR}:{type_element_id}");
    if definitions.get(&id).is_some() {
        return Some(id);
    }
    let psets = model
        .type_property_sets
        .get(&type_element_id)
        .map(|sets| convert_psets(sets, counts))
        .unwrap_or_default();
    let row = BimDefinition::Type {
        id: id.clone(),
        name: type_name.to_string(),
        // `IfcModel` exposes the type's ElementId, not the IFC type-object
        // class it is written as; deriving `IfcWallType` from the category
        // would be a guess, so the class stays unknown.
        class: None,
        category: category.map(str::to_string),
        psets,
        source: BimSource {
            connector: CONNECTOR.to_string(),
            document_id: None,
            id: Some(type_element_id.to_string()),
            native_id: None,
        },
        evidence: BimEvidence::Declared,
    };
    insert_definition(definitions, counts, row).then_some(id)
}

// ---------------------------------------------------------------------------
// Materials.
// ---------------------------------------------------------------------------
pub(crate) fn resolve_material(
    model: &IfcModel,
    material_index: Option<usize>,
    definitions: &mut BimDefinitions,
    counts: &mut SemanticsCounts,
) -> Option<String> {
    let index = material_index?;
    let Some(material) = model.materials.get(index) else {
        counts.material_unresolved += 1;
        return None;
    };
    let Some(name) = bounded(&material.name, counts) else {
        counts.material_unresolved += 1;
        return None;
    };
    let id = format!("material:{CONNECTOR}:{name}");
    if definitions.get(&id).is_some() {
        return Some(id);
    }
    let row = BimDefinition::Material {
        id: id.clone(),
        name,
        source: BimSource {
            connector: CONNECTOR.to_string(),
            document_id: None,
            id: Some(format!("#{index}")),
            native_id: Some(index.to_string()),
        },
        evidence: BimEvidence::Declared,
    };
    insert_definition(definitions, counts, row).then_some(id)
}

// ---------------------------------------------------------------------------
// Property sets.
// ---------------------------------------------------------------------------
pub(crate) fn convert_psets(
    sets: &[PropertySet],
    counts: &mut SemanticsCounts,
) -> Vec<BimPropertySet> {
    let mut converted = Vec::new();
    for set in sets {
        if converted.len() >= BIM_MAX_PSETS_PER_ELEMENT {
            counts.budget_exceeded += 1;
            continue;
        }
        if let Some(set) = convert_pset(set, counts) {
            converted.push(set);
        }
    }
    converted
}
pub(crate) fn convert_pset(
    set: &PropertySet,
    counts: &mut SemanticsCounts,
) -> Option<BimPropertySet> {
    let name = bounded(&set.name, counts)?;
    let mut properties = Vec::new();
    for property in &set.properties {
        if properties.len() >= BIM_MAX_PROPERTIES_PER_SET {
            counts.budget_exceeded += 1;
            continue;
        }
        let Some(property_name) = bounded(&property.name, counts) else {
            continue;
        };
        match convert_value(&property.value) {
            Some(value) => properties.push(BimProperty {
                name: property_name,
                value,
            }),
            None => counts.property_value_unsupported += 1,
        }
    }
    Some(BimPropertySet { name, properties })
}
/// Convert one declared IFC value into the closed [`BimValue`] model.
///
/// `None` is a value the model cannot represent (ADR-0042 D2): enumerated,
/// list-valued, an unknown logical, or a non-finite real. The caller counts it;
/// nothing is flattened into a string that would look like the source's value.
pub(crate) fn convert_value(value: &PropertyValue) -> Option<BimValue> {
    Some(match value {
        PropertyValue::Text(text)
        | PropertyValue::Label(text)
        | PropertyValue::Identifier(text) => BimValue::Text(text.clone()),
        PropertyValue::Integer(number) => BimValue::Integer(*number),
        PropertyValue::Real(number) => BimValue::Real {
            value: finite(*number)?,
            ifc_type: None,
            unit: None,
        },
        PropertyValue::Boolean(value) => BimValue::Bool(*value),
        // A three-valued logical with no value is unknown, not `false` and not
        // an explicit null; the BIM value model has no "unknown" form.
        PropertyValue::Logical(Some(value)) => BimValue::Bool(*value),
        PropertyValue::Logical(None) => return None,
        // Revit stores these in feet / square feet / cubic feet / pounds; the
        // BIM property model stores metres / SI, so the conversion happens here
        // and the measure is named on the value.
        PropertyValue::LengthFeet(feet) => {
            measure(*feet * FEET_TO_METRES, "IfcLengthMeasure", "m")?
        }
        PropertyValue::PositiveLengthFeet(feet) => {
            measure(*feet * FEET_TO_METRES, "IfcPositiveLengthMeasure", "m")?
        }
        PropertyValue::AngleRadians(radians) => measure(*radians, "IfcPlaneAngleMeasure", "rad")?,
        PropertyValue::AreaSquareFeet(square_feet) => {
            measure(*square_feet * 0.092_903_04, "IfcAreaMeasure", "m2")?
        }
        PropertyValue::VolumeCubicFeet(cubic_feet) => {
            measure(*cubic_feet * 0.028_316_846_592, "IfcVolumeMeasure", "m3")?
        }
        PropertyValue::CountValue(count) => BimValue::Integer(*count),
        PropertyValue::TimeSeconds(seconds) => measure(*seconds, "IfcTimeMeasure", "s")?,
        PropertyValue::MassPounds(pounds) => {
            measure(*pounds * 0.453_592_37, "IfcMassMeasure", "kg")?
        }
        PropertyValue::ThermalTransmittance(value) => {
            measure(*value, "IfcThermalTransmittanceMeasure", "W/(m2.K)")?
        }
        PropertyValue::VolumetricFlowRate(value) => {
            measure(*value, "IfcVolumetricFlowRateMeasure", "m3/s")?
        }
        PropertyValue::Pressure(value) => measure(*value, "IfcPressureMeasure", "Pa")?,
        PropertyValue::Power(value) => measure(*value, "IfcPowerMeasure", "W")?,
        PropertyValue::ElectricVoltage(value) => measure(*value, "IfcElectricVoltageMeasure", "V")?,
        PropertyValue::ElectricCurrent(value) => measure(*value, "IfcElectricCurrentMeasure", "A")?,
        PropertyValue::Ratio(value) => measure(*value, "IfcRatioMeasure", "")?,
        // Enumerated sets and lists have no BIM value form (D2).
        PropertyValue::List(_) | PropertyValue::Enumerated(_) => return None,
        // `PropertyValue` is `#[non_exhaustive]`: a future variant has no form
        // here either.
        _ => return None,
    })
}
/// A named measure as a [`BimValue::Real`], or `None` for a non-finite number.
pub(crate) fn measure(value: f64, ifc_type: &str, unit: &str) -> Option<BimValue> {
    Some(BimValue::Real {
        value: finite(value)?,
        ifc_type: Some(ifc_type.to_string()),
        unit: (!unit.is_empty()).then(|| unit.to_string()),
    })
}
pub(crate) fn finite(value: f64) -> Option<f64> {
    value.is_finite().then_some(value)
}

// ---------------------------------------------------------------------------
// Categories.
// ---------------------------------------------------------------------------
/// Normalize `rvt`'s uppercase STEP entity name to IFC's spelling.
///
/// `"IFCWALL"` becomes `"IfcWall"`, `"IFCCURTAINWALL"` `"IfcCurtainWall"`. The
/// canonical spellings of the entities `rvt`'s category map emits are spelled
/// out; anything else becomes `Ifc` + the tail with its first letter upper-cased
/// and the rest lower-cased, which is deterministic but not claimed to be the
/// IFC spelling. An empty name yields `None`.
pub fn normalize_ifc_category(ifc_type: &str) -> Option<String> {
    let trimmed = ifc_type.trim();
    if trimmed.is_empty() {
        return None;
    }
    let upper = trimmed.to_ascii_uppercase();
    if let Some((_, canonical)) = CANONICAL_IFC_TYPES
        .iter()
        .find(|(step_name, _)| *step_name == upper)
    {
        return Some((*canonical).to_string());
    }
    let tail = upper.strip_prefix("IFC").unwrap_or(&upper);
    let mut chars = tail.chars();
    let first = chars.next()?;
    Some(format!(
        "Ifc{}{}",
        first.to_ascii_uppercase(),
        chars.as_str().to_ascii_lowercase()
    ))
}
/// The IFC4 spellings of the entities `vendor/rvt/src/ifc/category_map.rs` maps
/// Revit classes to. Sorted by STEP name; looked up with `==` (the list is
/// small and the scan happens once per element).
pub(crate) const CANONICAL_IFC_TYPES: &[(&str, &str)] = &[
    ("IFCAIRTERMINAL", "IfcAirTerminal"),
    ("IFCALARM", "IfcAlarm"),
    ("IFCBEAM", "IfcBeam"),
    ("IFCBUILDINGELEMENTPROXY", "IfcBuildingElementProxy"),
    ("IFCBUILDINGSTOREY", "IfcBuildingStorey"),
    ("IFCCABLECARRIERFITTING", "IfcCableCarrierFitting"),
    ("IFCCABLECARRIERSEGMENT", "IfcCableCarrierSegment"),
    ("IFCCOLUMN", "IfcColumn"),
    ("IFCCOVERING", "IfcCovering"),
    ("IFCCURTAINWALL", "IfcCurtainWall"),
    ("IFCDOOR", "IfcDoor"),
    ("IFCDUCTFITTING", "IfcDuctFitting"),
    ("IFCDUCTSEGMENT", "IfcDuctSegment"),
    ("IFCELECTRICAPPLIANCE", "IfcElectricAppliance"),
    ("IFCFIRESUPPRESSIONTERMINAL", "IfcFireSuppressionTerminal"),
    ("IFCFLOWSEGMENT", "IfcFlowSegment"),
    ("IFCFOOTING", "IfcFooting"),
    ("IFCFURNITURE", "IfcFurniture"),
    ("IFCGEOGRAPHICELEMENT", "IfcGeographicElement"),
    ("IFCGRID", "IfcGrid"),
    ("IFCLIGHTFIXTURE", "IfcLightFixture"),
    ("IFCMEMBER", "IfcMember"),
    ("IFCPIPEFITTING", "IfcPipeFitting"),
    ("IFCPIPESEGMENT", "IfcPipeSegment"),
    ("IFCPLATE", "IfcPlate"),
    ("IFCRAILING", "IfcRailing"),
    ("IFCRAMP", "IfcRamp"),
    ("IFCREINFORCINGBAR", "IfcReinforcingBar"),
    ("IFCROOF", "IfcRoof"),
    ("IFCSANITARYTERMINAL", "IfcSanitaryTerminal"),
    ("IFCSHADINGDEVICE", "IfcShadingDevice"),
    ("IFCSLAB", "IfcSlab"),
    ("IFCSOLARDEVICE", "IfcSolarDevice"),
    ("IFCSPACE", "IfcSpace"),
    ("IFCSTAIR", "IfcStair"),
    ("IFCSTAIRFLIGHT", "IfcStairFlight"),
    ("IFCSYSTEMFURNITUREELEMENT", "IfcSystemFurnitureElement"),
    ("IFCTRANSPORTELEMENT", "IfcTransportElement"),
    ("IFCWALL", "IfcWall"),
    ("IFCWASTETERMINAL", "IfcWasteTerminal"),
    ("IFCWINDOW", "IfcWindow"),
];

// ---------------------------------------------------------------------------
// Sharing helpers.
// ---------------------------------------------------------------------------
/// Insert one row unless the count budget is exhausted.
///
/// A dropped row returns `false`, and the caller leaves every element reference
/// to it `None` — the document never points at a definition that is not there.
pub(crate) fn insert_definition(
    definitions: &mut BimDefinitions,
    counts: &mut SemanticsCounts,
    row: BimDefinition,
) -> bool {
    let id = row.id().to_string();
    if definitions.get(&id).is_some() {
        return true;
    }
    if definitions.len() >= BIM_MAX_DEFINITIONS {
        counts.budget_exceeded += 1;
        return false;
    }
    match definitions.insert(row) {
        Ok(()) => true,
        Err(_) => {
            // A duplicate id is the only refusal `insert` documents; the check
            // above should have caught it. Count it rather than lose the row
            // silently.
            counts.budget_exceeded += 1;
            false
        }
    }
}
/// A non-empty, per-string-budgeted text field (a name, an id, a category).
pub(crate) fn bounded(value: &str, counts: &mut SemanticsCounts) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.len() > BIM_MAX_STRING_BYTES {
        counts.budget_exceeded += 1;
        return None;
    }
    Some(trimmed.to_string())
}
pub(crate) fn bounded_opt(value: Option<&str>, counts: &mut SemanticsCounts) -> Option<String> {
    bounded(value?, counts)
}
