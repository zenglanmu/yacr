//! The Sheet Set (DST) inspector's host read (`cad_sheet_set` /
//! `kind: "sheetSet"`).
//!
//! A synthetic DST (acadrust's cipher over the same XML shape its writer
//! produces) is served by a test `HostResources`; the session is read-only: no
//! document revision, undo entry, DST bytes or referenced drawing is touched,
//! and a carrier with no filesystem answers its own stable refusal.

use super::super::*;
use super::test_support::*;

use crate::sheet_set::SHEET_SET_MAX_BYTES;
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;
use std::path::Path;

const FIXTURE_XML: &str = r#"<AcSmDatabase clsid="gDB" ID="gDBID">
  <AcSmProp propname="DbVersion" vt="8">1.1</AcSmProp>
  <AcSmProp propname="FileRevision" vt="3">5</AcSmProp>
  <AcSmSheetSet clsid="gSET" ID="gSETID" propname="SheetSet" vt="13">
    <AcSmProp propname="Desc" vt="8">Fixture &amp; set</AcSmProp>
    <AcSmProp propname="Name" vt="8">Fixture Set</AcSmProp>
    <AcSmProp propname="ProjectName" vt="8">Tower</AcSmProp>
    <AcSmProp propname="ProjectNumber" vt="8">P-100</AcSmProp>
    <AcSmProp propname="ProjectPhase" vt="8">Design</AcSmProp>
    <AcSmProp propname="ProjectMilestone" vt="8">M1</AcSmProp>
    <AcSmCustomPropertyBag clsid="gBAG" ID="gBAGID" propname="CustomPropertyBag" vt="13">
      <AcSmCustomPropertyValue clsid="gVAL" ID="gV1" propname="Discipline" vt="13">
        <AcSmProp propname="Flags" vt="3">3</AcSmProp>
        <AcSmProp propname="Value" vt="8">Arch</AcSmProp>
      </AcSmCustomPropertyValue>
    </AcSmCustomPropertyBag>
    <AcSmPublishOptions clsid="gPUB" ID="gPUBID" propname="PublishOptions" vt="13">
      <AcSmProp propname="DwfType" vt="2">-1</AcSmProp>
    </AcSmPublishOptions>
    <AcSmViewCategories clsid="gVC" ID="gVCID" propname="ViewCategories" vt="13">
      <AcSmViewCategory clsid="gCAT" ID="gCATID">
        <AcSmProp propname="Name" vt="8">Plan</AcSmProp>
      </AcSmViewCategory>
    </AcSmViewCategories>
    <AcSmSubset clsid="gSUB" ID="gSUBID">
      <AcSmProp propname="Desc" vt="8">Arch subset</AcSmProp>
      <AcSmProp propname="Name" vt="8">Architectural</AcSmProp>
      <AcSmProp propname="PromptForDwt" vt="2">-1</AcSmProp>
      <AcSmSubset clsid="gSUB2" ID="gSUB2ID">
        <AcSmProp propname="Desc" vt="8"></AcSmProp>
        <AcSmProp propname="Name" vt="8">Details</AcSmProp>
      </AcSmSubset>
      <AcSmSheet clsid="gSHEET" ID="gSHEETID">
        <AcSmProp propname="Desc" vt="8">Plan desc</AcSmProp>
        <AcSmAcDbLayoutReference clsid="gLAY" ID="gLAYID" propname="Layout" vt="13">
          <AcSmProp propname="AcDbHandle" vt="8">6F</AcSmProp>
          <AcSmProp propname="FileName" vt="8">C:\work\plan.dwg</AcSmProp>
          <AcSmProp propname="Name" vt="8">Layout1</AcSmProp>
          <AcSmProp propname="Relative_FileName" vt="8">.\plan.dwg</AcSmProp>
        </AcSmAcDbLayoutReference>
        <AcSmProp propname="Number" vt="8">A-101</AcSmProp>
        <AcSmProp propname="Title" vt="8">Ground Floor Plan</AcSmProp>
        <AcSmProp propname="RevisionNumber" vt="8">2</AcSmProp>
        <AcSmProp propname="RevisionDate" vt="8">2026-12-01</AcSmProp>
        <AcSmProp propname="IssuePurpose" vt="8">For Review</AcSmProp>
        <AcSmProp propname="Category" vt="8">Plan</AcSmProp>
        <AcSmCustomPropertyBag clsid="gBAG2" ID="gBAG2ID" propname="CustomPropertyBag" vt="13">
          <AcSmCustomPropertyValue clsid="gVAL2" ID="gV2" propname="Drawn By" vt="13">
            <AcSmProp propname="Flags" vt="3">2</AcSmProp>
            <AcSmProp propname="Value" vt="8">RS</AcSmProp>
          </AcSmCustomPropertyValue>
        </AcSmCustomPropertyBag>
        <AcSmSheetViews clsid="gSV" ID="gSVID" propname="SheetViews" vt="13">
          <AcSmSheetView clsid="gSVW" ID="gSVWID">
            <AcSmProp propname="Title" vt="8">View title</AcSmProp>
            <AcSmObjectReference clsid="gOBJ" ID="gOBJID" propname="Category" vt="13">
              <AcSmProp propname="ReferencedObject" vt="-1">gCATID</AcSmProp>
            </AcSmObjectReference>
            <AcSmAcDbViewReference clsid="gVR" ID="gVRID" propname="NamedView" vt="13">
              <AcSmProp propname="AcDbHandle" vt="8">BEEF</AcSmProp>
              <AcSmProp propname="FileName" vt="8">C:\work\plan.dwg</AcSmProp>
              <AcSmProp propname="Name" vt="8">NamedView1</AcSmProp>
              <AcSmProp propname="Relative_FileName" vt="8">.\plan.dwg</AcSmProp>
            </AcSmAcDbViewReference>
          </AcSmSheetView>
        </AcSmSheetViews>
      </AcSmSheet>
    </AcSmSubset>
  </AcSmSheetSet>
