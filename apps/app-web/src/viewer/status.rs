//! Wire JSON projections for the read-only viewer.
//!
//! Target-independent on purpose: the exact shell status, selection rows and
//! font report are unit-tested on the host against a real database, while the
//! wasm layer only supplies presenter facts and session state.

use cad_app::{SelectionProperties, SelectionSet};
use cad_db::DrawingDatabase;
use cad_platform::fonts::{FontLoadReport, TextLocale};
use serde_json::{json, Value};

/// One live document's selection block, projected with every row read-only.
pub fn selection_value(database: Option<&DrawingDatabase>, selection: &SelectionSet) -> Value {
    let properties = match database {
        Some(database) => SelectionProperties::extract(database, selection),
        None => SelectionProperties::default(),
    };
    let mut rows = Vec::with_capacity(properties.rows.len());
    let mut mixed_keys = Vec::new();
    for row in &properties.rows {
        if row.mixed {
            mixed_keys.push(row.key.to_string());
        }
        let mut object = serde_json::Map::new();
        object.insert("key".to_string(), json!(row.key.as_ref()));
        if let Some(label) = &row.label {
            object.insert("label".to_string(), json!(label));
        }
        object.insert("value".to_string(), json!(row.value));
        object.insert("group".to_string(), json!(row.group.key()));
        object.insert("mixed".to_string(), json!(row.mixed));
        // Read-only carrier: no row can be edited even when the underlying
        // geometry would be writable on a native host.
        object.insert("editable".to_string(), json!(false));
        object.insert("kind".to_string(), json!(row.kind.key()));
        object.insert("options".to_string(), json!(row.options));
        rows.push(Value::Object(object));
    }
    let count = properties.count;
    json!({
        "count": count,
        "empty": count == 0,
        "rows": rows,
        "mixedKeys": mixed_keys,
        "text": null,
        "text_multiline": false,
    })
}

