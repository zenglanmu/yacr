//! The DesignCenter Folders host read (`cad_designcenter_folder` /
//! `kind: "designCenterFolder"`).
//!
//! A test `HostResources` serves real listings; the session is read-only and
//! stays filesystem-free: it validates the path, calls the host folder bridge
//! and projects the listing without touching the drawing. Missing, non-folder,
//! permission, unreadable and no-filesystem cases keep distinct stable codes.

use super::super::*;
use super::test_support::*;

use cad_host::{HostCore, HostResources};
use cad_platform::{DirectoryEntry, DirectoryError, DirectoryListing};
use std::path::{Path, PathBuf};

struct FolderTree;

fn entry(name: &str, is_directory: bool, size: Option<u64>) -> DirectoryEntry {
    DirectoryEntry {
        name: name.into(),
        is_directory,
        size,
    }
}

impl HostResources for FolderTree {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn list_directory(
        &self,
        path: &Path,
        _limit: usize,
    ) -> Result<DirectoryListing, DirectoryError> {
        match path.to_str().unwrap_or_default() {
            "/work/drawings" => Ok(DirectoryListing {
                path: PathBuf::from("/work/drawings"),
                entries: vec![
                    entry("blocks", true, None),
                    entry("plan.dwg", false, Some(2048)),
                    entry("link", false, None),
                ],
                truncated: false,
            }),
            "/work/empty" => Ok(DirectoryListing {
                path: PathBuf::from("/work/empty"),
                entries: Vec::new(),
                truncated: false,
            }),
            "/work/big" => Ok(DirectoryListing {
                path: PathBuf::from("/work/big"),
                entries: vec![
                    entry("a.dwg", false, Some(1)),
                    entry("b.dwg", false, Some(1)),
                ],
                truncated: true,
            }),
            "/work/file.dwg" => Err(DirectoryError::NotDirectory(
                "not a folder: /work/file.dwg".into(),
            )),
            "/work/denied" => Err(DirectoryError::PermissionDenied(
                "permission denied for /work/denied: EACCES".into(),
            )),
            "/work/broken" => Err(DirectoryError::Unreadable(
                "read_dir failed for /work/broken: EIO".into(),
            )),
            other => Err(DirectoryError::Missing(format!("no such folder: {other}"))),
        }
    }
}

fn files_session() -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = Rc::new(FolderTree);
    session_with_platform(host_platform)
}

fn no_files_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_design_center_folder_request_round_trips_and_has_its_own_no_lane_marker() {
    use crate::design_center::DESIGN_CENTER_FOLDER_UNSUPPORTED;
    use crate::host_read::{no_seam_refusal, HostReadAnswer, HostReadRequest};
    let request = HostReadRequest::DesignCenterFolder {
        path: "/work/drawings".into(),
    };
    assert_eq!(
        request.kind(),
        crate::design_center::DESIGN_CENTER_FOLDER_KIND
    );
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        serde_json::json!({ "kind": "designCenterFolder", "path": "/work/drawings" })
    );
    let decoded: HostReadRequest = serde_json::from_value(
        serde_json::json!({ "kind": "designCenterFolder", "path": "/work/drawings" }),
    )
    .expect("decode");
    assert_eq!(decoded, request);
    assert_eq!(no_seam_refusal(&request), DESIGN_CENTER_FOLDER_UNSUPPORTED);
    assert_eq!(
        DESIGN_CENTER_FOLDER_UNSUPPORTED,
        "unsupported-runtime: designCenterFolder"
    );
    let answer = HostReadAnswer::DesignCenterFolder(
        crate::design_center::DesignCenterFolderResponse::from_listing(DirectoryListing {
            path: PathBuf::from("/work/drawings"),
            entries: Vec::new(),
            truncated: false,
        }),
    );
    assert!(matches!(answer, HostReadAnswer::DesignCenterFolder(_)));

    // The wire row exists on both transports; it is a read row, not a CAD
    // command in the router's admissible vocabulary.
    assert!(crate::session::WIRE_COMMAND_NAMES.contains(&"cad_designcenter_folder"));
    assert!(crate::session::SHARED_WIRE_COMMAND_NAMES.contains(&"cad_designcenter_folder"));
    assert!(!crate::session::admissible_names().contains(&"cad_designcenter_folder"));
}