</AcSmDatabase>"#;

/// acadrust's DST byte cipher (the same `encode_byte` its codec inverts).
fn encode_byte(plain: u8) -> u8 {
    let q = plain.wrapping_add(1);
    let low = (q & 0x0F) ^ 0x0D;
    let high = q >> 4;
    let coded_high = if high & 1 == 1 {
        (high + 10) & 0x0F
    } else {
        (high + 8) & 0x0F
    };
    (coded_high << 4) | low
}

fn dst_bytes(xml: &str) -> Vec<u8> {
    xml.as_bytes()
        .iter()
        .map(|byte| encode_byte(*byte))
        .collect()
}

struct SheetSetFiles;

impl HostResources for SheetSetFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn read_named_file(&self, path: &Path) -> Result<Arc<[u8]>, NamedFileError> {
        let name = path
            .file_name()
            .and_then(|part| part.to_str())
            .unwrap_or_default();
        match name {
            "fixture.dst" => Ok(Arc::from(dst_bytes(FIXTURE_XML).into_boxed_slice())),
            "plain.dst" => Ok(Arc::from(FIXTURE_XML.as_bytes())),
            "broken.dst" => Ok(Arc::from(b"this is not a sheet set".as_slice())),
            "empty.dst" => Ok(Arc::from(Vec::<u8>::new().into_boxed_slice())),
            "huge.dst" => Ok(Arc::from(
                vec![0u8; SHEET_SET_MAX_BYTES + 1].into_boxed_slice(),
            )),
            "missing.dst" => Err(NamedFileError::Missing("no such file: missing.dst".into())),
            "unreadable.dst" => Err(NamedFileError::Unreadable(
                "permission denied: EACCES".into(),
            )),
            _ => Err(NamedFileError::Missing("no such file".into())),
        }
    }
    fn supports_named_files(&self) -> bool {
        true
    }
}

fn files_session() -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = Rc::new(SheetSetFiles);
    session_with_platform(host_platform)
}

fn no_files_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_sheet_set_request_round_trips_and_has_its_own_no_lane_marker() {
    use crate::host_read::{no_seam_refusal, HostReadAnswer, HostReadRequest};
    use crate::sheet_set::{SHEET_SET_KIND, SHEET_SET_UNSUPPORTED};
    let request = HostReadRequest::SheetSet {
        path: "fixture.dst".into(),
    };
    assert_eq!(request.kind(), SHEET_SET_KIND);
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        serde_json::json!({ "kind": "sheetSet", "path": "fixture.dst" })
    );
    let decoded: HostReadRequest =
        serde_json::from_value(serde_json::json!({ "kind": "sheetSet", "path": "fixture.dst" }))
            .expect("decode");
    assert_eq!(decoded, request);
    assert_eq!(no_seam_refusal(&request), SHEET_SET_UNSUPPORTED);
    assert_eq!(SHEET_SET_UNSUPPORTED, "unsupported-runtime: sheetSet");
    let answer = HostReadAnswer::SheetSet(crate::sheet_set::SheetSetResponse::from_inspection(
        "fixture.dst",
        cad_app::sheet_set::SheetSetInspection {
            file_name: "fixture.dst".into(),
            name: None,
            description: None,
            file_revision: None,
            project: cad_app::sheet_set::SheetSetProjectInspection {
                name: None,
                number: None,
                phase: None,
                milestone: None,
            },
            custom_properties: Vec::new(),
            publish_options: Vec::new(),
            view_categories: Vec::new(),
            nodes: Vec::new(),
            warnings: Vec::new(),
        },
    ));
    assert!(matches!(answer, HostReadAnswer::SheetSet(_)));

    // The wire row exists on both transports; it is a read row, not a CAD
    // command in the router's admissible vocabulary.
    assert!(crate::session::WIRE_COMMAND_NAMES.contains(&"cad_sheet_set"));
    assert!(crate::session::SHARED_WIRE_COMMAND_NAMES.contains(&"cad_sheet_set"));
    assert!(!crate::session::admissible_names().contains(&"cad_sheet_set"));
}

