//! The document's application domain (ADR-0053): the one document-level scalar
//! that names which interface profile the chrome renders.
//!
//! The field is document state, not a carrier preference, so the write goes
//! through the same header rewrite (`ChangeScope::header`) as the resource
//! self-containment flag: one revision, no row changes, and the next save carries
//! it. A switch from the chrome is therefore an ordinary dirty-document edit.
//!
//! The import path seeds the field from the connector before the document is
//! published; this module owns the *user-facing* write, which validates the
//! token and refuses an unknown one instead of normalizing it.

use cad_domain::ApplicationDomain;

use super::*;

impl HostController {
    /// The domain this document names, or `None` for an unnamed document.
    ///
    /// This is the stored value, not the derived one: a caller that needs a
    /// definite interface reads [`cad_db::DrawingDatabase::effective_application_domain`].
    pub fn application_domain(&self) -> Option<ApplicationDomain> {
        self.application
            .workspace
            .documents
            .get(&self.document_id)
            .and_then(|document| document.persistence.header.application_domain)
    }

    /// The domain the chrome should render, deriving one when the document has
    /// never named it.
    pub fn effective_application_domain(&self) -> Option<ApplicationDomain> {
        self.application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|document| {
                document
                    .persistence
                    .header
                    .application_domain
                    .unwrap_or_else(|| document.drawing.derived_application_domain())
            })
    }

    /// Set the document's application domain from a wire token.
    ///
    /// One revision and a dirty `document.json`; an unchanged value is a
    /// documented no-op. An unknown token is refused with the stable
    /// `domain.unknown` marker — the interface this build cannot render is not a
    /// drafting document. No document is an explicit refusal (there is nothing
    /// to write).
    pub fn set_application_domain(&mut self, token: &str) -> CadResult<ApplicationDomain> {
        let domain = ApplicationDomain::from_token(token)
            .ok_or_else(|| CadError::Unsupported(format!("domain.unknown: {token}")))?;
        {
            let document = self
                .application
                .workspace
                .documents
                .get_mut(&self.document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            if document.persistence.header.application_domain == Some(domain) {
                return Ok(domain);
            }
            // A `document.json` scalar on the document slot: no drawing commit,
            // no `Arc` replacement and no O(document) copy. The header offset
            // raises the document revision so dirty/save see it.
            document.persistence.header.application_domain = Some(domain);
            document.note_header_change();
        }
        // The value is a header scalar, not a table row.
        let mut scope = cad_db::ChangeScope::default();
        scope.header();
        self.dirty_scope.merge(&scope);
        // The session republishes like any other applied change.
        self.session.generation = self.session.generation.saturating_add(1);
        Ok(domain)
    }
}
