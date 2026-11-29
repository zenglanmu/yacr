#![allow(unused_imports, unused_macros)]
use super::*;

impl Default for Transform3 {
    fn default() -> Self {
        Self::identity()
    }
}
impl Default for Registration {
    fn default() -> Self {
        Registration {
            type_key: String::new(),
            version: 1,
            priority: 0,
            entity_types: Vec::new(),
            capabilities: Vec::new(),
        }
    }
}
impl TaskStamp {
    pub fn new(document: DocumentId, generation: u64) -> Self {
        TaskStamp {
            document,
            generation,
            object_revision: Revision(0),
            dependency_version: 0,
            configuration_version: 0,
        }
    }
}
impl SpaceId {
    pub fn is_model(&self) -> bool {
        matches!(self, SpaceId::Model)
    }
}
impl DocumentIdentity {
    /// Short human-facing identity for diagnostics.
    pub fn short(&self) -> String {
        match self {
            DocumentIdentity::Temporary(id) => format!("tmp-{id:032x}"),
            DocumentIdentity::Sha256(bytes) => {
                let mut s = String::with_capacity(16);
                for b in bytes.iter().take(8) {
                    s.push_str(&format!("{b:02x}"));
                }
                s
            }
        }
    }
}
impl Mesh {
    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }
}
