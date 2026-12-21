//! The native folder-listing carrier: real entries, stable order, truncation,
//! missing/non-folder/permission refusals and the no-follow symlink policy.

use super::*;
use std::path::PathBuf;

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-directory-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn names(listing: &DirectoryListing) -> Vec<(&str, bool)> {
    listing
        .entries
        .iter()
        .map(|entry| (entry.name.as_str(), entry.is_directory))
        .collect()
}

#[test]
fn folders_come_first_then_files_by_name_with_real_sizes() {
    let dir = temp_dir("order");
    std::fs::create_dir(dir.join("zeta")).expect("mkdir");
    std::fs::create_dir(dir.join("Alpha")).expect("mkdir");
    std::fs::write(dir.join("notes.txt"), b"12345").expect("write");
    std::fs::write(dir.join("drawing.dwg"), b"").expect("write");

    let listing = list_directory(&dir, DIRECTORY_MAX_ENTRIES).expect("a readable folder");
    assert_eq!(
        names(&listing),
        vec![
            ("Alpha", true),
            ("zeta", true),
            ("drawing.dwg", false),
            ("notes.txt", false),
        ]
    );
    assert_eq!(
        listing.path,
        std::fs::canonicalize(&dir).expect("canonical")
    );
    assert!(!listing.truncated);
    assert_eq!(listing.entries[2].size, Some(0));
    assert_eq!(listing.entries[3].size, Some(5));
    assert_eq!(listing.entries[0].size, None, "a folder has no size");
}

#[test]
fn an_empty_folder_is_a_successful_empty_listing_not_an_error() {
    let dir = temp_dir("empty");
    let listing = list_directory(&dir, DIRECTORY_MAX_ENTRIES).expect("an empty folder is readable");
    assert!(listing.entries.is_empty());
    assert!(!listing.truncated);
    assert_eq!(
        listing.path,
        std::fs::canonicalize(&dir).expect("canonical")
    );
}

#[test]
fn a_missing_folder_is_missing_not_empty() {
    let dir = temp_dir("missing");
    let absent = dir.join("absent");
    let error = list_directory(&absent, DIRECTORY_MAX_ENTRIES).expect_err("absent folder");
    assert!(matches!(error, DirectoryError::Missing(_)), "{error:?}");
    assert!(error.reason().contains("no such folder"), "{error}");
}

#[test]
fn a_file_is_not_a_folder() {
    let dir = temp_dir("isfile");
    let file = dir.join("drawing.dwg");
    std::fs::write(&file, b"fixture").expect("write");
    let error = list_directory(&file, DIRECTORY_MAX_ENTRIES).expect_err("a file is not a folder");
    assert!(
        matches!(error, DirectoryError::NotDirectory(_)),
        "{error:?}"
    );
    assert!(error.reason().contains("not a folder"), "{error}");
}

#[test]
fn a_folder_with_more_entries_than_the_limit_is_truncated_not_silently_cut() {
    let dir = temp_dir("limit");
    for index in 0..6 {
        std::fs::write(dir.join(format!("item-{index}.txt")), b"x").expect("write");
    }
    let listing = list_directory(&dir, 3).expect("bounded listing");
    assert_eq!(listing.entries.len(), 3);
    assert!(listing.truncated, "more entries remain beyond the bound");
    let exact = list_directory(&dir, 6).expect("exact bounding");
    assert_eq!(exact.entries.len(), 6);
    assert!(!exact.truncated, "no entry was left out at the exact count");
}

#[test]
fn unicode_names_are_reported_as_stored() {
    let dir = temp_dir("unicode");
    std::fs::create_dir(dir.join("图纸")).expect("mkdir");
    std::fs::write(dir.join("café.dxf"), b"abc").expect("write");
    let listing = list_directory(&dir, DIRECTORY_MAX_ENTRIES).expect("listing");
    assert_eq!(names(&listing), vec![("图纸", true), ("café.dxf", false)]);
    assert_eq!(listing.entries[1].size, Some(3));
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_is_not_followed_as_a_folder() {
    use std::os::unix::fs::symlink;
    let dir = temp_dir("symlink");
    let target = temp_dir("symlink-target");
    std::fs::create_dir(target.join("inside")).expect("mkdir");
    symlink(&target, dir.join("link-to-dir")).expect("symlink");
    std::fs::write(dir.join("real.txt"), b"ok").expect("write");

    let listing = list_directory(&dir, DIRECTORY_MAX_ENTRIES).expect("listing");
    let link = listing
        .entries
        .iter()
        .find(|entry| entry.name == "link-to-dir")
        .expect("the link is listed");
    assert!(
        !link.is_directory,
        "a symlink to a folder is not a folder entry"
    );
    assert_eq!(link.size, None, "the target's size is never followed");
}

#[cfg(unix)]
#[test]
fn an_unreadable_folder_is_a_permission_error_when_permissions_are_enforced() {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_dir("denied");
    std::fs::write(dir.join("secret.txt"), b"x").expect("write");
    let original = std::fs::metadata(&dir).expect("metadata").permissions();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o000)).expect("chmod 000");
    let result = list_directory(&dir, DIRECTORY_MAX_ENTRIES);
    // Restore before asserting so a failure never leaves an unreadable folder.
    std::fs::set_permissions(&dir, original).expect("restore permissions");
    match result {
        Err(DirectoryError::PermissionDenied(reason)) => {
            assert!(reason.contains("permission denied"), "{reason}");
        }
        // Running as root bypasses the permission bits; the read then succeeds
        // and the stable classification is covered by the session's fake host.
        Ok(listing) => assert!(!listing.entries.is_empty()),
        Err(other) => panic!("expected PermissionDenied, got {other:?}"),
    }
}
