#![allow(unused_imports, unused_macros)]
use super::*;

impl ConnectorRegistry {
    /// The one production registry: every reader and every export key.
    ///
    /// Cheap to build (a small vector of `&'static` entries), so a carrier may
    /// keep one for the process or build one per call site.
    pub fn builtin() -> Self {
        let connectors = vec![
            // The `.skp` header only says "SketchUp model"; the release and its
            // status ceiling are the adapter's answer.
            #[cfg(feature = "formats-skp")]
            FormatConnector {
                descriptor: &DESCRIPTOR_SKP,
                import: Some(ImportLane {
                    importer: &SKP,
                    probes: &[is_skp],
                }),
                exports: &[ExportLane {
                    format_id: "skp",
                    export: export_skp,
                }],
            },
            // DGN owns two probes: the fixed V7 ISFF header, and the V8 OLE
            // container the adapter tells apart by its `Dgn~H` root storage.
            // Both run before the RVT lane, which claims every other OLE file.
            #[cfg(feature = "formats-dgn")]
            FormatConnector {
                descriptor: &DESCRIPTOR_DGN,
                import: Some(ImportLane {
                    importer: &DGN,
                    probes: &[is_dgn, is_dgn_v8],
                }),
                // No writer in this build: `export("dgn")` is a named refusal.
                exports: &[],
            },
            // OLE is the one ambiguity: everything the DGN V8 probe did not
            // claim goes to the RVT adapter, which refuses families by name
            // rather than by suffix.
            #[cfg(feature = "formats-rvt")]
            FormatConnector {
                descriptor: &DESCRIPTOR_RVT,
                import: Some(ImportLane {
                    importer: &RVT,
                    probes: &[is_ole],
                }),
                exports: &[],
            },
            FormatConnector {
                descriptor: &DESCRIPTOR_DWG,
                import: Some(ImportLane {
                    importer: &*ACADRUST,
                    probes: &[is_dwg],
                }),
                exports: &[ExportLane {
                    format_id: "dwg",
                    export: export_dwg,
                }],
            },
            FormatConnector {
                descriptor: &DESCRIPTOR_DXF,
                import: Some(ImportLane {
                    importer: &*ACADRUST,
                    probes: &[is_dxf],
                }),
                exports: &[ExportLane {
                    format_id: "dxf",
                    export: export_dxf,
                }],
            },
            // IFC and STEP share the Part 21 container; `FILE_SCHEMA` is the
            // discriminator, so the STEP lane never sees IFC bytes.
            #[cfg(feature = "formats-ifc")]
            FormatConnector {
                descriptor: &DESCRIPTOR_IFC,
                import: Some(ImportLane {
                    importer: &IFC,
                    probes: &[is_ifc],
                }),
                exports: &[ExportLane {
                    format_id: "ifc",
                    export: export_ifc,
                }],
            },
            #[cfg(feature = "formats-step")]
            FormatConnector {
                descriptor: &DESCRIPTOR_STEP,
                import: Some(ImportLane {
                    importer: &STEP,
                    probes: &[is_step],
                }),
                exports: &[],
            },
            // glTF is self-identifying (GLB header, or a JSON object with the
            // `asset` block), so it runs before the magic-less mesh formats.
            #[cfg(feature = "formats-gltf")]
            FormatConnector {
                descriptor: &DESCRIPTOR_GLTF,
                import: Some(ImportLane {
                    importer: &GLTF,
                    probes: &[is_gltf],
                }),
                // Two containers of one connector (`glb` binary, `gltf` JSON
                // with an embedded base64 buffer).
                exports: &[
                    ExportLane {
                        format_id: "glb",
                        export: export_glb,
                    },
                    ExportLane {
                        format_id: "gltf",
                        export: export_gltf,
                    },
                ],
            },
            #[cfg(feature = "formats-mesh")]
            FormatConnector {
                descriptor: &DESCRIPTOR_STL,
                import: Some(ImportLane {
                    importer: &STL,
                    probes: &[is_stl],
                }),
                // Neutral mesh: `stl` and `stl-ascii` are two keys of the one
                // STL descriptor (binary vs. ASCII container).
                exports: &[
                    ExportLane {
                        format_id: "stl",
                        export: export_stl_binary,
                    },
                    ExportLane {
                        format_id: "stl-ascii",
                        export: export_stl_ascii,
                    },
                ],
            },
            #[cfg(feature = "formats-mesh")]
            FormatConnector {
                descriptor: &DESCRIPTOR_PLY,
                import: Some(ImportLane {
                    importer: &PLY,
                    probes: &[is_ply],
                }),
                exports: &[ExportLane {
                    format_id: "ply",
                    export: export_ply,
                }],
            },
            #[cfg(feature = "formats-mesh")]
            FormatConnector {
                descriptor: &DESCRIPTOR_OFF,
                import: Some(ImportLane {
                    importer: &OFF,
                    probes: &[is_off],
                }),
                exports: &[ExportLane {
                    format_id: "off",
                    export: export_off,
                }],
            },
            #[cfg(feature = "formats-mesh")]
            FormatConnector {
                descriptor: &DESCRIPTOR_OBJ,
                import: Some(ImportLane {
                    importer: &OBJ,
                    probes: &[is_obj],
                }),
                exports: &[ExportLane {
                    format_id: "obj",
                    export: export_obj,
                }],
            },
        ];
        ConnectorRegistry { connectors }
    }

