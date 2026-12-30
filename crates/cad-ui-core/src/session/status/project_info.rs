//! Document project information on the status wire (`cad_status.projectInfo`).
//!
//! Additive and omitted when the document stores no project-information
//! table (`tables/project-info.json`, `.ymodel` minor 114). Each present field
//! is projected verbatim; unset fields are omitted rather than sent as `null`
//! or empty strings, and an all-unset record omits the whole block. Older hosts
//! omit the key; the TS validator treats an absent or `null` block as "no
//! project information".

use serde::Serialize;

/// The document's stored project information, with unset fields omitted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadProjectInfoStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issue_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
}

impl CadProjectInfoStatus {
    /// Project one stored record; `None` when every field is unset (an empty
    /// record is no table and stays absent on the wire).
    pub fn from_project_info(info: &cad_db::ProjectInfo) -> Option<Self> {
        if info.is_empty() {
            return None;
        }
        Some(CadProjectInfoStatus {
            name: info.name.clone(),
            number: info.number.clone(),
            client: info.client.clone(),
            address: info.address.clone(),
            status: info.status.clone(),
            issue_date: info.issue_date.clone(),
            author: info.author.clone(),
        })
    }
}
