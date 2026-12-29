
/// Outcome of trying to make one external reference available.
///
/// The status is a **contract**, not a placeholder: a reference that could not
/// be loaded keeps its actual reason instead of being silently reported as
/// loaded or dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalReferenceStatus {
    /// The referenced drawing was found and its content is attached.
    Loaded,
    /// The referenced file does not exist under any allowed root.
    Missing,
    /// This runtime has no filesystem/network access for external references
    /// (for example a browser/wasm carrier without a host bridge).
    BrowserUnavailable,
    /// The reference failed the lexical path policy (unsafe/out-of-root path).
    RefusedPath,
    /// The reference exists but was deliberately not loaded (for example an
    /// unloaded xref the user has disabled).
    Unloaded,
    /// Loading this reference would form a reference cycle.
    Cycle,
    /// Loading this reference would exceed the nested-reference depth limit.
    DepthExceeded,
    /// An overlay reference that was skipped because overlays are not resolved
    /// in this context.
    SkippedOverlay,
    /// The reference uses a feature this build cannot decode (unsupported
    /// version, encrypted content, ...).
    Unsupported,
}

impl ExternalReferenceStatus {
    /// Stable wire/diagnostic spelling. Never localized prose.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Loaded => "loaded",
            Self::Missing => "missing",
            Self::BrowserUnavailable => "browser-unavailable",
            Self::RefusedPath => "refused-path",
            Self::Unloaded => "unloaded",
            Self::Cycle => "cycle",
            Self::DepthExceeded => "depth-exceeded",
            Self::SkippedOverlay => "skipped-overlay",
            Self::Unsupported => "unsupported",
        }
    }

    /// Whether the reference's content is attached to the database.
    ///
    /// Only [`Self::Loaded`] is true; every other status is an explicit
    /// non-loaded state and must stay visible in diagnostics.
    pub fn is_loaded(self) -> bool {
        matches!(self, Self::Loaded)
    }
}

/// A before/after record of one external-reference table row.
///
/// `None` means the row did not exist (`before`) / no longer exists (`after`).
/// The type is public so `cad-history` carries the exact row shape instead of
/// inventing a second, divergent one. The row itself (`ExternalReference`) does
/// not change: detach only deletes it and undo puts it back verbatim.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefPatch {
    pub name: String,
    pub before: Option<ExternalReference>,
    pub after: Option<ExternalReference>,
}

impl XrefPatch {
    /// The inverse patch (swap the before/after sides).
    pub fn inverse(&self) -> XrefPatch {
        XrefPatch {
            name: self.name.clone(),
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

/// The full cascade one `-XREF DETACH <name>` applies, computed **before**
/// anything is mutated.
///
/// Only a direct attachment (`depth == 0`) is detachable. The plan carries the
/// block definitions owned by the reference (the xref block itself and every
/// `<name>$0$...` block the splice created), the entities to delete (the
/// directly referencing INSERT instances and the owned block members), the
/// xref-dependent layers used by nothing else, and every xref metadata row that
/// disappears with it (the target plus any nested reference rows owned by the
/// deleted blocks). A refusal leaves the drawing untouched.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefDetachPlan {
    /// The resolved target reference row.
    pub reference: ExternalReference,
    /// Owned block rows to delete.
    pub block_rows: Vec<(BlockId, BlockRow)>,
    /// Entities to delete (block members and directly referencing INSERTs).
    pub entity_rows: Vec<(EntityId, DbEntity)>,
    /// Xref-dependent layers to delete (shared/locked layers are handled by the
    /// plan rules: shared rows are skipped, locked rows refuse).
    pub layer_rows: Vec<(LayerId, LayerRow)>,
    /// External-reference metadata rows to delete.
    pub xref_rows: Vec<(String, ExternalReference)>,
    /// Number of INSERT instances of the target block that are deleted.
    pub instance_count: usize,
}

/// The plan of one `-XREF UNLOAD <name>`.
///
/// Unload is not detach: the external-reference row, the blocks it owns, its
/// xref-dependent layers and every member entity stay in the database. The
/// plan only captures the row's new status and the top-level `INSERT` instances
/// whose display follows that status. No entity row is deleted or rewritten.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefUnloadPlan {
    /// The resolved reference row before the write.
    pub reference: ExternalReference,
    /// The same row with status [`ExternalReferenceStatus::Unloaded`] and no
    /// non-loaded reason (unload is intentional, not an import failure).
    pub unloaded: ExternalReference,
    /// Top-level model/paper-space `INSERT` instances of the reference block,
    /// sorted by id. They are hidden through the status-derived display rule,
    /// never deleted.
    pub instance_entities: Vec<EntityId>,
}

/// How an external reference's saved path is interpreted.
///
/// `Full` is the legacy interpretation of a row that predates the path-type
/// field (or a DXF/DWG import, which does not carry a path-type value). `Full`
/// keeps the typed path as given; `Relative` resolves and stores the path
/// relative to the host drawing's directory; `None` stores the path without
/// resolving or loading it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XrefPathType {
    /// Store/resolve the path as typed (relative to the host directory only
    /// when the path itself is relative, the legacy behavior).
    Full,
    /// Store the path relative to the host drawing's own directory.
    Relative,
    /// Store the path without resolving or loading the referenced drawing.
    None,
}

