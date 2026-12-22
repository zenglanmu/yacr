//! `SETVAR XREFOVERRIDE` drives the xref attach/reload merge.
//!
//! The drawing-saved `XREFOVERRIDE` value is read from the live session by
//! `-XREF ATTACH` and `-XREF RELOAD`: with `1`, entities merged from the
//! referenced drawing get their colour, linetype, lineweight and transparency
//! treated as ByLayer; with `0` their explicit properties are kept. Host
//! entities, xref layer rows and the one-undo-step contract are unchanged.
//! Open-time import cannot read a source drawing's saved `XREFOVERRIDE` yet
//! (the connector header reader does not expose it), so this test covers the
//! runtime path that consumes the session value.

use super::*;
use crate::{LayerSettingsWrite, XrefAttachSpec, XrefRuntimeAction, XrefRuntimeCommand};
use cad_db::{
    DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, EntityColor, EntityLineType,
    EntityLineWeight, EntityRenderAttributes, EntityTransparency, Layer, LinetypePattern,
    XrefPathType,
};
use cad_resources::{XrefFileSource, XrefSourceError};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const XREF_DIR: &str = "/drawings";
const EXPLICIT_SCALE: f64 = 2.5;

/// Minimal AC1015 referenced drawing: one model-space LINE on layer 0 with
/// explicit colour, linetype, lineweight, transparency and linetype scale.
fn referenced_explicit_dxf() -> String {
    "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
     0\nSECTION\n2\nTABLES\n0\nENDSEC\n\
     0\nSECTION\n2\nBLOCKS\n0\nENDSEC\n\
     0\nSECTION\n2\nENTITIES\n\
     0\nLINE\n5\n20\n100\nAcDbEntity\n8\n0\n62\n1\n6\nContinuous\n370\n50\n440\n33554559\n48\n2.5\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n1.0\n21\n0.0\n31\n0.0\n\
     0\nENDSEC\n0\nEOF\n"
        .to_string()
}

struct MemorySource {
    files: HashMap<PathBuf, Arc<[u8]>>,
}

impl MemorySource {
    fn new(files: &[(&str, String)]) -> Self {
        let mut map = HashMap::new();
        for (name, text) in files {
            map.insert(
                Path::new(XREF_DIR).join(*name),
                Arc::from(text.as_bytes().to_vec().into_boxed_slice()),
            );
        }
        Self { files: map }
    }
}

impl XrefFileSource for MemorySource {
    fn read(&self, path: &Path) -> Result<Option<Arc<[u8]>>, XrefSourceError> {
        self.files.get(path).cloned().map(Some).ok_or_else(|| {
            XrefSourceError::Missing(format!("missing in-memory xref: {}", path.display()))
        })
    }
}

fn options(files: &[(&str, String)]) -> Option<Arc<crate::host::XrefOptions>> {
    let source = Arc::new(MemorySource::new(files));
    Some(Arc::new(crate::host::XrefOptions::new(
        source as Arc<dyn XrefFileSource>,
        XREF_DIR,
    )))
}

fn db_of(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn set_xref_override(app: &mut Application, session: &mut SessionState, enabled: bool) {
    app.execute(
        session,
        command(
            CommandId::SetVar,
            CommandPayload::LayerSettings(LayerSettingsWrite::XrefOverride(enabled)),
        ),
    )
    .expect("SETVAR XREFOVERRIDE");
    assert_eq!(session.xrefoverride(), enabled);
}

fn attach(
    app: &mut Application,
    session: &mut SessionState,
    files: &[(&str, String)],
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefRuntime(XrefRuntimeCommand {
                action: XrefRuntimeAction::Attach(XrefAttachSpec {
                    name: "REF".into(),
                    raw_path: "ref.dxf".into(),
                    overlay: false,
                    scale: [1.0, 1.0, 1.0],
                    rotation_degrees: 0.0,
                    insertion: [0.0, 0.0, 0.0],
                    path_type: Some(XrefPathType::Full),
                }),
                options: options(files),
                host_path: None,
                default_path_type: XrefPathType::Full,
            }),
        ),
    )
}

fn reload(
    app: &mut Application,
    session: &mut SessionState,
    files: &[(&str, String)],
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefRuntime(XrefRuntimeCommand {
                action: XrefRuntimeAction::Reload {
                    names: vec!["REF".into()],
                },
                options: options(files),
                host_path: None,
                default_path_type: XrefPathType::Full,
            }),
        ),
    )
}

