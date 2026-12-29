
const LEVEL_PSET: &str = "Level Data";
const ELEVATION: &str = "Elevation";
const NAME: &str = "Name";

fn set_pset_real(element: &mut BimElement, set: &str, name: &str, value: f64) -> CadResult<()> {
    let property = element
        .psets
        .iter_mut()
        .find(|candidate| candidate.name == set)
        .and_then(|candidate| {
            candidate
                .properties
                .iter_mut()
                .find(|property| property.name == name)
        })
        .ok_or_else(|| {
            invalid(
                "leveledit.data_missing",
                format!("the level has no {set}.{name} property"),
            )
        })?;
    property.value = BimValue::Real {
        value,
        ifc_type: None,
        unit: None,
    };
    Ok(())
}

fn set_pset_text(element: &mut BimElement, set: &str, name: &str, value: &str) -> CadResult<()> {
    let property = element
        .psets
        .iter_mut()
        .find(|candidate| candidate.name == set)
        .and_then(|candidate| {
            candidate
                .properties
                .iter_mut()
                .find(|property| property.name == name)
        })
        .ok_or_else(|| {
            invalid(
                "leveledit.data_missing",
                format!("the level has no {set}.{name} property"),
            )
        })?;
    property.value = BimValue::Text(value.to_string());
    Ok(())
}

fn validate_elevation(value: f64) -> CadResult<f64> {
    if !(value.is_finite() && value.abs() <= MAX_ELEMENT_EXTENT) {
        return Err(invalid(
            "leveledit.elevation",
            format!("the elevation must be finite and within ±{MAX_ELEMENT_EXTENT}, got {value}"),
        ));
    }
    Ok(value)
}

/// Every native entity associated with `level_id`, in id order.
///
/// Direct association is the `Level.Id` pset. A door/window created before that
/// pset existed is included when its `Opening Data.Host` names an already
/// associated wall, so a level move does not detach an older opening.
fn associated_elements(
    drawing: &DrawingDatabase,
    level_id: EntityId,
    level_key: &str,
) -> Vec<(EntityId, DbEntity, BimElement)> {
    let mut direct = Vec::new();
    let mut ids = HashSet::new();
    for (id, element) in drawing.bim_elements() {
        if *id == level_id {
            continue;
        }
        if element.pset_text("Level", "Id") == Some(level_key) {
            if let Some(entity) = drawing.entity(*id).cloned() {
                direct.push((*id, entity, element.clone()));
                ids.insert(*id);
            }
        }
    }
    let mut hosted = Vec::new();
    for (id, element) in drawing.bim_elements() {
        if *id == level_id || ids.contains(id) {
            continue;
        }
        if !matches!(element.category.as_deref(), Some("door" | "window")) {
            continue;
        }
        let Some(host) = element.pset_text("Opening Data", "Host") else {
            continue;
        };
        let Ok(host) = host.parse::<u128>() else {
            continue;
        };
        if ids.contains(&EntityId(host)) {
            if let Some(entity) = drawing.entity(*id).cloned() {
                hosted.push((*id, entity, element.clone()));
            }
        }
    }
    direct.extend(hosted);
    direct
}

/// Update psets that store an **absolute** base elevation.
///
/// The `Level.BaseOffset` pset is relative and stays as it was. Door/window
/// `Sill` is relative to the host wall and also stays.
fn update_absolute_z(element: &mut BimElement, delta: f64) -> CadResult<()> {
    match element.category.as_deref() {
        Some("wall") => {
            if let Some(value) = element.pset_real("Dimensions", "BaseOffset") {
                set_pset_real(element, "Dimensions", "BaseOffset", value + delta)?;
            }
        }
        Some("beam") | Some("brace") => {
            for name in ["StartZ", "EndZ"] {
                if let Some(value) = element.pset_real("Identity Data", name) {
                    set_pset_real(element, "Identity Data", name, value + delta)?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

/// The room label created next to a room boundary, if its generated text is
/// still exactly there. The label is a plain TEXT (no BIM row of its own).
fn room_labels(drawing: &DrawingDatabase, element: &BimElement) -> Vec<DbEntity> {
    let (Some(name), Some(area)) = (
        element.pset_text("Room Data", "Name"),
        element.pset_real("Room Data", "Area"),
    ) else {
        return Vec::new();
    };
    let content = format!("{name}\nArea: {area}");
    drawing
        .entities()
        .filter(|entity| {
            entity.space == SpaceId::Model
                && matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text == &content)
        })
        .cloned()
        .collect()
}