impl XrefPathType {
    /// The closed set of path-type tokens, in dialog order.
    pub const ALL: [XrefPathType; 3] = [Self::Full, Self::Relative, Self::None];
    /// Stable persisted/wire token. Never localized prose.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Relative => "relative",
            Self::None => "none",
        }
    }
    /// Parse one stable token (case-insensitive, surrounding whitespace
    /// ignored); an unknown token is refused, never defaulted.
    pub fn parse(token: &str) -> Option<Self> {
        match token.trim().to_ascii_lowercase().as_str() {
            "full" => Some(Self::Full),
            "relative" => Some(Self::Relative),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

/// Import-time metadata of one external reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalReference {
    /// The xref block name (the key in the database's reference map).
    pub name: String,
    /// The path exactly as it was read from the source file, before any
    /// trimming, folding or host resolution. Kept verbatim so a refusal can be
    /// diagnosed against the original spelling.
    pub raw_path: String,
    /// The lexically normalized path the importer accepted for this reference
    /// (the result of `cad_resources::check_xref_path`). It is **not** a
    /// filesystem-canonical path: the importer never canonicalizes, so a
    /// symlink or `..`-free relative spelling is recorded as folded. Provenance
    /// only; it is not a promise that the file still exists.
    pub resolved_path: Option<String>,
    /// Provenance: the block whose member entities are owned by this xref, when
    /// the importer materialized one.
    pub block: Option<BlockId>,
    /// Whether the source marked this attachment as an overlay (as opposed to a
    /// regular attachment).
    pub overlay: bool,
    /// Nesting depth: `0` for an attachment in the host drawing, `1` for an
    /// attachment inside a referenced drawing, and so on.
    pub depth: u32,
    /// What happened when the reference was (or was not) loaded.
    pub status: ExternalReferenceStatus,
    /// Stable code or host detail for a non-loaded status. Never localized
    /// prose: UI text is produced from the status and this code at the UI layer.
    pub reason: Option<String>,
    /// How the saved path is interpreted (minor 75). `None` means the row
    /// predates the field (or came from an importer that does not carry one)
    /// and keeps the legacy `Full` interpretation; the key is then omitted on
    /// save so an ordinary row keeps its lower minor and byte-identical shape.
    pub path_type: Option<XrefPathType>,
}

impl ExternalReference {
    /// The effective path type: an explicit value, or the legacy `Full`
    /// interpretation of a row without one.
    pub fn effective_path_type(&self) -> XrefPathType {
        self.path_type.unwrap_or(XrefPathType::Full)
    }
}
