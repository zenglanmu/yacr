#![allow(unused_imports, unused_macros)]
use super::*;

impl<'a> ImporterBuilder<'a> {
    /// Record each named `Partial` reason as one import diagnostic and return
    /// the verdict that carries them.
    ///
    /// Mirrors the MTEXT fold: `reported_reasons` keeps a mesh-heavy drawing
    /// from burying the report in thousands of identical diagnostics, while
    /// every entity still declares its own `Partial` reasons.
    pub(crate) fn named_partial(&mut self, code: &str, reasons: &[&str]) -> Completeness {
        for reason in reasons {
            if self.reported_reasons.insert((*reason).to_string()) {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: code.into(),
                    message: (*reason).to_string(),
                });
            }
        }
        Completeness::Partial(reasons.iter().map(|r| (*r).to_string()).collect())
    }

    pub(crate) fn proxy_geometry(
        &mut self,
        class_name: &str,
        entity: &EntityType,
        common: &EntityCommon,
        raw: Option<&[u8]>,
    ) -> (SemanticGeometry, Completeness) {
        let source = ProxySource {
            handle: format!("{:X}", common.handle.value()),
            class_name: class_name.to_string(),
            application: None,
            dwg_version: format!("{:?}", self.stats.source_version),
        };
        // acadrust 0.7.0's `EntityType::proxy_graphics_bytes()` selects the
        // saved proxy graphics of any class: an ACAD_PROXY_ENTITY keeps them
        // in `ExtendedEntityData::Proxy.graphics`, every other class in
        // `common.graphic_data`. The entity-saved proxy data wins when both
        // exist, and the bytes are replayed exactly once so the same cache is
        // never drawn twice (we mirror that order instead of reading
        // `common.graphic_data` alone, which dropped an ACAD_PROXY_ENTITY's
        // saved graphics).
        match entity.proxy_graphics_bytes() {
            Some(data) => match self.proxy.replay(&source, &data) {
                Ok(out) if !out.geometry.is_empty() => {
                    self.diagnostics.extend(out.diagnostics);
                    let completeness = out.completeness.clone();
                    // Keep *every* decoded fragment (audit B21): `.next()` used
                    // to silently drop all but the first proxy record. A single
                    // item stays itself; several become a `Compound`, which the
                    // representation layer draws one primitive at a time.
                    (proxy_geometry_compound(out.geometry), completeness)
                }
                Ok(out) => {
                    self.diagnostics.extend(out.diagnostics);
                    (
                        SemanticGeometry::Opaque {
                            type_key: class_name.to_string(),
                            version: 1,
                            payload: Vec::new(),
                        },
                        out.completeness,
                    )
                }
                Err(e) => {
                    self.diagnostics.push(Diagnostic {
                        object: None,
                        code: "import.proxy_error".into(),
                        message: format!("{class_name}: {e}"),
                    });
                    (
                        SemanticGeometry::Opaque {
                            type_key: class_name.to_string(),
                            version: 1,
                            payload: Vec::new(),
                        },
                        Completeness::Partial(vec!["proxy decode failed".into()]),
                    )
                }
            },
            None => {
                if let Some(raw) = raw {
                    let _ = self.proxy.inspect_raw_dwg(raw);
                }
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: "import.proxy_no_cache".into(),
                    message: format!(
                        "{class_name} has no proxy graphics cache; shown as a placeholder"
                    ),
                });
                (
                    SemanticGeometry::Opaque {
                        type_key: class_name.to_string(),
                        version: 1,
                        payload: Vec::new(),
                    },
                    Completeness::Missing(vec!["no proxy cache in the source drawing".into()]),
                )
            }
        }
    }

    pub(crate) fn style_id(&self, name: &str) -> StyleId {
        self.style_ids.get(name).copied().unwrap_or(StyleId(0))
    }

    /// Primary font file declared by a named text style, if any.
    pub(crate) fn style_font(&self, name: &str) -> Option<String> {
        self.style_fonts.get(&name.to_ascii_lowercase()).cloned()
    }
}
