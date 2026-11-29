#![allow(unused_imports, unused_macros)]
use super::*;

/// The committed synthetic IFC4 fixture (two storeys, two walls, a type, a
/// `Pset_WallCommon` with bool/identifier/complex values and a material).
pub(crate) const IFC_FIXTURE: &str = "synthetic-wall-semantics.ifc";
/// Wall A's `GlobalId` in the fixture; its BIM block is the representative row.
pub(crate) const WALL_A_GLOBAL_ID: &str = "2O2Fr$t4X7Zf8NOew3FLSJ";
pub(crate) const YMODEL_PATH: &str = "/tmp/bim-model.ymodel";
/// One element's BIM state captured on one side of a save/reopen round trip.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DocumentBim {
    elements: BTreeMap<EntityId, BimElement>,
    definitions: BimDefinitions,
    /// The logical component of every element, captured through `bim_key` so the
    /// round trip also proves the grouping key is unchanged.
    keys: Vec<(EntityId, BimKey)>,
}
/// Capture a database's whole BIM state through the read-only accessors.
pub(crate) fn snapshot_bim(drawing: &DrawingDatabase) -> DocumentBim {
    DocumentBim {
        elements: drawing.bim_elements().clone(),
        definitions: drawing.bim_definitions().clone(),
        keys: drawing
            .bim_elements()
            .keys()
            .map(|id| {
                (
                    *id,
                    drawing
                        .bim_key(*id)
                        .expect("a BIM element always has a logical-component key"),
                )
            })
            .collect(),
    }
}
pub(crate) fn count_kind(definitions: &BimDefinitions, kind: BimDefinitionKind) -> usize {
    definitions.iter().filter(|row| row.kind() == kind).count()
}
/// A fake carrier archive: one captured snapshot per `write`, served back on the
/// next `read`.
#[derive(Default)]
pub(crate) struct BimArchive {
    writes: Mutex<Vec<DocumentSnapshot>>,
    minors: Mutex<Vec<u32>>,
    saved: Mutex<Option<(DocumentSnapshot, u32)>>,
}
impl BimArchive {
    pub(crate) fn writes(&self) -> Vec<DocumentSnapshot> {
        self.writes.lock().unwrap().clone()
    }

    fn minors(&self) -> Vec<u32> {
        self.minors.lock().unwrap().clone()
    }
}
impl DocumentArchive for BimArchive {
    fn read(&self, _bytes: &[u8]) -> Result<LoadedArchive, ArchiveError> {
        match self.saved.lock().unwrap().clone() {
            Some((snapshot, minor)) => Ok(LoadedArchive {
                manifest: manifest(snapshot.revision, minor),
                snapshot,
            }),
            None => Err(ArchiveError::new(
                cad_domain::ymodel::markers::INVALID_DOCUMENT,
                "nothing was written before this read",
            )),
        }
    }