/// The `cad_fonts` report of the viewer, including the open drawing's needs so
/// the page can lazily fetch the matching font package.
pub fn fonts_value(
    report: Option<&FontLoadReport>,
    requested: &[String],
    text_needed: bool,
    locale: TextLocale,
) -> Value {
    let report_locale = report.map(|report| report.locale).unwrap_or(locale);
    let faces: Vec<Value> = report
        .map(|report| {
            report
                .faces
                .iter()
                .map(|face| {
                    json!({
                        "key": face.key,
                        "file": face.file,
                        "kind": face.kind,
                        "source": face.source.as_str(),
                        "status": face.status.as_str(),
                        "detail": face.detail,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let locale_missing = report.and_then(|report| {
        report
            .locale_missing
            .as_ref()
            .map(|gap| format!("{} ({})", gap.locale.as_str(), gap.candidates.join(", ")))
    });
    json!({
        "available": true,
        "reason": null,
        "fontsDir": null,
        "catalogEntries": report.map(|report| report.catalog_entries).unwrap_or(0),
        "locale": report_locale.as_str(),
        "defaultFace": report.and_then(|report| report.default_face.clone()),
        "localeMissing": locale_missing,
        "requested": requested,
        "textNeeded": text_needed,
        "faces": faces,
    })
}

/// The minimal in-memory settings snapshot the viewer serves.
pub fn settings_value(theme: &str, format_notice_enabled: bool) -> Value {
    json!({
        "theme": theme,
        "formatNoticeEnabled": format_notice_enabled,
    })
}

/// Everything the shell status needs beyond the pure viewer state.
pub struct StatusFacts<'a> {
    pub document_label: Option<&'a str>,
    pub entity_count: Option<u64>,
    pub error: Option<&'a str>,
    pub can_fit: bool,
    pub backend: Option<&'a str>,
    pub adapter: Option<&'a str>,
    pub camera: Option<([f64; 2], f64)>,
    pub selection: Value,
    pub cursor_world: Option<[f64; 3]>,
    pub import_count: u64,
    pub frame_count: u64,
    pub theme: &'a str,
}

/// The frozen `cad_status` JSON shape consumed by the shared React chrome, with
/// the carrier profile declaring the read-only `dom-canvas` viewer.
pub fn status_value(facts: &StatusFacts<'_>) -> Value {
    let camera = facts
        .camera
        .map(|(center, scale)| json!({ "center": [center[0], center[1]], "scale": scale }));
    json!({
        "documentLabel": facts.document_label,
        "entityCount": facts.entity_count,
        "loading": false,
        "importProgress": null,
        "openProgress": null,
        "sceneLoad": null,
        "documentReady": facts.document_label.is_some(),
        "openSummary": null,
        "error": facts.error,
        "canNew": false,
        "canOpen": false,
        "canSave": false,
        "canPlot": false,
        "canFit": facts.can_fit,
        "backend": facts.backend,
        "adapter": facts.adapter,
        "camera": camera,
        "selection": facts.selection,
        "layouts": [],
        "activeSpace": { "kind": "model" },
        "drawingBom": null,
        "pendingPrompt": null,
        "references": [],
        "blocks": [],
        "groups": [],
        "views": [],
        "sourceSurfaces": [],
        "levels": [],
        "images": [],
        "tool": null,
        "hoverPreview": false,
        "snapEnabled": false,
        "gridEnabled": false,
        "snapGridEnabled": false,
        "snapSpacing": 10.0,
        "orthoEnabled": false,
        "dynMode": 0,
        "dynamicPrompt": false,
        "textScreen": false,
        "traySettings": false,
        "iblEnabled": false,
        "snapKind": null,
        "crosshair": false,
        "cursorWorld": facts.cursor_world,
        "importCount": facts.import_count,
        "frameCount": facts.frame_count,
        "commandLog": [],
        "popup": null,
        "gripDrag": false,
        "performance": null,
        "theme": facts.theme,
        "view": null,
        "navigation": {
            "navbarVisible": true,
            "viewCubeDisplay": 0,
            "viewCubeIn2d": false,
            "viewCubeIn3d": false,
            "orbitSensitivityPercent": 100.0,
            "pinchPanDeadzonePx": 8,
            "pinchZoomDeadzonePx": 8,
            "pinchSwitchChannel": false,
        },
        "hostProfile": {
            "surfaceMode": "dom-canvas",
            "documentOwner": "wasm",
            "palettesAvailable": true,
            "standardViews": [],
            "orbit": false,
            "readOnly": true,
        },
    })
}

/// The read-only command names the viewer publishes to the chrome.
pub const VIEWER_COMMANDS: &[&str] = &["FIT", "ZOOMIN", "ZOOMOUT"];

/// The stable refusal of the local file picker on the read-only viewer.
///
/// A page has no local file chooser. The marker matches the shared
/// `unsupported-runtime: pick_file` so the XREF Attach dialog shows the same
/// refusal it would get from a native carrier without a picker (the viewer
/// feature does not link `cad-ui-core`, so the literal is pinned here).
pub const VIEWER_PICK_FILE_REFUSAL: &str = "unsupported-runtime: pick_file";

#[cfg(test)]
mod tests {
    use super::*;
    use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
    use cad_domain::{
        DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SelectionRef, SemanticGeometry,
        SpaceId,
    };

    fn empty_db() -> DrawingDatabase {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        builder.finish().unwrap()
    }

    #[test]
    fn status_declares_a_read_only_dom_canvas_viewer() {
        let value = status_value(&StatusFacts {
            document_label: None,
            entity_count: None,
            error: None,
            can_fit: false,
            backend: None,
            adapter: None,
            camera: None,
            selection: selection_value(None, &SelectionSet::new()),
            cursor_world: None,
            import_count: 0,
            frame_count: 0,
            theme: "dark",
        });
        assert_eq!(value["hostProfile"]["surfaceMode"], "dom-canvas");
        assert_eq!(value["hostProfile"]["readOnly"], true);
        assert_eq!(value["hostProfile"]["palettesAvailable"], true);
        assert_eq!(value["canNew"], false);
        assert_eq!(value["canSave"], false);
        assert_eq!(value["canPlot"], false);
        assert_eq!(value["selection"]["empty"], true);
        assert_eq!(value["navigation"]["viewCubeDisplay"], 0);
    }

    #[test]
    fn selection_rows_are_projected_read_only() {
        let db = empty_db();
        let value = selection_value(Some(&db), &SelectionSet::new());
        assert_eq!(value["count"], 0);
        assert_eq!(value["rows"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn a_selected_entity_projects_read_only_rows() {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        builder
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(1),
                    type_key: "AcDbLine".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: EntityId(7),
                layer: LayerId(0),
                space: SpaceId::Model,
                geometry: SemanticGeometry::Line {
                    start: Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    end: Point3 {
                        x: 2.0,
                        y: 0.0,
                        z: 0.0,
                    },
                },
                draw_order: 0,
            })
            .unwrap();
        let db = builder.finish().unwrap();
        let selection = SelectionSet::from_refs([SelectionRef {
            document: cad_domain::DocumentId(1),
            entity: EntityId(7),
            instance: Default::default(),
            sub_element: None,
        }]);
        let value = selection_value(Some(&db), &selection);
        assert_eq!(value["count"], 1);
        assert_eq!(value["empty"], false);
        assert_eq!(value["text"], serde_json::Value::Null);
        assert_eq!(value["text_multiline"], false);
        let rows = value["rows"].as_array().unwrap();
        assert!(rows.iter().all(|row| row["editable"] == false));
        assert!(rows
            .iter()
            .any(|row| row["key"] == "length" && row["value"] == "2.000000"));
    }

    #[test]
    fn the_viewer_command_vocabulary_is_navigation_only() {
        assert_eq!(VIEWER_COMMANDS, &["FIT", "ZOOMIN", "ZOOMOUT"]);
        assert!(!VIEWER_COMMANDS.contains(&"LINE"));
        assert!(!VIEWER_COMMANDS.contains(&"ERASE"));
        // The local file picker is refused by the shared marker, not by the
        // generic "no such wire command" sentence: the XREF Attach chrome keys on
        // the prefix and must tell "cannot pick here" from a transport bug.
        assert_eq!(VIEWER_PICK_FILE_REFUSAL, "unsupported-runtime: pick_file");
        assert!(VIEWER_PICK_FILE_REFUSAL.starts_with("unsupported-runtime: "));
    }
}
