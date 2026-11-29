#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Resolve the typed `CONTENT` selection into the domain's creation content.
    ///
    /// * no selection / `CONTENT MTEXT` — the text argument is the annotation
    ///   (the pre-existing rule: empty creates a content-less leader);
    /// * `CONTENT BLOCK <name>` — the name is resolved against the drawing's
    ///   block table and the resolved identity, the table's own name and the
    ///   definition's **base point** travel into the definition, so the placement
    ///   is `T(content point) · R · S · T(−base point)` (the `INSERT` rule) and the
    ///   exporter can write the `BLOCK_RECORD` the content handle refers to. An
    ///   unknown name is `mleader.block_missing`, and a definition with no stored
    ///   base point is `mleader.block_metadata_missing` (never a guessed origin);
    ///   nothing is written by either;
    /// * `CONTENT TOLERANCE` — the text argument is the `|`-separated frame
    ///   string; an empty one is the domain's `mleader.tolerance_text_required`.
    pub(crate) fn resolve_mleader_content(
        &self,
        spec: Option<&MLeaderContentSpec>,
        text: &str,
        document: &crate::DocumentId,
    ) -> CadResult<MLeaderCreateContent> {
        match spec {
            None | Some(MLeaderContentSpec::MText) => {
                Ok(MLeaderCreateContent::Text(text.to_string()))
            }
            Some(MLeaderContentSpec::Tolerance) => Ok(MLeaderCreateContent::Tolerance {
                text: text.to_string(),
            }),
            Some(MLeaderContentSpec::Block(name)) => {
                let requested = name.trim();
                let document = self
                    .workspace
                    .documents
                    .get(document)
                    .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
                let drawing = document.drawing.as_ref();
                let definition = drawing.block_by_name(requested).ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "mleader.block_missing: the drawing has no block named '{requested}', so \
                         the leader has no content to place; nothing was written"
                    ))
                })?;
                let block = definition.id;
                // The placement rule is `INSERT`'s: the content point receives the
                // block's **base point**, so the metadata has to supply it. A
                // definition without one is never given an invented origin (the
                // same refusal `INSERT` makes, `insert.block_metadata_missing`).
                let metadata = drawing.block_metadata(block).ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "mleader.block_metadata_missing: block {block:?} has no stored name/base                          point, so its content cannot be placed at the landing point; nothing was                          written"
                    ))
                })?;
                Ok(MLeaderCreateContent::Block {
                    block,
                    name: metadata.name.clone(),
                    base_point: Some(metadata.base_point),
                })
            }
        }
    }
}
