
/// Stable failure markers.
///
/// These strings, not process exit codes, are the contract: wasm and browser
/// carriers have no exit status, and the desktop hosts only map these onto
/// exit code 8. Callers must match on the marker.
pub mod markers {
    /// `manifest.format.read` is not [`super::FORMAT_READ`] (an equality gate:
    /// the archive uses an entry codec this build does not read).
    pub const UNSUPPORTED_VERSION: &str = "ymodel.unsupported_version";
    /// `manifest.format.minor` is newer than [`super::FORMAT_MINOR`].
    pub const UNSUPPORTED_MINOR: &str = "ymodel.unsupported_minor";
    /// A foreign (never-modelled) entry could not be preserved.
    pub const FOREIGN_ENTRIES_UNREADABLE: &str = "ymodel.foreign_entries_unreadable";
    /// The archive is malformed: missing entry, bad hash, bad size, bad JSON.
    pub const INVALID_DOCUMENT: &str = "ymodel.invalid_document";
    /// A model key has no id this format can read back, so a save would write an
    /// entry its own reader rejects.
    ///
    /// Sequence 0 belongs to model space: [`super::ModelKey::from_persistent`]
    /// refuses a `PaperModel`/`BlockModel` id with sequence 0, which is exactly
    /// what `Paper(LayoutId(0))`/`Block(BlockId(0))` encode. The writer refuses
    /// such a snapshot up front (defense in depth: the allocators never issue 0)
    /// instead of producing an `elements/…` or `tables/models.json` row no build
    /// can decode. The detail names the entry path and the offending key.
    pub const UNREPRESENTABLE_MODEL: &str = "ymodel.unrepresentable_model";
    /// The file on disk changed since it was opened (`sha256`/`mtime` drift).
    pub const CONFLICT: &str = "ymodel.conflict";
    /// Writing would exceed the carrier's serialization budget.
    pub const PERSISTENCE_TOO_LARGE: &str = "web.persistence_too_large";
    /// A resource key names a kind/extension this build cannot model
    /// (ADR-0040 D1/D12).
    pub const RESOURCE_UNSUPPORTED_KIND: &str = "resource.unsupported_kind";
    /// A caller computed a resource key that does not name the bytes it hands in
    /// (ADR-0040 D1/D12): a collector bug, not a malformed document.
    pub const RESOURCE_INVALID_KEY: &str = "resource.invalid_key";
    /// Two distinct keys claim one logical resource name (ADR-0040 D4/D12).
    pub const RESOURCE_NAME_CONFLICT: &str = "resource.name_conflict";
    /// A resource could not be collected or read (ADR-0040 D9/D12).
    pub const RESOURCE_UNAVAILABLE: &str = "resource.unavailable";
    /// One collected resource exceeds the per-entry budget (ADR-0040 D10).
    pub const RESOURCE_BUDGET_ENTRY: &str = "resource.budget.entry";
    /// The collected resources exceed the total budget (ADR-0040 D10).
    pub const RESOURCE_BUDGET_TOTAL: &str = "resource.budget.total";
    /// A previous archive holds different bytes at a modelled resource path
    /// (ADR-0040 D8): the collision is refused instead of silently overwritten.
    pub const RESOURCE_CONFLICT: &str = "resource.conflict";
    /// A recovery archive dropped embedded resources (ADR-0040 D11).
    pub const RECOVERY_RESOURCES_OMITTED: &str = "recovery.resources_omitted";
}

/// Exit code the CLI and `native-below` hosts map [`markers`] onto.
///
/// Carriers without a process exit status (wasm, browser) report the marker
/// instead; this constant exists so the native mapping is written once.
pub const EXIT_CODE_UNSUPPORTED: i32 = 8;
