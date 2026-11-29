#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const FONT_NAME: &str = "arial.ttf";
pub(crate) const MISSING_NAME: &str = "absent.ttf";
pub(crate) const FONT_BYTES: &[u8] = b"synthetic-font-bytes";
/// A scratch directory that is removed when the test drops it.
pub(crate) struct Scratch(PathBuf);
impl Scratch {
    pub(crate) fn new(label: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "yacr-resources-{label}-{}-{}",
            std::process::id(),
            // One directory per test name, so parallel tests cannot collide.
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        Self(dir)
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
/// Write one readable "font" into `dir` and return its path.
pub(crate) fn write_font(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, bytes).expect("font file");
    path
}
/// A document with one TEXT entity whose style names `fonts`.
pub(crate) fn font_document(fonts: &[&str]) -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(7));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_style(Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: fonts.iter().map(|font| (*font).to_string()).collect(),
        })
        .expect("style");
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbText".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Text {
                text: "note".into(),
                position: p(0.0, 0.0),
                style: StyleId(0),
                height: 2.5,
                rotation: 0.0,
                font: Some(FONT_NAME.into()),
                h_align: TextAlignH::Left,
                v_align: TextAlignV::Baseline,
                wrap_width: None,
                width_factor: 1.0,
                line_spacing: cad_domain::TextLineSpacing::default(),
                mirrored: false,
            },
            draw_order: 0,
        })
        .expect("text");
    builder.finish().expect("database")
}
/// Install `drawing` as the authoritative document, exactly like a real open.
pub(crate) fn install(core: &HostCore, drawing: cad_db::DrawingDatabase) {
    let revision = drawing.revision();
    let snapshot = drawing
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            revision,
        )
        .expect("snapshot");
    core.controller
        .borrow_mut()
        .install_snapshot(
            &snapshot,
            cad_app::PersistenceState::imported(),
            // No extension: the save funnel's purpose rule then selects the
            // native archive rather than the lossy DXF export.
            Some("plan".into()),
        )
        .expect("install");
}
/// A core whose effective font directory is `fonts_dir` and whose images are
/// resolved from the drawing's own directory only.
pub(crate) fn resources_core(files: Rc<dyn PlatformFiles>, fonts_dir: Option<PathBuf>) -> HostCore {
    let platform = HostPlatform {
        files,
        config_store: Rc::new(FakeConfig),
        surface: Rc::new(FakeSurface),
        resources: Rc::new(UnsupportedResources),
        capabilities: capabilities(false),
    };
    let mut options = options();
    options.fonts_dir = fonts_dir;
    HostCore::new(options, platform, RenderSessionHandle::default()).expect("core")
}
/// A fake archive that captures every snapshot it was asked to encode.
///
/// `saved` mirrors a real store's save → reopen round trip (the next `read`
/// serves the last written snapshot back).
#[derive(Default)]
pub(crate) struct CapturingArchive {
    writes: Mutex<Vec<DocumentSnapshot>>,
    scopes: Mutex<Vec<cad_db::ChangeScope>>,
    saved: Mutex<Option<DocumentSnapshot>>,
}
impl CapturingArchive {
    pub(crate) fn writes(&self) -> Vec<DocumentSnapshot> {
        self.writes.lock().unwrap().clone()
    }

    pub(crate) fn scopes(&self) -> Vec<cad_db::ChangeScope> {
        self.scopes.lock().unwrap().clone()
    }
}
impl DocumentArchive for CapturingArchive {
    fn read(&self, _bytes: &[u8]) -> Result<LoadedArchive, ArchiveError> {
        match self.saved.lock().unwrap().clone() {
            Some(snapshot) => Ok(LoadedArchive {
                manifest: cad_db::ManifestSummary {
                    format: cad_db::FormatVersion {
                        read: 1,
                        write: 1,
                        minor: 0,
                    },
                    document_uuid: "doc-uuid-1".to_string(),
                    open_revision: Revision(0),
                    saved_revision: snapshot.revision,
                    foreign_entries: Vec::new(),
                },
                snapshot,
            }),
            None => Err(ArchiveError::new(
                "ymodel.invalid_document",
                "nothing written",
            )),
        }
    }

