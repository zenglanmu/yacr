//! `COPYMONITOR` and `COORDINATIONREVIEW`: BIM change monitoring for copies.
//!
//! `COPYMONITOR <dx> <dy> <dz>` (Work-only) copies 1..=16 selected whole BIM
//! elements by a pure translation and records a `Monitor Data` property set on
//! every copy. The pset points back at the selected source entity and stores a
//! fingerprint of that source at copy time. `COORDINATIONREVIEW` (read-only,
//! also callable from the Viewer) scans every BIM row carrying a `Monitor Data`
//! pset and reports sources that are gone (`coordinationreview.source_missing`)
//! or whose current fingerprint differs from the stored one
//! (`coordinationreview.changed`).
//!
//! # Selection and offsets
//!
//! The selection is the session selection. It must name 1..=16 whole top-level
//! entities of the command document: a `SelectionRef` with a non-empty
//! `instance` path or a `sub_element` is refused, as is a foreign document or
//! an entity without a BIM row (`drawing.bim_element(id)`). Duplicate refs
//! collapse to one entity and sources are processed in **ascending `EntityId`
//! order**, so new entity ids and monitor ids are deterministic. Every refusal
//! is the stable `copymonitor.selection` marker.
//!
//! The offset components must be finite with `|dx|, |dy|, |dz| <= 1_000_000`;
//! any other value (including NaN and infinity) is `copymonitor.offset`. A
//! payload that is not `ArchCommand::CopyMonitor` is `copymonitor.payload`.
//!
//! # Copied entity
//!
//! Each copy gets a fresh `EntityId`. Its geometry is the exact
//! `cad_db::transform_geometry(&source.geometry, &Transform3::translation(offset))`
//! image; `layer`, `space`, `type_key` and `draw_order` (the display order) are
//! kept from the source and `source_handle` is cleared. Supported geometry is
//! therefore exactly what the shared translation supports for MOVE/COPY:
//! `Line`, `Polyline` (LWPOLYLINE/POLYLINE), `Circle`, `Arc`, `Ellipse`,
//! `Spline`, `Point`, `Mesh`, `Body3d`, `Insert` (a whole block reference),
//! `Text` (TEXT and MTEXT both live in `SemanticGeometry::Text`),
//! `AttributeDefinition`, `Image`, `PointCloud`, `Mask`, `Dimension`, `Hatch`,
//! `MultiLeader` and `Table`. `Shape`, `Opaque` and `Compound` cannot be
//! translated: if any selected source is one of those (or its translation
//! overflows), the whole command refuses with `copymonitor.unsupported` and
//! writes nothing — no partial copy is ever staged.
//!
//! Per-entity render-attribute overrides (colour/linetype/lineweight/
//! transparency, stored beside the entity row in `cad-db`) are **not** copied:
//! the combined entity + BIM write path (`apply_entity_changes_with_bim`) has
//! no display-state lane, so a copy resolves its style from its layer. The
//! entity row's own fields above are preserved.
//!
//! # Copied BIM row and `Monitor Data`
//!
//! The copy's `BimElement` is a clone of the source row (category, source
//! provenance, level/type/material references and every other pset are kept
//! verbatim), with two deterministic edits:
//!
//! * the copy's name is the source name trimmed, stripped of control
//!   characters, truncated to 52 characters, trailing whitespace removed, and
//!   followed by `" (Monitored)"` (total at most 64 characters, the
//!   architecture name budget). A source with no usable name keeps `None`;
//! * every existing `Monitor Data` pset is dropped and one fresh
//!   `Monitor Data` pset is appended. Its properties are all `BimValue::Text`:
//!   `SourceEntityId` (decimal entity id), `SourceName`, `SourceCategory`,
//!   `SourceFingerprint` and `MonitorId`
//!   (`monitor:<source id>:<new id>`).
//!
//! The source of a copy is always **the selected entity itself**, even when
//! that entity already carries `Monitor Data` (copying a monitored copy). The
//! record therefore forms a chain (copy of a copy points at its immediate
//! predecessor), and the predecessor's own monitor pset is replaced rather
//! than duplicated. `SourceName`/`SourceCategory` store the source's declared
//! values (the source name before any `(Monitored)` suffix is added).
//!
//! The whole copy is one entity+BIM write: one database revision, one
//! transaction and one undo step. Undo/redo removes/restores both the entity
//! row and its BIM row. The success diagnostic is `copymonitor.applied` with
//! the copy count, the offset and every `source -> new` id pair;
//! `outcome.objects` lists the new ids in ascending-source order.
//!
//! # Fingerprint
//!
//! `SourceFingerprint` is the 64-bit FNV-1a hash, rendered as 16 lowercase
//! hexadecimal characters, of the UTF-8 bytes of
//! `format!("{:?}|{:?}", source_entity.geometry, source_bim_element)`: the
//! source entity's `SemanticGeometry` and the complete source `BimElement`
//! (category, name, provenance, references and all inline psets) in Rust
//! `Debug` form. It is deterministic for unchanged data and changes when the
//! source geometry or any pset/property changes. It is an integrity hint, not
//! a cryptographic signature. Because the complete source `BimElement` is the
//! input, a monitored copy used as a source contributes its own `Monitor Data`
//! pset to the hash.
//!
//! # `COORDINATIONREVIEW`
//!
//! The payload must be the unit payload
//! `CommandPayload::Architecture(ArchCommand::CoordinationReview)` that the
//! session supplies for the bare command; any other payload (including
//! `CommandPayload::None`) is `coordinationreview.payload`.
//!
//! The command only reads the open document. It visits every BIM row in
//! ascending monitored entity id order, skips rows without a `Monitor Data`
//! pset, parses `SourceEntityId` and `SourceFingerprint`, and checks the source:
//!
//! * the source entity is missing **or** has no BIM row →
//!   `coordinationreview.source_missing`;
//! * both exist and the recomputed fingerprint differs from the stored one →
//!   `coordinationreview.changed`;
//! * the monitor record itself is unusable (missing/non-text/unparseable
//!   `SourceEntityId`, or missing/non-text `SourceFingerprint`) →
//!   `coordinationreview.invalid`.
//!
//! Each problem diagnostic's `object` is the monitored entity's id and its
//! message names the monitored element id, its display name and the source id.
//! Diagnostics are emitted in monitored-id order. A clean scan (including a
//! document with no monitored elements) returns success with **no**
//! diagnostics, `objects: []` and `changes: None`; nothing is written, the
//! revision/undo stack/selection/entities stay untouched, and no `Monitor
//! Data` marker is cleared or modified.

