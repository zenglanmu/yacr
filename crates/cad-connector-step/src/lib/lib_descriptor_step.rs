#![allow(unused_imports, unused_macros)]
use super::*;

/// The STEP connector descriptor (ISO 10303-21 AP203/AP214/AP242).
///
/// Owned by this crate: the reader implements the format, so the descriptor
/// lives next to it and `cad-app` only wires it into the registry.
///
/// There is **no** writer, so `export` is `None`; an export attempt is the
/// registry's named `export.step.not_implemented` refusal, never an empty
/// success. `spec` is [`SpecVisibility::Public`]: ISO 10303-21 is a published
/// standard (this module's header and `THIRD_PARTY_NOTICES.md`:32-33).
pub const DESCRIPTOR_STEP: ConnectorDescriptor = ConnectorDescriptor {
    id: "step",
    name_key: "connector.step.name",
    extensions: &["step", "stp"],
    spec: SpecVisibility::Public,
    import: Some(ImportCapability {
        versions: "AP203/AP214/AP242",
        container: "step",
    }),
    export: None,
    declared_classes: &[],
};
