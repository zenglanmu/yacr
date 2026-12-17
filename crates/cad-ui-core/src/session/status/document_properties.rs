//! Document summary metadata on the status wire (`cad_status.documentProperties`).
//!
//! Additive and omitted when the document stores none: this projects the
//! drawing header's [`cad_db::DocumentMetadata`] verbatim (the five AutoCAD
//! Drawing Properties summary fields plus the ordered custom properties), so
//! the Drawing Properties dialog can read what `DWGPROPS` writes without
//! inventing a second store. Older hosts omit the key; the dialog then treats
//! every field as empty until the host reports metadata.

use serde::Serialize;

/// One custom document property row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadCustomDocumentProperty {
    pub name: String,
    pub value: String,
}

/// The document's stored summary metadata, or all `None`/empty when none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadDocumentProperties {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Option<String>,
    pub comments: Option<String>,
    pub custom: Vec<CadCustomDocumentProperty>,
}

impl CadDocumentProperties {
    /// Whether the document stores no summary metadata at all.
    pub fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.author.is_none()
            && self.subject.is_none()
            && self.keywords.is_none()
            && self.comments.is_none()
            && self.custom.is_empty()
    }

    /// Project the drawing header's metadata verbatim.
    pub fn from_metadata(metadata: &cad_db::DocumentMetadata) -> Self {
        CadDocumentProperties {
            title: metadata.title.clone(),
            author: metadata.author.clone(),
            subject: metadata.subject.clone(),
            keywords: metadata.keywords.clone(),
            comments: metadata.comments.clone(),
            custom: metadata
                .custom
                .iter()
                .map(|(name, value)| CadCustomDocumentProperty {
                    name: name.clone(),
                    value: value.clone(),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_metadata_serializes_without_inventing_fields() {
        let empty = CadDocumentProperties::default();
        assert!(empty.is_empty());
        let value = serde_json::to_value(&empty).expect("serialize");
        assert_eq!(
            value,
            serde_json::json!({
                "title": null, "author": null, "subject": null,
                "keywords": null, "comments": null, "custom": []
            })
        );
    }

    #[test]
    fn metadata_projects_the_five_fields_and_ordered_custom_rows() {
        let mut metadata = cad_db::DocumentMetadata::default();
        metadata.title = Some("Plan A".into());
        metadata.author = Some("A. Drafter".into());
        metadata.custom.insert("Project".into(), "North".into());
        let wire = CadDocumentProperties::from_metadata(&metadata);
        assert!(!wire.is_empty());
        let value = serde_json::to_value(&wire).expect("serialize");
        assert_eq!(value["title"], "Plan A");
        assert_eq!(value["author"], "A. Drafter");
        assert_eq!(value["subject"], serde_json::Value::Null);
        assert_eq!(
            value["custom"],
            serde_json::json!([{ "name": "Project", "value": "North" }])
        );
    }
}