    fn write(&self, request: &ArchiveWrite<'_>) -> Result<ArchiveBytes, ArchiveError> {
        // The carrier's per-document minor decision, from the snapshot alone.
        let minor = stand_in_document_minor(request.snapshot);
        self.writes.lock().unwrap().push(request.snapshot.clone());
        self.minors.lock().unwrap().push(minor);
        *self.saved.lock().unwrap() = Some((request.snapshot.clone(), minor));
        Ok(ArchiveBytes {
            bytes: format!("BIM-YMODEL-REV-{}", request.snapshot.revision.0).into_bytes(),
            saved_revision: request.snapshot.revision,
        })
    }
}
/// The `manifest.format.minor` the carrier store stamps, projected from the
/// snapshot with the documented three tiers (ADR-0037 D13, ADR-0040 D12,
/// ADR-0042 D6).
///
/// `cad-host` cannot link `cad-store-zip` (architecture boundary), so this mirrors
/// `cad-store-zip::minor::document_minor` over the public snapshot state. It is
/// derived **from what the host handed the archive**: if a save drops the `bim`
/// blocks or the definition table, this projection drops to 4/5 and the test
/// fails, which is the regression the contract is about.
pub(crate) fn stand_in_document_minor(snapshot: &DocumentSnapshot) -> u32 {
    if snapshot.has_named_views() {
        return FORMAT_MINOR;
    }
    const FORMAT_MINOR_RELATIONS: u32 = 11;
    if snapshot.has_relations() {
        return FORMAT_MINOR_RELATIONS;
    }
    // The 2D-constraint / group tiers (16/17) are not produced by this host and
    // the relations tier keeps its own literal above.
    const FORMAT_MINOR_FEATURES: u32 = 10;
    if snapshot.has_features() {
        return FORMAT_MINOR_FEATURES;
    }
    const FORMAT_MINOR_EXPRESSIONS: u32 = 9;
    if snapshot.has_p1_params() || snapshot.has_configurations() {
        return FORMAT_MINOR_EXPRESSIONS;
    }
    const FORMAT_MINOR_PARAMS: u32 = 8;
    if snapshot.has_params() {
        return FORMAT_MINOR_PARAMS;
    }
    // The BIM tier is one below the parameter tier this build writes; keeping
    // the literal here would make the stand-in disagree with `minor.rs`.
    const FORMAT_MINOR_BIM: u32 = 7;
    if snapshot.has_bim() {
        return FORMAT_MINOR_BIM;
    }
    const FORMAT_MINOR_PLAIN: u32 = 4;
    const FORMAT_MINOR_RESOURCES: u32 = 5;
    let has_resource_table = snapshot.tables.get(cad_db::TableKind::Resources).is_some();
    if snapshot.header.embed_resources || !snapshot.resources.is_empty() || has_resource_table {
        return FORMAT_MINOR_RESOURCES;
    }
    FORMAT_MINOR_PLAIN
}
pub(crate) fn manifest(saved_revision: Revision, minor: u32) -> ManifestSummary {
    ManifestSummary {
        format: FormatVersion {
            read: 1,
            write: 1,
            minor,
        },
        document_uuid: "doc-uuid-bim".to_string(),
        open_revision: Revision(0),
        saved_revision,
        foreign_entries: Vec::new(),
    }
}
/// A platform with a tiny in-memory disk (an in-place save re-reads its target to
/// detect an external modification) and a synchronous save target.
#[derive(Default)]
pub(crate) struct BimFiles {
    events: RefCell<Vec<FileEvent>>,
    disk: RefCell<BTreeMap<String, Vec<u8>>>,
    written: RefCell<Vec<(String, Vec<u8>)>>,
    source: RefCell<Option<FileTarget>>,
}
impl PlatformFiles for BimFiles {
    fn begin_open(&self) -> CadResult<()> {
        Ok(())
    }
    fn begin_open_target(&self, _target: &FileTarget) -> CadResult<()> {
        Ok(())
    }
    fn begin_save(&self, purpose: SavePurpose, default_name: &str) -> CadResult<()> {
        let target = self.source.borrow().clone().unwrap_or_else(|| FileTarget {
            display_name: default_name.to_string(),
            opaque: format!("/tmp/{default_name}"),
        });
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
pub(crate) fn target() -> FileTarget {
    FileTarget {
        display_name: "bim-model.ymodel".to_string(),
        opaque: YMODEL_PATH.to_string(),
    }
}
pub(crate) fn bim_core() -> (HostCore, Arc<BimArchive>, Rc<BimFiles>) {
    let files = Rc::new(BimFiles::default());
    let platform = HostPlatform {
        files: files.clone(),
        config_store: Rc::new(FakeConfig),
        surface: Rc::new(FakeSurface),
        resources: Rc::new(UnsupportedResources),
        capabilities: capabilities(false),
    };
    let core =
        HostCore::new(options(), platform, RenderSessionHandle::default()).expect("host core");
    let archive = Arc::new(BimArchive::default());
    core.set_document_archive(Some(archive.clone()));
    (core, archive, files)
}
pub(crate) fn fixture_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/ifc")
        .join(IFC_FIXTURE)
}
/// Import the committed IFC fixture through the real connector registry into the
/// active document slot (the synchronous host open path).
pub(crate) fn open_bim_fixture(core: &HostCore) {
    let path = fixture_path();
    let bytes = std::fs::read(&path).unwrap_or_else(|error| {
        panic!(
            "committed IFC fixture {} must be readable: {error}",
            path.display()
        )
    });
    core.controller
        .borrow_mut()
        .open_bytes(Arc::from(bytes), IFC_FIXTURE)
        .expect("the synthetic IFC fixture imports");
}
/// Run SAVE and return the bytes the platform wrote.
pub(crate) fn save(core: &HostCore, files: &BimFiles) -> Vec<u8> {
    core.request_save()
        .expect("the native save completes inside the gesture");
    files
        .written
        .borrow()
        .last()
        .map(|(_, bytes)| bytes.clone())
        .expect("a completed save writes the archive")
}
pub(crate) fn reopen(core: &HostCore, bytes: &[u8]) {
    core.deliver_external_open(target(), Arc::from(bytes.to_vec()))
        .expect("the written archive reopens");
}
/// Whether a value carries CJK copy (the property panel supplies localized
/// labels from the catalog; values must stay source data / ASCII tokens).
pub(crate) fn has_cjk(text: &str) -> bool {
    text.chars().any(|character| {
        matches!(
            character as u32,
            0x3000..=0x303F   // CJK punctuation
            | 0x3400..=0x4DBF // CJK extension A
            | 0x4E00..=0x9FFF // CJK unified ideographs
            | 0xF900..=0xFAFF // compatibility ideographs
            | 0xFF00..=0xFFEF // full-width forms
        )
    })
}
#[test]
pub(crate) fn ifc_bim_survives_a_ymodel_save_and_reopen() {
    let (core, _archive, files) = bim_core();
    open_bim_fixture(&core);

    let before = {
        let controller = core.controller.borrow();
        let drawing = controller.drawing().expect("the imported document");
        assert!(
            !drawing.bim_elements().is_empty(),
            "the IFC fixture must produce BIM elements, not just geometry"
        );
        assert!(
            drawing
                .bim_elements()
                .values()
                .any(|bim| bim.category.as_deref() == Some("IfcWall")),
            "the imported rows keep the IFC product class"
        );
        let captured = snapshot_bim(&drawing);
        assert!(
            count_kind(&captured.definitions, BimDefinitionKind::Level) >= 2,
            "the fixture declares two storeys, got {} level rows",
            count_kind(&captured.definitions, BimDefinitionKind::Level)
        );
        assert!(
            count_kind(&captured.definitions, BimDefinitionKind::Type) >= 1,
            "the fixture declares an IfcWallType"
        );
        assert!(
            count_kind(&captured.definitions, BimDefinitionKind::Material) >= 1,
            "the fixture associates a material"
        );
        captured
    };

    let before_wall = before
        .elements
        .values()
        .find(|bim| bim.source.id.as_deref() == Some(WALL_A_GLOBAL_ID))
        .expect("Wall A's BIM block")
        .clone();

    let bytes = save(&core, &files);
    reopen(&core, &bytes);

    let after = {
        let controller = core.controller.borrow();
        snapshot_bim(&controller.drawing().expect("the reopened document"))
    };

    // Whole-state equality: same element rows, same definition table, same keys.
    assert_eq!(
        after, before,
        "the BIM rows must survive save → reopen unchanged"
    );

    // Field-by-field for the representative element, so a failure names the field
    // instead of dumping both maps.
    let after_wall = after
        .elements
        .values()
        .find(|bim| bim.source.id.as_deref() == Some(WALL_A_GLOBAL_ID))
        .expect("Wall A's BIM block after reopen");
    assert_eq!(after_wall.category, before_wall.category, "category");
    assert_eq!(after_wall.name, before_wall.name, "name");
    assert_eq!(after_wall.source, before_wall.source, "source");
    assert_eq!(after_wall.level, before_wall.level, "level reference");
    assert_eq!(
        after_wall.element_type, before_wall.element_type,
        "type reference"
    );
    assert_eq!(
        after_wall.material, before_wall.material,
        "material reference"
    );
    assert_eq!(after_wall.psets, before_wall.psets, "property sets");
    assert_eq!(after_wall.evidence, before_wall.evidence, "evidence");

    // The references still resolve on the reopened database (not dangling ids).
    let controller = core.controller.borrow();
    let reopened = controller.drawing().expect("the reopened document");
    for reference in [
        after_wall.level.as_deref(),
        after_wall.element_type.as_deref(),
        after_wall.material.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        assert!(
            reopened.bim_definition(reference).is_some(),
            "the reopened document must still resolve {reference:?}"
        );
    }
}
#[test]
pub(crate) fn a_bim_document_is_written_at_minor_seven() {
    let (core, archive, files) = bim_core();
    open_bim_fixture(&core);

    save(&core, &files);
    // A second save in the same session: the tier must not drift.
    save(&core, &files);

    assert_eq!(
        archive.minors(),
        vec![7, 7],
        "a BIM-bearing document without parameters is stamped minor 7 on every save"
    );
    const {
        assert!(
            FORMAT_MINOR >= 7,
            "the build ceiling must be at least the BIM tier"
        );
    }
    for (index, snapshot) in archive.writes().iter().enumerate() {
        assert!(
            snapshot.has_bim(),
            "save {index} handed the archive a snapshot with no BIM data"
        );
    }
}
#[test]
pub(crate) fn a_bim_free_document_stays_at_minor_four() {
    let (core, archive, files) = bim_core();
    // The default demo drawing: real geometry (a line, a circle, …), no BIM data.
    let drawing = core.controller.borrow().drawing().expect("demo document");
    assert!(
        drawing.entity_count() > 0,
        "the regression must run on a non-empty ordinary drawing"
    );
    assert!(
        drawing.bim_elements().is_empty(),
        "the demo document carries no BIM data"
    );
    drop(drawing);

    save(&core, &files);

    assert_eq!(
        archive.minors(),
        vec![4],
        "an ordinary drawing must not be stamped with the BIM tier"
    );
    let writes = archive.writes();
    assert_eq!(writes.len(), 1);
    assert!(!writes[0].has_bim(), "no BIM row may be invented on save");
}
