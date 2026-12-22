//! The `ADCINSERT` drawing-file source of the host resource strategy.
//!
//! The typed `ADCINSERT <path> BLOCK <name>` line is parsed in the session,
//! which never touches the filesystem: the host strategy supplies a bounded
//! user-named drawing reader in the command payload. A carrier without a
//! filesystem keeps the trait default (`None`), which the application refuses
//! as `adcinsert.no-file-access`; the native strategy reads the exact path with
//! the regular-file/size bound and distinct missing/unreadable/too-large errors.

use super::*;
use std::path::PathBuf;

struct BrowserLike;

impl HostResources for BrowserLike {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }

    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
}

fn temp_drawing(label: &str, bytes: &[u8]) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-host-adcinsert-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join("plan.dxf");
    std::fs::write(&path, bytes).expect("write fixture");
    path
}

#[test]
fn carriers_without_a_filesystem_have_no_insert_source() {
    assert!(UnsupportedResources.design_center_insert_source().is_none());
    assert!(BrowserLike.design_center_insert_source().is_none());
}

#[test]
fn the_native_strategy_reads_a_bounded_user_named_drawing() {
    let bytes = b"0\nSECTION\n2\nHEADER\n0\nENDSEC\n0\nEOF\n";
    let path = temp_drawing("read", bytes);
    let source = DesktopResources
        .design_center_insert_source()
        .expect("the desktop strategy has an insert source");
    let read = source
        .read(&path, 1024 * 1024)
        .expect("read the temp drawing")
        .expect("native source returns bytes");
    assert_eq!(&*read, bytes);

    let too_large = source
        .read(&path, 4)
        .expect_err("the caller's bound is enforced");
    assert!(matches!(
        too_large,
        cad_app::DesignCenterFileError::TooLarge { size, limit }
            if size == bytes.len() as u64 && limit == 4
    ));

    let missing = source
        .read(&path.with_file_name("nope.dxf"), 1024 * 1024)
        .expect_err("a missing path is not an empty drawing");
    assert!(matches!(
        missing,
        cad_app::DesignCenterFileError::Missing(_)
    ));
}