    fn write(&self, request: &ArchiveWrite<'_>) -> Result<ArchiveBytes, ArchiveError> {
        self.writes.lock().unwrap().push(request.snapshot.clone());
        self.scopes.lock().unwrap().push(request.dirty.clone());
        *self.saved.lock().unwrap() = Some(request.snapshot.clone());
        // Deterministic for one snapshot: the "bytes" only distinguish revisions.
        Ok(ArchiveBytes {
            bytes: format!("ARCHIVE-{}", request.snapshot.revision.0).into_bytes(),
            saved_revision: request.snapshot.revision,
        })
    }
}
/// A platform with a tiny in-memory disk (the save funnel re-reads an in-place
/// target) and a synchronous save target.
#[derive(Default)]
pub(crate) struct ResourceFiles {
    events: RefCell<Vec<FileEvent>>,
    disk: RefCell<BTreeMap<String, Vec<u8>>>,
    pub(crate) written: RefCell<Vec<(String, Vec<u8>)>>,
    source: RefCell<Option<FileTarget>>,
}
impl PlatformFiles for ResourceFiles {
    fn begin_open(&self) -> CadResult<()> {
        Ok(())
    }
    fn begin_open_target(&self, _target: &FileTarget) -> CadResult<()> {
        Ok(())
    }
    fn begin_save(&self, purpose: SavePurpose, default_name: &str) -> CadResult<()> {
        let target = FileTarget {
            display_name: default_name.to_string(),
            opaque: format!("/tmp/{default_name}"),
        };
        self.events
            .borrow_mut()
            .push(FileEvent::SaveTarget { purpose, target });
        Ok(())
    }
    fn write_atomic(&self, target: &FileTarget, bytes: &[u8]) -> CadResult<()> {
        self.written
            .borrow_mut()
            .push((target.display_name.clone(), bytes.to_vec()));
        self.disk
            .borrow_mut()
            .insert(target.opaque.clone(), bytes.to_vec());
        Ok(())
    }
    fn set_source(&self, target: Option<&FileTarget>) {
        *self.source.borrow_mut() = target.cloned();
    }
    fn read_target(&self, target: &FileTarget) -> Result<Vec<u8>, String> {
        self.disk
            .borrow()
            .get(&target.opaque)
            .cloned()
            .ok_or_else(|| "read-target: not found".to_string())
    }
    fn poll(&self) -> Vec<FileEvent> {
        std::mem::take(&mut *self.events.borrow_mut())
    }
}
/// A recovery store that only needs to accept writes.
#[derive(Default)]
pub(crate) struct QuietPersistence {
    pub(crate) saved: Mutex<Vec<Revision>>,
}
impl Persistence for QuietPersistence {
    fn save_recovery(&self, record: &RecoveryRecord, _bytes: &[u8]) -> CadResult<()> {
        self.saved.lock().unwrap().push(record.revision);
        Ok(())
    }
    fn load_recovery(&self, _key: &RecoveryKey) -> CadResult<Option<RecoverySnapshot>> {
        Ok(None)
    }
    fn recovery_hint(&self, _key: &RecoveryKey) -> Option<String> {
        Some("/tmp/recovery/0123.ymodel".to_string())
    }
    fn discard_recovery(&self, _key: &RecoveryKey) -> CadResult<()> {
        Ok(())
    }
}
/// The core, its archive and its files, with the policy already set to `embed`.
pub(crate) fn saving_core(
    label: &str,
    fonts: &[&str],
    policy: bool,
) -> (HostCore, Arc<CapturingArchive>, Rc<ResourceFiles>, Scratch) {
    let scratch = Scratch::new(label);
    let files = Rc::new(ResourceFiles::default());
    let core = resources_core(files.clone(), Some(scratch.path().to_path_buf()));
    install(&core, font_document(fonts));
    let archive = Arc::new(CapturingArchive::default());
    core.set_document_archive(Some(archive.clone()));
    if policy {
        assert!(
            core.set_embed_resources(true).expect("policy write"),
            "the flag must actually change"
        );
    }
    (core, archive, files, scratch)
}

// ---------------------------------------------------------------------------
// C1 (a): the flag off writes exactly what the document already was.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_document_without_the_flag_collects_nothing_and_does_not_move_the_revision() {
    let (core, archive, _files, _scratch) = saving_core("off", &[FONT_NAME], false);
    // The font exists and *would* resolve; only the policy stops the collection.
    write_font(_scratch.path(), FONT_NAME, FONT_BYTES);
    let before = core
        .controller
        .borrow()
        .snapshot_document()
        .expect("snapshot");
    let revision = before.revision;

    core.request_save().expect("save runs inside the gesture");

    let writes = archive.writes();
    assert_eq!(writes.len(), 1);
    // The durable save stamps persistence metadata (`document_times`) into the
    // header before encoding; that is the save path's clock, not the resource
    // collector. Everything else must be byte-for-byte the pre-save snapshot.
    let mut written = writes[0].clone();
    let expected = before.clone();
    assert!(
        written
            .header
            .variables
            .get("document_times")
            .is_some_and(|value| !value.is_null()),
        "a durable save stamps document_times"
    );
    assert_eq!(
        expected.header.variables.get("document_times"),
        None,
        "the pre-save snapshot stores no instants"
    );
    if let Some(map) = written.header.variables.as_object_mut() {
        map.remove("document_times");
    }
    assert_eq!(
        written, expected,
        "the snapshot the store encodes is byte-for-byte the pre-feature one"
    );
    assert!(writes[0].resources.is_empty(), "no payloads were added");
    assert!(
        writes[0].tables.get(TableKind::Resources).is_none(),
        "no mapping table either (D12)"
    );
    assert!(!writes[0].header.embed_resources);
    assert_eq!(
        core.controller
            .borrow()
            .drawing()
            .expect("drawing")
            .revision(),
        revision,
        "collection did not manufacture an edit"
    );
}
/// (a) A document that opted in but references nothing gets **no** extra text:
/// the ordinary save status is byte-identical to a document that never opted in.
#[test]
pub(crate) fn an_opted_in_document_with_nothing_to_embed_keeps_the_ordinary_save_status() {
    let scratch = Scratch::new("nothing");
    let files = Rc::new(ResourceFiles::default());
    let core = resources_core(files, Some(scratch.path().to_path_buf()));
    // A blank drawing: no font, no image, no external reference.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    install(&core, builder.finish().expect("database"));
    let archive = Arc::new(CapturingArchive::default());
    core.set_document_archive(Some(archive.clone()));
    core.set_embed_resources(true).expect("policy write");

    core.request_save().expect("save");

    let writes = archive.writes();
    assert_eq!(writes.len(), 1);
    assert!(writes[0].resources.is_empty(), "nothing was embedded");
    let status = core.last_status().expect("status");
    let (key, args) = catalog(&status);
    assert_eq!(key, "save.exported_ymodel");
    assert_eq!(
        args.get("path").map(String::as_str),
        Some("plan.ymodel"),
        "the ordinary status line, unchanged"
    );
}

// ---------------------------------------------------------------------------
// C1 (b): one resolvable + one missing resource.
// ---------------------------------------------------------------------------
