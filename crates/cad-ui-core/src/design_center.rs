//! The DesignCenter Folders read row: `cad_designcenter_folder` /
//! `kind: "designCenterFolder"`.
//!
//! This is the **read-only folder browser** slice: one user-named local folder
//! is listed (bounded, non-recursive, no file content) and the answer carries
//! only entry names, whether each entry is a folder, and the size when the host
//! can report it. It is **not** a content index: blocks, layers, styles, xrefs
//! and layouts inside a drawing are not read, nothing is inserted or redefined,
//! nothing is written to the drawing and no revision/undo entry is touched.
//!
//! The session stays filesystem-free and asks the host's folder bridge for the
//! listing (`cad_host::HostResources::list_directory`). A carrier with no
//! filesystem answers [`DESIGN_CENTER_FOLDER_UNSUPPORTED`] instead of an empty
//! folder that would read as "this folder has no files".

use serde::{Deserialize, Serialize};

/// The wire spelling of the DesignCenter folder read request kind.
pub const DESIGN_CENTER_FOLDER_KIND: &str = "designCenterFolder";

/// Stable refusal for a carrier with no DesignCenter folder lane.
pub const DESIGN_CENTER_FOLDER_UNSUPPORTED: &str = "unsupported-runtime: designCenterFolder";

/// One entry of a listed folder, as the host reported it.
///
/// `size` is the byte length when the host could report it (regular files); it
/// is `null` for folders, symbolic links and any entry whose metadata could not
/// be read. Nothing here is guessed or fabricated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterEntryRow {
    /// The entry's name within the folder (never a full path).
    pub name: String,
    /// Whether the entry itself is a folder.
    pub is_directory: bool,
    /// Byte length when the host could report it, otherwise `null`.
    pub size: Option<u64>,
}

/// The read-only listing of one local folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterFolderResponse {
    /// Always `true`: this read never writes or edits anything.
    pub read_only: bool,
    /// The resolved folder path the entries belong to.
    pub path: String,
    /// The parent folder path, or `null` at a filesystem root.
    pub parent: Option<String>,
    /// The entries in display order: folders first, then by name.
    pub entries: Vec<DesignCenterEntryRow>,
    /// `true` when the folder had more entries than the host's bound.
    pub truncated: bool,
}

impl DesignCenterFolderResponse {
    /// Project one platform listing onto the wire shape.
    pub fn from_listing(listing: cad_platform::DirectoryListing) -> Self {
        let parent = listing
            .path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map(|parent| parent.to_string_lossy().into_owned());
        DesignCenterFolderResponse {
            read_only: true,
            path: listing.path.to_string_lossy().into_owned(),
            parent,
            entries: listing
                .entries
                .into_iter()
                .map(|entry| DesignCenterEntryRow {
                    name: entry.name,
                    is_directory: entry.is_directory,
                    size: entry.size,
                })
                .collect(),
            truncated: listing.truncated,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn listing(path: &str, truncated: bool) -> cad_platform::DirectoryListing {
        cad_platform::DirectoryListing {
            path: PathBuf::from(path),
            entries: vec![
                cad_platform::DirectoryEntry {
                    name: "blocks".into(),
                    is_directory: true,
                    size: None,
                },
                cad_platform::DirectoryEntry {
                    name: "plan.dwg".into(),
                    is_directory: false,
                    size: Some(2048),
                },
                cad_platform::DirectoryEntry {
                    name: "link".into(),
                    is_directory: false,
                    size: None,
                },
            ],
            truncated,
        }
    }

    #[test]
    fn the_response_projects_a_listing_as_read_only_and_keeps_real_rows() {
        let response = DesignCenterFolderResponse::from_listing(listing("/work/drawings", true));
        assert!(response.read_only);
        assert_eq!(response.path, "/work/drawings");
        assert_eq!(response.parent.as_deref(), Some("/work"));
        assert!(response.truncated);
        assert_eq!(
            response.entries,
            vec![
                DesignCenterEntryRow {
                    name: "blocks".into(),
                    is_directory: true,
                    size: None,
                },
                DesignCenterEntryRow {
                    name: "plan.dwg".into(),
                    is_directory: false,
                    size: Some(2048),
                },
                DesignCenterEntryRow {
                    name: "link".into(),
                    is_directory: false,
                    size: None,
                },
            ]
        );

        let value = serde_json::to_value(&response).expect("serialize");
        assert_eq!(value["readOnly"], true);
        assert_eq!(value["path"], "/work/drawings");
        assert_eq!(value["parent"], "/work");
        assert_eq!(value["truncated"], true);
        assert_eq!(value["entries"][0]["name"], "blocks");
        assert_eq!(value["entries"][0]["isDirectory"], true);
        assert_eq!(value["entries"][0]["size"], serde_json::Value::Null);
        assert_eq!(value["entries"][1]["isDirectory"], false);
        assert_eq!(value["entries"][1]["size"], 2048);

        let decoded: DesignCenterFolderResponse = serde_json::from_value(value).expect("decode");
        assert_eq!(decoded, response);
    }

    #[test]
    fn a_root_folder_has_no_parent() {
        let response = DesignCenterFolderResponse::from_listing(listing("/", false));
        assert_eq!(response.path, "/");
        assert_eq!(response.parent, None);
        assert!(!response.truncated);
    }
}
