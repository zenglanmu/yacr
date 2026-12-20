//! The folder-listing channel of the host resource strategy.
//!
//! DesignCenter's Folders view reads one user-named local folder at a time. The
//! session is filesystem-free, so the listing is a [`HostResources`] decision:
//! the native desktop strategy serves it through `cad_platform::list_directory`,
//! and a runtime without a filesystem inherits the trait default
//! (`Unavailable`) instead of answering an empty folder.

use super::*;
use std::path::PathBuf;

/// A strategy that only answers the default refusals, the way a browser does.
struct BrowserLike;

impl HostResources for BrowserLike {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }

    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-host-design-center-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn the_native_strategy_lists_a_real_folder_with_folders_first() {
    let dir = temp_dir("native");
    std::fs::create_dir(dir.join("blocks")).expect("mkdir");
    std::fs::write(dir.join("plan.dwg"), b"1234").expect("write");
    let listing = DesktopResources
        .list_directory(&dir, cad_platform::DIRECTORY_MAX_ENTRIES)
        .expect("the desktop strategy lists a folder");
    let rows: Vec<(&str, bool, Option<u64>)> = listing
        .entries
        .iter()
        .map(|entry| (entry.name.as_str(), entry.is_directory, entry.size))
        .collect();
    assert_eq!(
        rows,
        vec![("blocks", true, None), ("plan.dwg", false, Some(4))]
    );
    assert!(!listing.truncated);

    let missing = dir.join("absent");
    let error = DesktopResources
        .list_directory(&missing, cad_platform::DIRECTORY_MAX_ENTRIES)
        .expect_err("absent folder");
    assert!(
        matches!(error, cad_platform::DirectoryError::Missing(_)),
        "{error:?}"
    );
    let file = dir.join("plan.dwg");
    let error = DesktopResources
        .list_directory(&file, cad_platform::DIRECTORY_MAX_ENTRIES)
        .expect_err("a file is not a folder");
    assert!(
        matches!(error, cad_platform::DirectoryError::NotDirectory(_)),
        "{error:?}"
    );
}

#[test]
fn a_strategy_without_a_filesystem_refuses_the_folder_channel_by_name() {
    let dir = temp_dir("browser");
    let error = BrowserLike
        .list_directory(&dir, cad_platform::DIRECTORY_MAX_ENTRIES)
        .expect_err("no filesystem carrier");
    assert_eq!(error, cad_platform::DirectoryError::Unavailable);
    assert!(error.reason().contains("no filesystem"), "{error}");
}