fn host_explicit_attributes() -> EntityRenderAttributes {
    EntityRenderAttributes {
        transparency: EntityTransparency::Explicit(0.25),
        color: EntityColor::Explicit([1, 2, 3]),
        lineweight: EntityLineWeight::Explicit(0.9),
        linetype: EntityLineType::Explicit {
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            scale: 4.0,
        },
        linetype_scale: 4.0,
        ..Default::default()
    }
}

/// Host with layer 0 and one explicit model-space line (entity id 1).
fn host_with_explicit_line() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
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
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Line {
                start: Point3 {
                    x: 0.0,
                    y: 9.0,
                    z: 0.0,
                },
                end: Point3 {
                    x: 1.0,
                    y: 9.0,
                    z: 0.0,
                },
            },
            draw_order: 0,
        })
        .unwrap();
    builder
        .set_entity_render_attributes(EntityId(1), host_explicit_attributes())
        .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(builder.finish().expect("valid fixture"));
    (app, session)
}

fn member_line_id(db: &DrawingDatabase) -> EntityId {
    db.entities()
        .find(|entity| {
            matches!(entity.space, SpaceId::Block(_))
                && matches!(&entity.geometry, SemanticGeometry::Line { .. })
        })
        .map(|entity| entity.id)
        .expect("merged xref member line")
}

fn assert_by_layer(attributes: &EntityRenderAttributes) {
    assert_eq!(attributes.color, EntityColor::ByLayer);
    assert_eq!(attributes.linetype, EntityLineType::ByLayer);
    assert_eq!(attributes.lineweight, EntityLineWeight::ByLayer);
    assert_eq!(attributes.transparency, EntityTransparency::ByLayer);
}

fn assert_explicit(attributes: &EntityRenderAttributes) {
    assert_eq!(attributes.color, EntityColor::Explicit([255, 0, 0]));
    assert!(attributes.linetype.is_explicit());
    assert!(matches!(
        &attributes.lineweight,
        EntityLineWeight::Explicit(_)
    ));
    assert!(matches!(
        &attributes.transparency,
        EntityTransparency::Explicit(_)
    ));
}

#[test]
fn attach_and_reload_read_the_session_xrefoverride_value() {
    let (mut app, mut session) = host_with_explicit_line();
    let files = [("ref.dxf", referenced_explicit_dxf())];
    let host_before = db_of(&app).entity_render_attributes(EntityId(1));
    assert!(!session.xrefoverride(), "XREFOVERRIDE defaults to 0");

    // SETVAR XREFOVERRIDE 1, then ATTACH: the merged member is ByLayer.
    set_xref_override(&mut app, &mut session, true);
    let undo_before = undo_depth(&app);
    attach(&mut app, &mut session, &files).expect("attach with XREFOVERRIDE=1");
    assert_eq!(
        undo_depth(&app),
        undo_before + 1,
        "attach stays one undo step"
    );
    {
        let db = db_of(&app);
        let attributes = db.entity_render_attributes(member_line_id(db));
        assert_by_layer(&attributes);
        assert_eq!(attributes.linetype_scale, EXPLICIT_SCALE);
        assert_eq!(
            db.entity_render_attributes(EntityId(1)),
            host_before,
            "the host line is not an xref member"
        );
    }

    // SETVAR XREFOVERRIDE 0, then RELOAD: explicit properties return.
    set_xref_override(&mut app, &mut session, false);
    let undo_before = undo_depth(&app);
    reload(&mut app, &mut session, &files).expect("reload with XREFOVERRIDE=0");
    assert_eq!(
        undo_depth(&app),
        undo_before + 1,
        "reload stays one undo step"
    );
    {
        let db = db_of(&app);
        let attributes = db.entity_render_attributes(member_line_id(db));
        assert_explicit(&attributes);
        assert_eq!(attributes.linetype_scale, EXPLICIT_SCALE);
        assert_eq!(db.entity_render_attributes(EntityId(1)), host_before);
    }

    // SETVAR XREFOVERRIDE 1, then RELOAD: the merged member is ByLayer again.
    set_xref_override(&mut app, &mut session, true);
    let undo_before = undo_depth(&app);
    reload(&mut app, &mut session, &files).expect("reload with XREFOVERRIDE=1");
    assert_eq!(undo_depth(&app), undo_before + 1);
    let db = db_of(&app);
    let attributes = db.entity_render_attributes(member_line_id(db));
    assert_by_layer(&attributes);
    assert_eq!(attributes.linetype_scale, EXPLICIT_SCALE);
    assert_eq!(db.entity_render_attributes(EntityId(1)), host_before);
}
