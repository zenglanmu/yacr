#![allow(unused_imports, unused_macros)]
use super::*;

impl<'a> ImporterBuilder<'a> {
    pub(crate) fn push_xref_diagnostic(&mut self, code: &str, info: &XrefBlock, detail: &str) {
        self.diagnostics.push(Diagnostic {
            object: None,
            code: code.into(),
            message: format!(
                "xref '{}' ({}): {detail}",
                info.name,
                if info.raw_path.is_empty() {
                    "no path"
                } else {
                    info.raw_path.as_str()
                }
            ),
        });
    }

    /// Record the terminal status of one xref block and its provenance row.
    pub(crate) fn finish_xref(
        &mut self,
        id: BlockId,
        status: ExternalReferenceStatus,
        resolved_path: Option<String>,
        reason: Option<String>,
        depth: usize,
    ) -> CadResult<()> {
        self.xref_pending.remove(&id);
        self.xref_block_status.insert(id, status);
        let Some(info) = self.xref_blocks.get(&id).cloned() else {
            return Ok(());
        };
        // The builder's provenance insert is append-only. A terminal row added
        // by `read_blocks` (Unloaded / BrowserUnavailable) is already recorded;
        // never attempt a duplicate insert. The key is the block id, so a
        // nested namespaced name that collides with a host name cannot suppress
        // an unrelated attachment.
        if self.xref_recorded.insert(id) {
            self.builder.insert_external_reference(ExternalReference {
                name: info.name,
                raw_path: info.raw_path,
                resolved_path,
                block: Some(id),
                overlay: info.overlay,
                depth: depth as u32,
                status,
                reason,
                path_type: None,
            })?;
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn record_spliced_reference(
        &mut self,
        name: String,
        raw_path: String,
        resolved_path: Option<String>,
        block: BlockId,
        overlay: bool,
        depth: usize,
        status: ExternalReferenceStatus,
        reason: Option<String>,
    ) -> CadResult<()> {
        if !self.xref_recorded.insert(block) {
            return Ok(());
        }
        self.builder.insert_external_reference(ExternalReference {
            name,
            raw_path,
            resolved_path,
            block: Some(block),
            overlay,
            depth: depth as u32,
            status,
            reason,
            path_type: None,
        })
    }
}