#[test]
fn a_real_dst_file_is_inspected_read_only_with_real_metadata_and_tree() {
    use crate::sheet_set::SheetSetNodeRow;
    let session = files_session();
    let revision_before = session
        .core
        .controller
        .borrow()
        .drawing()
        .map(|drawing| drawing.revision());
    let answer = session
        .sheet_set("fixture.dst")
        .expect("the DST fixture loads");
    let revision_after = session
        .core
        .controller
        .borrow()
        .drawing()
        .map(|drawing| drawing.revision());
    assert_eq!(
        revision_before, revision_after,
        "a read never writes the drawing"
    );

    assert!(answer.read_only, "the answer declares itself read-only");
    assert_eq!(answer.path, "fixture.dst");
    assert_eq!(answer.file_name, "fixture.dst");
    assert_eq!(answer.name.as_deref(), Some("Fixture Set"));
    assert_eq!(answer.description.as_deref(), Some("Fixture & set"));
    assert_eq!(answer.file_revision, Some(5));
    assert_eq!(answer.project.name.as_deref(), Some("Tower"));
    assert_eq!(answer.project.number.as_deref(), Some("P-100"));
    assert_eq!(answer.project.phase.as_deref(), Some("Design"));
    assert_eq!(answer.project.milestone.as_deref(), Some("M1"));
    assert!(answer.warnings.is_empty(), "{:?}", answer.warnings);

    assert_eq!(answer.custom_properties.len(), 1);
    let discipline = &answer.custom_properties[0];
    assert_eq!(discipline.name, "Discipline");
    assert_eq!(discipline.value, "Arch");
    assert_eq!(discipline.flags, 3);
    assert!(discipline.sheet_set_level);
    assert!(discipline.sheet_level);

    assert_eq!(answer.publish_options.len(), 1);
    assert_eq!(answer.publish_options[0].name, "DwfType");
    assert_eq!(answer.publish_options[0].value, "-1");
    assert_eq!(answer.view_categories.len(), 1);
    assert_eq!(answer.view_categories[0], "Plan");

    assert_eq!(answer.nodes.len(), 1);
    let SheetSetNodeRow::Subset(architectural) = &answer.nodes[0] else {
        panic!("the top-level node is a subset");
    };
    assert_eq!(architectural.id.as_deref(), Some("gSUBID"));
    assert_eq!(architectural.name.as_deref(), Some("Architectural"));
    assert_eq!(architectural.description.as_deref(), Some("Arch subset"));
    assert_eq!(architectural.prompt_for_dwt.as_deref(), Some("-1"));
    assert!(architectural.def_dwt_layout.is_none());
    assert!(architectural.new_sheet_location.is_none());
    assert_eq!(architectural.children.len(), 2);
    let SheetSetNodeRow::Subset(details) = &architectural.children[0] else {
        panic!("the first child is the nested subset");
    };
    assert_eq!(details.name.as_deref(), Some("Details"));
    assert!(details.children.is_empty());
    let SheetSetNodeRow::Sheet(plan) = &architectural.children[1] else {
        panic!("the second child is the sheet");
    };
    assert_eq!(plan.number.as_deref(), Some("A-101"));
    assert_eq!(plan.title.as_deref(), Some("Ground Floor Plan"));
    assert_eq!(plan.description.as_deref(), Some("Plan desc"));
    assert_eq!(plan.revision_number.as_deref(), Some("2"));
    assert_eq!(plan.revision_date.as_deref(), Some("2026-12-01"));
    assert_eq!(plan.issue_purpose.as_deref(), Some("For Review"));
    assert_eq!(plan.category.as_deref(), Some("Plan"));
    assert_eq!(
        plan.number_and_title.as_deref(),
        Some("A-101 - Ground Floor Plan")
    );
    let layout = plan.layout.as_ref().expect("stored Layout reference");
    assert_eq!(
        layout.file_name.as_deref(),
        Some("C:\\work\\plan.dwg"),
        "the stored Windows path is reported verbatim, never resolved on this host"
    );
    assert_eq!(layout.relative_file_name.as_deref(), Some(".\\plan.dwg"));
    assert_eq!(layout.name.as_deref(), Some("Layout1"));
    assert_eq!(layout.handle.as_deref(), Some("6F"));
    assert_eq!(plan.custom_properties.len(), 1);
    assert_eq!(plan.custom_properties[0].name, "Drawn By");
    assert_eq!(plan.custom_properties[0].value, "RS");
    assert_eq!(plan.custom_properties[0].flags, 2);
    assert!(!plan.custom_properties[0].sheet_set_level);
    assert!(plan.custom_properties[0].sheet_level);
    assert_eq!(plan.sheet_views.len(), 1);
    let view = &plan.sheet_views[0];
    assert_eq!(view.number, None);
    assert_eq!(view.title.as_deref(), Some("View title"));
    assert_eq!(view.number_and_title.as_deref(), Some("View title"));
    assert_eq!(view.category_id.as_deref(), Some("gCATID"));
    let named = view.named_view.as_ref().expect("stored NamedView");
    assert_eq!(named.file_name.as_deref(), Some("C:\\work\\plan.dwg"));
    assert_eq!(named.name.as_deref(), Some("NamedView1"));
    assert_eq!(named.handle.as_deref(), Some("BEEF"));

    let routed = session
        .host_read(&crate::host_read::HostReadRequest::SheetSet {
            path: "fixture.dst".into(),
        })
        .expect("session serves the request");
    assert_eq!(routed, crate::host_read::HostReadAnswer::SheetSet(answer));
}

