//! The document-level drawing revision rows projected on `cad_status`.

use serde::Serialize;

/// One document-level drawing revision row on the status wire.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadRevisionStatus {
    pub label: String,
    pub description: String,
    /// The stored revision date token (empty when absent).
    pub date: String,
    /// The stored approver token (empty when absent).
    pub approved: String,
}