use super::*;

use cad_db::{BimElement, BimPatch, BimProperty, BimPropertySet, BimValue, DbEntity};
use cad_domain::{DocumentId, EntityId, ObjectId, Point3, Revision, Transform3};
use cad_history::{drawing_patch, DrawingUndoRecord};

const MONITOR_PSET: &str = "Monitor Data";
const SOURCE_ENTITY_ID: &str = "SourceEntityId";
const SOURCE_NAME: &str = "SourceName";
const SOURCE_CATEGORY: &str = "SourceCategory";
const SOURCE_FINGERPRINT: &str = "SourceFingerprint";
const MONITOR_ID: &str = "MonitorId";
/// Largest accepted selection for `COPYMONITOR`.
const MAX_MONITOR_SELECTION: usize = 16;
/// Largest accepted absolute offset component.
const MAX_MONITOR_OFFSET: f64 = 1_000_000.0;
/// Longest copied element name in characters (the architecture name budget).
const MAX_MONITOR_NAME_CHARS: usize = 64;
const MONITORED_SUFFIX: &str = " (Monitored)";

/// 64-bit FNV-1a of the source entity geometry and the complete BIM element.
fn monitor_fingerprint(entity: &DbEntity, element: &BimElement) -> String {
    let input = format!("{:?}|{:?}", entity.geometry, element);
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in input.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn monitor_property(name: &str, value: impl Into<String>) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Text(value.into()),
    }
}

/// The `Monitor Data` pset written on a copy: source identity at copy time.
fn monitor_data_pset(
    source: EntityId,
    source_element: &BimElement,
    fingerprint: &str,
    copy: EntityId,
) -> BimPropertySet {
    BimPropertySet {
        name: MONITOR_PSET.to_string(),
        properties: vec![
            monitor_property(SOURCE_ENTITY_ID, source.0.to_string()),
            monitor_property(SOURCE_NAME, source_element.name.clone().unwrap_or_default()),
            monitor_property(
                SOURCE_CATEGORY,
                source_element.category.clone().unwrap_or_default(),
            ),
            monitor_property(SOURCE_FINGERPRINT, fingerprint.to_string()),
            monitor_property(MONITOR_ID, format!("monitor:{}:{}", source.0, copy.0)),
        ],
    }
}

/// `"<source name> (Monitored)"`, limited to 64 characters and free of
/// control characters. `None` when the source has no usable name.
fn monitored_name(source: Option<&str>) -> Option<String> {
    let raw = source?.trim();
    if raw.is_empty() {
        return None;
    }
    let suffix_chars = MONITORED_SUFFIX.chars().count();
    let max_prefix = MAX_MONITOR_NAME_CHARS.saturating_sub(suffix_chars);
    let mut prefix: String = raw
        .chars()
        .filter(|ch| !ch.is_control())
        .take(max_prefix)
        .collect();
    while prefix.chars().last().is_some_and(char::is_whitespace) {
        prefix.pop();
    }
    if prefix.is_empty() {
        return None;
    }
    Some(format!("{prefix}{MONITORED_SUFFIX}"))
}