#[test]
fn a_carrier_without_a_filesystem_refuses_with_the_kind_marker() {
    let session = no_files_session();
    let error = session.sheet_set("fixture.dst").expect_err("no filesystem");
    assert!(
        error.starts_with("unsupported-runtime: sheetSet"),
        "{error}"
    );
    assert!(
        error.contains("no filesystem"),
        "the refusal explains why: {error}"
    );
    let error = session
        .host_read(&crate::host_read::HostReadRequest::SheetSet {
            path: "fixture.dst".into(),
        })
        .expect_err("no lane");
    assert!(
        error.starts_with("unsupported-runtime: sheetSet"),
        "{error}"
    );
}

#[test]
fn invalid_missing_unreadable_wrong_extension_and_large_paths_refuse_with_stable_codes() {
    let session = files_session();
    let error = session.sheet_set("   ").expect_err("empty path");
    assert!(error.starts_with("sheetset.invalid_path"), "{error}");
    let error = session
        .sheet_set("bad\n.dst")
        .expect_err("control character");
    assert!(error.starts_with("sheetset.invalid_path"), "{error}");
    let error = session.sheet_set("notes.txt").expect_err("not a DST");
    assert!(error.starts_with("sheetset.unsupported_format"), "{error}");
    let error = session.sheet_set("project.ds$").expect_err("backup file");
    assert!(error.starts_with("sheetset.unsupported_format"), "{error}");
    let error = session.sheet_set("missing.dst").expect_err("missing file");
    assert!(
        error.starts_with("sheetset.not_found: missing.dst: "),
        "the host reason is kept verbatim: {error}"
    );
    assert!(error.contains("no such file: missing.dst"), "{error}");
    let error = session
        .sheet_set("unreadable.dst")
        .expect_err("unreadable file");
    assert!(
        error.starts_with("sheetset.unreadable: unreadable.dst: "),
        "{error}"
    );
    assert!(error.contains("permission denied: EACCES"), "{error}");
    let error = session
        .sheet_set("huge.dst")
        .expect_err("over the byte limit");
    assert!(
        error.starts_with("sheetset.too_large: huge.dst "),
        "{error}"
    );
    let limit = SHEET_SET_MAX_BYTES.to_string();
    assert!(
        error.contains(limit.as_str()),
        "the refusal names the real limit: {error}"
    );
}

#[test]
fn corrupt_unencoded_and_empty_files_refuse_as_invalid_format() {
    let session = files_session();
    let error = session.sheet_set("broken.dst").expect_err("corrupt bytes");
    assert!(error.starts_with("sheetset.invalid_format"), "{error}");
    let error = session.sheet_set("plain.dst").expect_err("unencoded XML");
    assert!(error.starts_with("sheetset.invalid_format"), "{error}");
    let error = session.sheet_set("empty.dst").expect_err("empty file");
    assert!(error.starts_with("sheetset.invalid_format"), "{error}");
    assert!(error.contains("empty"), "{error}");
}