    /// The first import lane that claims `bytes`, without importing them, and
    /// the descriptor it belongs to.
    ///
    /// Lanes are tried in connector order and each lane's probes in slice
    /// order, so the effective evaluation order is the flat historical one and
    /// the first `true` wins. This looks only at the bytes: a request is not an
    /// argument, so no limit is applied here and a `Some` is *not* an admission
    /// decision. **The caller must apply [`ImportRequest::limits`]
    /// `::max_file_bytes` before calling this**, because probes are bounded
    /// reads rather than header-only sniffs — the DGN V8 probe reads the OLE
    /// compound-file directory. The guard itself lives only in [`Self::import`],
    /// which refuses an over-limit OLE container before that probe runs.
    fn claim(&self, bytes: &[u8]) -> Option<(&'static dyn Importer, &'static ConnectorDescriptor)> {
        self.connectors.iter().find_map(|connector| {
            let lane = connector.import.as_ref()?;
            lane.probes
                .iter()
                .any(|probe| probe(bytes))
                .then_some((lane.importer, connector.descriptor))
        })
    }

    /// The first lane that claims `bytes`, without importing them.
    ///
    /// See [`Self::claim`] for the evaluation order and for the caller's
    /// `max_file_bytes` duty.
    pub fn route(&self, bytes: &[u8]) -> Option<&'static ConnectorDescriptor> {
        self.claim(bytes).map(|(_, descriptor)| descriptor)
    }

    /// Import `request.bytes` through the first lane that claims them.
    ///
    /// One probe parses rather than sniffs: the DGN V8 probe reads the OLE
    /// compound-file directory for its `Dgn~H` root storage. An over-limit OLE
    /// container is therefore refused **before** that probe runs, but only when
    /// an OLE lane is compiled in — a slim build lets the bytes fall through to
    /// the named [`absent_import_reason`] refusal instead. Every other lane keeps
    /// its adapter's own limit check (and its stable limit code), so this guard is
    /// deliberately narrow.
    ///
    /// Bytes no lane claims are answered in two honest ways: a format the shared
    /// detector still identifies (its probe is compiled out) is
    /// `unsupported-runtime: import.<id>`, and truly unidentifiable bytes are
    /// [`unclaimed_input`].
    pub fn import(
        &self,
        request: &ImportRequest,
        cancelled: &dyn Fn() -> bool,
        progress: &dyn ImportProgressSink,
    ) -> CadResult<ImportedDrawing> {
        #[cfg(any(feature = "formats-dgn", feature = "formats-rvt"))]
        if is_ole(&request.bytes) && request.bytes.len() > request.limits.max_file_bytes {
            return Err(CadError::InvalidInput(format!(
                "file is {} bytes, over the {} byte import limit",
                request.bytes.len(),
                request.limits.max_file_bytes
            )));
        }
        let Some((importer, _)) = self.claim(&request.bytes) else {
            // A compiled-out probe cannot claim bytes, so the shared detector is
            // the only honest source for "which format did this look like". It
            // never parses, and every arm it returns is a real format. The one
            // ambiguity it cannot resolve is OLE: splitting DGN V8 from RVT reads
            // the compound-file directory, which is the adapter's work, so those
            // bytes are named `import.ole`.
            let compiled: Vec<&str> = self
                .connectors
                .iter()
                .filter(|connector| connector.import.is_some())
                .map(|connector| connector.descriptor.id)
                .collect();
            if let Some(reason) = absent_import_reason(detect_format(&request.bytes), &compiled) {
                return Err(CadError::Unsupported(reason));
            }
            return Err(CadError::CorruptData(unclaimed_input().into()));
        };
        importer.import_with_progress(request, cancelled, progress)
    }

    /// Export `job` with the lane registered for `format_id`.
    ///
    /// Resolution order is fixed:
    ///
    /// 1. a registered export lane writes real bytes through its writer;
    /// 2. a compiled-in format (its descriptor is registered) with no writer
    ///    fails with `export.<id>.not_implemented: writer is not wired in this
    ///    build`;
    /// 3. a known key with no compiled lane fails with
    ///    `unsupported-runtime: export.<id>`;
    /// 4. anything else is `export.unknown_format`.
    ///
    /// A key is registered **iff** its descriptor declares
    /// [`ExportCapability`](cad_connector_core::ExportCapability) and the call
    /// produces bytes; no key silently writes nothing and no descriptor
    /// advertises a writer this build does not have. Step 3 is what keeps a slim
    /// build from reporting STEP/DGN/RVT as if the product had never heard of
    /// them.
    pub fn export(
        &self,
        format_id: &str,
        job: &ExportJob<'_>,
        settings: &ExportSettings,
    ) -> CadResult<ExportOutput> {
        for connector in &self.connectors {
            for lane in connector.exports {
                if lane.format_id == format_id {
                    return (lane.export)(lane.format_id, job, settings);
                }
            }
        }
        if self
            .connectors
            .iter()
            .any(|connector| connector.descriptor.id == format_id)
        {
            return Err(CadError::Unsupported(format!(
                "export.{format_id}.not_implemented: writer is not wired in this build"
            )));
        }
        let compiled: Vec<&str> = self
            .connectors
            .iter()
            .flat_map(|connector| connector.exports.iter().map(|lane| lane.format_id))
            .collect();
        if let Some(reason) = absent_export_reason(format_id, &compiled) {
            return Err(CadError::Unsupported(reason));
        }
        Err(CadError::Unsupported(format!(
            "export.unknown_format: {format_id}"
        )))
    }

    /// Every registered descriptor, once each, in connector order.
    ///
    /// Connector order is the import-probe order (DGN's two probes live on one
    /// entry), and every connector declares an import lane, so this is also the
    /// set of formats the build can be asked about.
    pub fn descriptors(&self) -> impl Iterator<Item = &'static ConnectorDescriptor> + '_ {
        self.connectors.iter().map(|connector| connector.descriptor)
    }

    /// The descriptor registered under `id`, when the registry knows it.
    ///
    /// Resolves every export key (including `"stl-ascii"`, which has no
    /// descriptor of its own and resolves to the STL descriptor) and every
    /// connector id, so a caller can ask about any id it can pass to
    /// [`Self::export`].
    pub fn descriptor(&self, id: &str) -> Option<&'static ConnectorDescriptor> {
        for connector in &self.connectors {
            if connector.exports.iter().any(|lane| lane.format_id == id) {
                return Some(connector.descriptor);
            }
        }
        self.connectors
            .iter()
            .find(|connector| connector.descriptor.id == id)
            .map(|connector| connector.descriptor)
    }

    /// Project one import report's connector id onto the `openedSource` block
    /// (ADR-0041 D5).
    ///
    /// `None` for **no** connector (blank/New, a native `.ymodel` open, an
    /// importer called directly) and for every [`SpecVisibility::Public`]
    /// format: the wire object exists only for a reverse-engineered source, so
    /// a public connector must never produce it. An unknown id is likewise
    /// `None` — this maps only what the registry actually declares, never a
    /// guess from the file name.
    pub fn opened_source(&self, connector: Option<&str>) -> Option<OpenedSource> {
        let descriptor = self.descriptor(connector?)?;
        if descriptor.spec != SpecVisibility::ReverseEngineered {
            return None;
        }
        Some(OpenedSource {
            connector: descriptor.id,
            spec: descriptor.spec,
            can_write: descriptor.export.is_some(),
            experimental: descriptor
                .export
                .map(|export| export.experimental)
                .unwrap_or(false),
        })
    }
}
/// The `openedSource` projection for a document's import report.
///
/// Resolves against the one production registry, so a host never builds a
/// second table just to describe its source. Building the registry is cheap
/// (small vectors of `&'static` entries), and this runs once per publish/read.
pub fn opened_source(connector: Option<&str>) -> Option<OpenedSource> {
    ConnectorRegistry::builtin().opened_source(connector)
}
impl Default for ConnectorRegistry {
    fn default() -> Self {
        Self::builtin()
    }
}