/// Validate the selection and return the sources in ascending entity id order.
fn monitor_sources(
    drawing: &cad_db::DrawingDatabase,
    session: &SessionState,
    document: DocumentId,
) -> CadResult<Vec<(EntityId, DbEntity, BimElement)>> {
    let refs = session.selection.refs();
    if refs.is_empty() || refs.len() > MAX_MONITOR_SELECTION {
        return Err(invalid(
            "copymonitor.selection",
            format!(
                "select 1..={MAX_MONITOR_SELECTION} whole BIM elements; {} row(s) are selected",
                refs.len()
            ),
        ));
    }
    let mut ids = std::collections::BTreeSet::new();
    for reference in refs {
        if reference.document != document {
            return Err(invalid(
                "copymonitor.selection",
                format!(
                    "selected entity {} belongs to document {} rather than the command document {}",
                    reference.entity.0, reference.document.0, document.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "copymonitor.selection",
                format!(
                    "selected entity {} is a block-member instance or a sub-element; COPYMONITOR copies whole top-level entities",
                    reference.entity.0
                ),
            ));
        }
        ids.insert(reference.entity);
    }
    let mut sources = Vec::with_capacity(ids.len());
    for id in ids {
        let entity = drawing.entity(id).cloned().ok_or_else(|| {
            invalid(
                "copymonitor.selection",
                format!("entity {} does not exist", id.0),
            )
        })?;
        let element = drawing.bim_element(id).cloned().ok_or_else(|| {
            invalid(
                "copymonitor.selection",
                format!("entity {} carries no BIM identity", id.0),
            )
        })?;
        sources.push((id, entity, element));
    }
    Ok(sources)
}

/// Validate the translation offset and return it as a point.
fn monitor_offset(dx: f64, dy: f64, dz: f64) -> CadResult<Point3> {
    for (axis, value) in [("dx", dx), ("dy", dy), ("dz", dz)] {
        if !(value.is_finite() && value.abs() <= MAX_MONITOR_OFFSET) {
            return Err(invalid(
                "copymonitor.offset",
                format!(
                    "the {axis} offset must be finite with |{axis}| <= {MAX_MONITOR_OFFSET}, got {value}"
                ),
            ));
        }
    }
    Ok(Point3 {
        x: dx,
        y: dy,
        z: dz,
    })
}

/// Read one `Monitor Data` text property from a pset.
fn monitor_text<'a>(set: &'a BimPropertySet, name: &str) -> Option<&'a str> {
    set.properties
        .iter()
        .find(|property| property.name == name)
        .and_then(|property| match &property.value {
            BimValue::Text(text) => Some(text.as_str()),
            _ => None,
        })
}