#[test]
fn a_real_folder_is_listed_read_only_with_real_entries() {
    let session = files_session();
    let revision_before = session
        .core
        .controller
        .borrow()
        .drawing()
        .map(|drawing| drawing.revision());
    let answer = session
        .design_center_folder("  /work/drawings  ")
        .expect("the folder fixture lists");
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
    assert_eq!(answer.path, "/work/drawings");
    assert_eq!(answer.parent.as_deref(), Some("/work"));
    assert!(!answer.truncated);
    assert_eq!(
        answer.entries,
        vec![
            crate::design_center::DesignCenterEntryRow {
                name: "blocks".into(),
                is_directory: true,
                size: None,
            },
            crate::design_center::DesignCenterEntryRow {
                name: "plan.dwg".into(),
                is_directory: false,
                size: Some(2048),
            },
            crate::design_center::DesignCenterEntryRow {
                name: "link".into(),
                is_directory: false,
                size: None,
            },
        ]
    );

    let routed = session
        .host_read(&crate::host_read::HostReadRequest::DesignCenterFolder {
            path: "/work/drawings".into(),
        })
        .expect("session serves the request");
    assert_eq!(
        routed,
        crate::host_read::HostReadAnswer::DesignCenterFolder(answer)
    );
}

#[test]
fn an_empty_folder_is_an_empty_listing_not_an_error() {
    let session = files_session();
    let answer = session
        .design_center_folder("/work/empty")
        .expect("an empty folder lists");
    assert!(answer.read_only);
    assert!(answer.entries.is_empty());
    assert!(!answer.truncated);
    assert_eq!(answer.parent.as_deref(), Some("/work"));
}

#[test]
fn a_truncated_listing_keeps_the_truncated_flag() {
    let session = files_session();
    let answer = session
        .design_center_folder("/work/big")
        .expect("a bounded listing still succeeds");
    assert!(answer.truncated, "the host's truncation is preserved");
    assert_eq!(answer.entries.len(), 2);
}

#[test]
fn invalid_url_unc_and_control_paths_refuse_by_name() {
    let session = files_session();
    let error = session.design_center_folder("   ").expect_err("empty path");
    assert!(error.starts_with("designcenter.invalid_path"), "{error}");
    assert!(error.contains("no folder path"), "{error}");

    let error = session
        .design_center_folder("/work/\u{0007}drawings")
        .expect_err("control character");
    assert!(error.starts_with("designcenter.invalid_path"), "{error}");
    assert!(error.contains("control character"), "{error}");

    for url in ["https://example.com/drawings", "file:///work/drawings"] {
        let error = session.design_center_folder(url).expect_err("URL path");
        assert!(
            error.starts_with("designcenter.unsupported_path"),
            "{error}"
        );
        assert!(error.contains("URL"), "{error}");
    }
    for network in ["//server/share", "\\\\server\\share"] {
        let error = session.design_center_folder(network).expect_err("UNC path");
        assert!(
            error.starts_with("designcenter.unsupported_path"),
            "{error}"
        );
        assert!(error.contains("UNC"), "{error}");
    }
}

#[test]
fn missing_not_directory_permission_and_unreadable_paths_refuse_with_stable_codes() {
    let session = files_session();
    let error = session
        .design_center_folder("/work/nope")
        .expect_err("missing folder");
    assert!(
        error.starts_with("designcenter.path_missing: /work/nope: "),
        "the host reason is kept verbatim: {error}"
    );
    assert!(error.contains("no such folder"), "{error}");

    let error = session
        .design_center_folder("/work/file.dwg")
        .expect_err("a file is not a folder");
    assert!(
        error.starts_with("designcenter.not_directory: /work/file.dwg: "),
        "{error}"
    );
    assert!(error.contains("not a folder"), "{error}");

    let error = session
        .design_center_folder("/work/denied")
        .expect_err("permission denied");
    assert!(
        error.starts_with("designcenter.permission_denied: /work/denied: "),
        "{error}"
    );
    assert!(error.contains("permission denied"), "{error}");

    let error = session
        .design_center_folder("/work/broken")
        .expect_err("unreadable folder");
    assert!(
        error.starts_with("designcenter.unreadable: /work/broken: "),
        "{error}"
    );
    assert!(error.contains("EIO"), "{error}");
}

#[test]
fn a_carrier_without_a_filesystem_refuses_with_the_kind_marker() {
    let session = no_files_session();
    let error = session
        .design_center_folder("/work/drawings")
        .expect_err("no filesystem");
    assert!(
        error.starts_with("unsupported-runtime: designCenterFolder"),
        "{error}"
    );
    assert!(
        error.contains("no filesystem"),
        "the refusal explains why: {error}"
    );
    let error = session
        .host_read(&crate::host_read::HostReadRequest::DesignCenterFolder {
            path: "/work/drawings".into(),
        })
        .expect_err("no lane");
    assert!(
        error.starts_with("unsupported-runtime: designCenterFolder"),
        "{error}"
    );
}