// Probes. Each one is a bounded header read through the shared detector, so the
// registry and `detect_format` cannot drift into two different answers.
#[cfg(feature = "formats-skp")]
pub(crate) fn is_skp(bytes: &[u8]) -> bool {
    matches!(detect_format(bytes), DrawingFormat::Skp)
}
#[cfg(feature = "formats-dgn")]
pub(crate) fn is_dgn(bytes: &[u8]) -> bool {
    matches!(detect_format(bytes), DrawingFormat::Dgn)
}
/// The OLE container probe: the RVT lane's claim, the DGN V8 discriminator and
/// the size guard all share it.
#[cfg(any(feature = "formats-dgn", feature = "formats-rvt"))]
pub(crate) fn is_ole(bytes: &[u8]) -> bool {
    matches!(detect_format(bytes), DrawingFormat::Ole)
}
/// The DGN V8 lane: an OLE container whose compound-file directory carries the
/// `Dgn~H` root storage. It must run before the RVT lane.
#[cfg(feature = "formats-dgn")]
pub(crate) fn is_dgn_v8(bytes: &[u8]) -> bool {
    is_ole(bytes) && DgnImporter::sniff(bytes)
}
pub(crate) fn is_dwg(bytes: &[u8]) -> bool {
    matches!(detect_format(bytes), DrawingFormat::Dwg)
}
pub(crate) fn is_dxf(bytes: &[u8]) -> bool {
    matches!(detect_format(bytes), DrawingFormat::Dxf)
}
#[cfg(feature = "formats-ifc")]
pub(crate) fn is_ifc(bytes: &[u8]) -> bool {
    matches!(detect_format(bytes), DrawingFormat::Ifc)
}