impl Application {
    /// `COPYMONITOR <dx> <dy> <dz>`: copy 1..=16 selected whole BIM elements.
    pub(crate) fn build_copy_monitor(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (dx, dy, dz) = match &command.payload {
            CommandPayload::Architecture(ArchCommand::CopyMonitor(input)) => {
                (input.dx, input.dy, input.dz)
            }
            _ => {
                return Err(invalid(
                    "copymonitor.payload",
                    "COPYMONITOR takes <dx> <dy> <dz>",
                ))
            }
        };
        let offset = monitor_offset(dx, dy, dz)?;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let sources = monitor_sources(&drawing, session, document_id)?;
        let translation = Transform3::translation(offset);
        let mut transformed = Vec::with_capacity(sources.len());
        for (source_id, entity, _) in &sources {
            let geometry =
                cad_db::transform_geometry(&entity.geometry, &translation).map_err(|error| {
                    CadError::Unsupported(format!(
                        "copymonitor.unsupported: source entity {} ({}) cannot be translated: {error}",
                        source_id.0,
                        crate::app_drawing::class_name(&entity.geometry)
                    ))
                })?;
            transformed.push(geometry);
        }

        let mut candidate = drawing;
        let mut copies: Vec<(EntityId, DbEntity, BimElement)> = Vec::with_capacity(sources.len());
        for ((source_id, source_entity, source_element), geometry) in
            sources.iter().zip(transformed.into_iter())
        {
            let new_id = candidate.allocate_entity_id();
            let copy_entity = DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(new_id.0),
                    type_key: source_entity.object.type_key.clone(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: new_id,
                layer: source_entity.layer,
                space: source_entity.space.clone(),
                geometry,
                draw_order: source_entity.draw_order,
            };
            let fingerprint = monitor_fingerprint(source_entity, source_element);
            let mut copy_element = source_element.clone();
            copy_element.name = monitored_name(copy_element.name.as_deref());
            copy_element.psets.retain(|set| set.name != MONITOR_PSET);
            copy_element.psets.push(monitor_data_pset(
                *source_id,
                source_element,
                &fingerprint,
                new_id,
            ));
            copies.push((new_id, copy_entity, copy_element));
        }

        let transaction = crate::app_drawing::next_transaction_id();
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = copies
            .iter()
            .map(|(id, entity, _)| (*id, Some(entity.clone())))
            .collect();
        let bim_changes: Vec<(EntityId, Option<BimElement>)> = copies
            .iter()
            .map(|(id, _, element)| (*id, Some(element.clone())))
            .collect();
        let change_set = candidate.apply_entity_changes_with_bim(
            "COPYMONITOR",
            transaction,
            entity_changes,
            &bim_changes,
        )?;

        let patches: Vec<cad_history::DrawingPatch> = copies
            .iter()
            .map(|(id, entity, _)| drawing_patch(*id, None, Some(entity.clone())))
            .collect();
        let bim_patches: Vec<BimPatch> = copies
            .iter()
            .map(|(id, _, element)| BimPatch {
                id: *id,
                before: None,
                after: Some(element.clone()),
            })
            .collect();
        let objects: Vec<ObjectId> = copies.iter().map(|(id, _, _)| ObjectId(id.0)).collect();
        let pairs: Vec<String> = sources
            .iter()
            .zip(copies.iter())
            .map(|((source_id, _, _), (new_id, _, _))| format!("{} -> {}", source_id.0, new_id.0))
            .collect();
        let message = format!(
            "COPYMONITOR: copied {} element(s) by ({dx}, {dy}, {dz}); {}",
            copies.len(),
            pairs.join(", ")
        );
        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "COPYMONITOR".to_string(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
            bim_patches,
        )?;

        let first_object = objects.first().copied();
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: first_object,
                code: "copymonitor.applied".into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `COORDINATIONREVIEW`: read-only report of monitored element drift.
    pub(crate) fn coordination_review(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(
            command.payload,
            CommandPayload::Architecture(ArchCommand::CoordinationReview)
        ) {
            return Err(invalid(
                "coordinationreview.payload",
                "COORDINATIONREVIEW is a bare read-only command and takes no payload",
            ));
        }
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let drawing = &document.drawing;
        let mut diagnostics = Vec::new();
        for (monitored_id, element) in drawing.bim_elements() {
            let Some(monitor) = element.psets.iter().find(|set| set.name == MONITOR_PSET) else {
                continue;
            };
            let monitored_name = element
                .name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or("unnamed");
            let monitor_label = monitor_text(monitor, MONITOR_ID).unwrap_or("unknown");
            let source_raw = monitor_text(monitor, SOURCE_ENTITY_ID);
            let stored = monitor_text(monitor, SOURCE_FINGERPRINT);
            let (Some(source_raw), Some(stored)) = (source_raw, stored) else {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(monitored_id.0)),
                    code: "coordinationreview.invalid".into(),
                    message: format!(
                        "COORDINATIONREVIEW: monitored element {} `{}` (monitor `{}`) has an incomplete Monitor Data pset (source id {}, fingerprint {})",
                        monitored_id.0,
                        monitored_name,
                        monitor_label,
                        source_raw.unwrap_or("missing"),
                        if stored.is_some() { "present" } else { "missing" }
                    ),
                });
                continue;
            };
            let Ok(source_number) = source_raw.parse::<u128>() else {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(monitored_id.0)),
                    code: "coordinationreview.invalid".into(),
                    message: format!(
                        "COORDINATIONREVIEW: monitored element {} `{}` (monitor `{}`) has a non-decimal SourceEntityId {source_raw:?}",
                        monitored_id.0, monitored_name, monitor_label
                    ),
                });
                continue;
            };
            let source_id = EntityId(source_number);
            let (Some(source_entity), Some(source_element)) =
                (drawing.entity(source_id), drawing.bim_element(source_id))
            else {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(monitored_id.0)),
                    code: "coordinationreview.source_missing".into(),
                    message: format!(
                        "COORDINATIONREVIEW: monitored element {} `{}` (monitor `{}`) tracks source entity {}, which is missing or has no BIM identity",
                        monitored_id.0, monitored_name, monitor_label, source_id.0
                    ),
                });
                continue;
            };
            let actual = monitor_fingerprint(source_entity, source_element);
            if actual.as_str() != stored {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(monitored_id.0)),
                    code: "coordinationreview.changed".into(),
                    message: format!(
                        "COORDINATIONREVIEW: monitored element {} `{}` (monitor `{}`) tracks source entity {}; the source changed (stored fingerprint {}, current {})",
                        monitored_id.0, monitored_name, monitor_label, source_id.0, stored, actual
                    ),
                });
            }
        }
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
