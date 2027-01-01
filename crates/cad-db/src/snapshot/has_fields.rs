impl DocumentSnapshot {
    /// Whether this document carries dynamic text field rows
    /// (`tables/fields.json`, minor 72).
    ///
    /// The writer omits an empty table, so a present non-empty row set is the
    /// only evidence of the tier; a document without fields never pays the
    /// minor-72 gate.
    pub fn has_fields(&self) -> bool {
        self.tables
            .get(TableKind::Fields)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any `tables/fields.json` row names a non-plain-entity host: an
    /// `ATTDEF` default value, a `TABLE` cell or an `INSERT` attribute value
    /// (`.ymodel` minor 120).
    ///
    /// Those rows carry the `host` key that a pre-120 reader refuses
    /// as an unknown row key, so the writer stamps 120 and the read gate
    /// refuses a lower-minor archive carrying one. Plain `TEXT`/`MTEXT`
    /// entity-host rows omit the key and keep their original minor-72 payload.
    pub fn has_field_host_rows(&self) -> bool {
        self.tables
            .get(TableKind::Fields)
            .is_some_and(|rows| rows.iter().any(|row| row.get("host").is_some()))
    }

    /// Whether any `tables/fields.json` row carries a field with nested child
    /// fields (`children` on a field object, `.ymodel` minor 125): an
    /// `AcExpr` field's modeled operand fields (and their own operands).
    ///
    /// A pre-125 reader refuses the unknown field key, so the writer stamps
    /// 125 and the read gate refuses a lower-minor archive carrying one. A row
    /// without nested children omits `children` and keeps its older payload.
    pub fn has_field_nested_children(&self) -> bool {
        fn field_has_children(field: &serde_json::Value) -> bool {
            let Some(object) = field.as_object() else {
                return false;
            };
            match object.get("children") {
                Some(children) => children
                    .as_array()
                    .is_some_and(|entries| !entries.is_empty()),
                None => false,
            }
        }
        self.tables.get(TableKind::Fields).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("fields")
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|fields| fields.iter().any(field_has_children))
            })
        })
    }

    /// Whether any `tables/fields.json` field object (a direct child or a
    /// nested child) carries resolved object references (`object_refs`,
    /// `.ymodel` minor 130): the field's `%<\_ObjIdx N>%` targets resolved to
    /// imported entities (for the supported cross-table `AcExpr` form, target
    /// `TABLE` entity ids).
    ///
    /// The writer emits `object_refs` only when non-empty, so a field without
    /// references keeps its older payload and lower minor. A pre-130 reader
    /// refuses the unknown field key instead of dropping the references, so
    /// the writer stamps 130 and the read gate refuses a lower-minor archive
    /// carrying one.
    pub fn has_field_object_refs(&self) -> bool {
        fn field_has_refs(field: &serde_json::Value) -> bool {
            let Some(object) = field.as_object() else {
                return false;
            };
            if object
                .get("object_refs")
                .and_then(serde_json::Value::as_array)
                .is_some_and(|refs| !refs.is_empty())
            {
                return true;
            }
            object
                .get("children")
                .and_then(serde_json::Value::as_array)
                .is_some_and(|children| children.iter().any(field_has_refs))
        }
        self.tables.get(TableKind::Fields).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("fields")
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|fields| fields.iter().any(field_has_refs))
            })
        })
    }

    /// Whether both snapshots carry byte-identical textures and resources.
    ///
    /// `PartialEq` deliberately compares only keys and lengths (see above); a
    /// round-trip test that wants to prove the bytes survived calls this.
    pub fn bytes_equal(&self, other: &DocumentSnapshot) -> bool {
        binary_contents_match(&self.textures, &other.textures)
            && binary_contents_match(&self.resources, &other.resources)
    }

    /// Whether this document carries BIM data (ADR-0042 D6).
    ///
    /// The store needs this to pick `manifest.format.minor` but must not know
    /// the `bim` element field or the definition/relation tables by name (D6:
    /// `has_bim` lives here, not in `cad-store-zip`). It is true when either BIM
    /// table is present **or** any element payload carries a `bim` block — an
    /// element can hold source/category/psets without referencing a definition,
    /// and writing that document at minor 5 would let an older build refuse it
    /// for a reason that no longer describes its content.
    ///
    /// The element scan reads the payload key the element codec writes; it is
    /// the one place outside the codec that names it, and it is still inside
    /// `cad-db` where the shape is defined. The relation table (ADR-0042 D3
    /// tail) counts as BIM data too: it only exists when edges were stored.
    pub fn has_bim(&self) -> bool {
        self.tables.get(TableKind::BimDefinitions).is_some()
            || self.tables.get(TableKind::BimRelations).is_some()
            || self
                .shards
                .iter()
                .flat_map(|shard| shard.elements.iter())
                .any(|element| element.payload.get("bim").is_some())
    }

    /// Whether any named view or scene carries a plan view range
    /// (`view_range`, minor 60).
    pub fn has_view_range(&self) -> bool {
        [TableKind::Views, TableKind::Scenes].iter().any(|kind| {
            self.tables
                .get(*kind)
                .is_some_and(|rows| rows.iter().any(|row| row.get("view_range").is_some()))
        })
    }

    /// Whether any named view carries a session-hidden snapshot
    /// (`hidden` in `tables/views.json`, minor 61).
    ///
    /// The writer omits the key for a pre-61 row, so a present key is the only
    /// evidence of the tier. Scene rows are **not** included here: their
    /// `hidden` key is the older minor-31 scene snapshot.
    pub fn has_view_hidden(&self) -> bool {
        self.tables
            .get(TableKind::Views)
            .is_some_and(|rows| rows.iter().any(|row| row.get("hidden").is_some()))
    }

    /// Whether this document carries imported source views/sheets/viewports
    /// (`tables/source-views.json`, minor 58).
    pub fn has_source_surfaces(&self) -> bool {
        self.tables.get(TableKind::SourceSurfaces).is_some()
    }

    /// Whether any imported source row carries a derived camera/work plane
    /// (`view`, minor 59).
    ///
    /// A minor-58 reader refuses the unknown field, so a document with a
    /// restorable plan/section source view must be stamped above the
    /// metadata-only source tier.
    pub fn has_source_view_cameras(&self) -> bool {
        self.tables
            .get(TableKind::SourceSurfaces)
            .is_some_and(|rows| {
                rows.iter()
                    .any(|row| row.get("view").is_some_and(|v| !v.is_null()))
            })
    }

    /// Whether this document carries any parameter data (ADR-0043 D11).
    ///
    /// True when the parameter table is present — even an empty one, because the
    /// writer emits the entry whenever the snapshot holds it and a minor-7
    /// reader refuses a table path it does not model — **or** any element row
    /// carries a `params` block. The store asks this instead of naming the
    /// table path (the same split as [`Self::has_bim`]).
    pub fn has_params(&self) -> bool {
        self.tables.get(TableKind::Parameters).is_some()
            || self
                .shards
                .iter()
                .flat_map(|shard| shard.elements.iter())
                .any(|element| element.payload.get("params").is_some())
    }

    /// Whether this document uses a P1-only expression node (ADR-0043 P1).
    ///
    /// P1 adds `neg`/`pow`/`fn`/`if` tags to the parameter grammar. A minor-8
    /// reader refuses an unknown tag as `ymodel.invalid_document`, which is a
    /// hard failure rather than the version refusal `unsupported_minor`; the
    /// writer therefore stamps the P1 tier per document. The check walks the
    /// encoded rows/blocks because a [`DocumentSnapshot`] is bytes, not a
    /// [`cad_domain::param::ParamTable`].
    pub fn has_p1_params(&self) -> bool {
        let table_uses_p1 = self.tables.get(TableKind::Parameters).is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("expr").is_some_and(uses_p1_tag))
        });
        table_uses_p1
            || self
                .shards
                .iter()
                .flat_map(|shard| shard.elements.iter())
                .any(|element| element.payload.get("params").is_some_and(uses_p1_tag))
    }

    /// Whether this document carries a configuration overlay (ADR-0043 P1).
    pub fn has_configurations(&self) -> bool {
        self.tables.get(TableKind::Configurations).is_some()
    }

    /// Whether this document carries feature definitions (ADR-0043 P2).
    pub fn has_features(&self) -> bool {
        self.tables.get(TableKind::Features).is_some()
    }

    /// Whether this document carries in-context relations (ADR-0043 P3).
    pub fn has_relations(&self) -> bool {
        self.tables.get(TableKind::Relations).is_some()
    }

    /// Whether any `cad:Text` element carries the `mirrored` bit (minor 15).
    ///
    /// This is the version-tier probe for the `MIRRTEXT=1` glyph flag: the
    /// writer omits the key when false, so an ordinary document never pays the
    /// minor-15 gate. It is element-payload data (not a table), so it coexists
    /// with every other tier and simply selects the newest one.
    pub fn has_mirrored_text(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| shard.elements.iter())
            .any(|element| {
                let Some(geometry) = element.payload.get("geometry") else {
                    return false;
                };
                geometry.get("class").and_then(|class| class.as_str()) == Some("cad:Text")
                    && geometry
                        .get("mirrored")
                        .and_then(|value| value.as_bool())
                        .unwrap_or(false)
            })
    }

    /// Whether this document carries persisted entity groups.
    ///
    /// True when the group table is present, even an empty one: the writer emits
    /// the entry whenever the snapshot holds it and a pre-minor-16 reader refuses
    /// a table path it does not model. The store asks this instead of naming the
    /// table path (the same split as [`Self::has_bim`]).
    pub fn has_groups(&self) -> bool {
        self.tables.get(TableKind::Groups).is_some()
    }

    /// Whether this document carries block attributes (ADR-0055).
    ///
    /// True when any element payload is an `ATTDEF`
    /// (`cad:AttributeDefinition`) **or** any `cad:Insert` carries a non-empty
    /// `attributes` array. Both are element-payload data, so there is no table
    /// path to test and no header flag: the store asks this predicate instead of
    /// naming the geometry class or the insert field (the same split as
    /// [`Self::has_bim`]).
    ///
    /// An empty `attributes` array is never written (the writer omits the key),
    /// so a present array is always evidence of at least one value.
    pub fn has_block_attributes(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| shard.elements.iter())
            .any(|element| {
                let Some(geometry) = element.payload.get("geometry") else {
                    return false;
                };
                match geometry.get("class").and_then(|class| class.as_str()) {
                    Some("cad:AttributeDefinition") => true,
                    Some("cad:Insert") => geometry
                        .get("attributes")
                        .and_then(|values| values.as_array())
                        .is_some_and(|values| !values.is_empty()),
                    _ => false,
                }
            })
    }

    /// Whether any attribute text carries a minor-68 generation flag
    /// (`backwards` or `upside_down` on an `ATTDEF` or `INSERT` value text).
    ///
    /// The writer omits both keys at their default (`false`), so a document
    /// with ordinary attributes keeps its minor-14 payload and lower minor. A
    /// present `true` is the only evidence of the tier: a pre-68 reader refuses
    /// the unknown text field instead of drawing the run unmirrored.
    pub fn has_attribute_text_generation(&self) -> bool {
        fn text_has_generation(value: Option<&serde_json::Value>) -> bool {
            let Some(text) = value else {
                return false;
            };
            ["backwards", "upside_down"].iter().any(|key| {
                text.get(*key)
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false)
            })
        }
        self.shards
            .iter()
            .flat_map(|shard| shard.elements.iter())
            .any(|element| {
                let Some(geometry) = element.payload.get("geometry") else {
                    return false;
                };
                match geometry.get("class").and_then(serde_json::Value::as_str) {
                    Some("cad:AttributeDefinition") => text_has_generation(geometry.get("text")),
                    Some("cad:Insert") => geometry
                        .get("attributes")
                        .and_then(serde_json::Value::as_array)
                        .is_some_and(|values| {
                            values
                                .iter()
                                .any(|value| text_has_generation(value.get("text")))
                        }),
                    _ => false,
                }
            })
    }

    /// Whether any attribute definition or value carries the minor-74
    /// `multiple_lines` flag (`ATTDEF` or an `INSERT`'s value flags).
    ///
    /// The writer omits the key at its default (`false`), so a single-line
    /// attribute keeps its pre-74 payload and lower minor. A present `true` is
    /// the only evidence of the tier: a pre-74 reader refuses the unknown flag
    /// key instead of silently collapsing a multi-line attribute to one line.
    pub fn has_attdef_multiline(&self) -> bool {
        fn flags_are_multiline(value: Option<&serde_json::Value>) -> bool {
            value
                .and_then(|flags| flags.get("multiple_lines"))
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false)
        }
        self.shards
            .iter()
            .flat_map(|shard| shard.elements.iter())
            .any(|element| {
                let Some(geometry) = element.payload.get("geometry") else {
                    return false;
                };
                match geometry.get("class").and_then(serde_json::Value::as_str) {
                    Some("cad:AttributeDefinition") => flags_are_multiline(geometry.get("flags")),
                    Some("cad:Insert") => geometry
                        .get("attributes")
                        .and_then(serde_json::Value::as_array)
                        .is_some_and(|values| {
                            values
                                .iter()
                                .any(|value| flags_are_multiline(value.get("flags")))
                        }),
                    _ => false,
                }
            })
    }

    /// Whether this document carries persisted named views (`tables/views.json`,
    /// minor 18).
    ///
    /// The writer emits the table only when it holds a row, so a present table is
    /// evidence of at least one view; an ordinary document stays at the minor its
    /// other features imply.
    pub fn has_named_views(&self) -> bool {
        self.tables
            .get(TableKind::Views)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries document materials (`tables/materials.json`,
    /// minor 19).
    ///
    /// The writer emits the table only when the document holds a material, so a
    /// present table is evidence of at least one row.
    pub fn has_materials(&self) -> bool {
        self.tables
            .get(TableKind::Materials)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any material row carries a texture key (`tables/materials.json`,
    /// minor 55).
    ///
    /// The writer omits `texture` for a flat material, so a plain material
    /// document keeps its lower tier; a present key is the only evidence of the
    /// tier.
    pub fn has_material_textures(&self) -> bool {
        self.tables
            .get(TableKind::Materials)
            .is_some_and(|rows| rows.iter().any(|row| row.get("texture").is_some()))
    }

    /// Whether this document carries display settings (`tables/display.json`,
    /// minor 22).
    pub fn has_display_settings(&self) -> bool {
        self.tables
            .get(TableKind::Display)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries a point-cloud entity or resource
    /// (`.ymodel` minor 62).
    ///
    /// True when any element payload is a `cad:PointCloud` (top-level or nested
    /// in a compound/display list), when `tables/resources.json` has a
    /// `pointcloud` row, or when the snapshot maps a [`BundledKind::PointCloud`]
    /// payload. Both the element class and the resource token are new at minor
    /// 62, so either raises the tier and a pre-62 reader refuses the archive
    /// instead of failing to decode the unknown token.
    pub fn has_point_cloud(&self) -> bool {
        fn contains_pointcloud_class(value: &serde_json::Value) -> bool {
            match value {
                serde_json::Value::Object(map) => {
                    map.get("class").and_then(serde_json::Value::as_str) == Some("cad:PointCloud")
                        || map.values().any(contains_pointcloud_class)
                }
                serde_json::Value::Array(items) => items.iter().any(contains_pointcloud_class),
                _ => false,
            }
        }
        let elements = self
            .shards
            .iter()
            .flat_map(|shard| shard.elements.iter())
            .any(|element| contains_pointcloud_class(&element.payload));
        let resource_rows = self.tables.get(TableKind::Resources).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("kind").and_then(serde_json::Value::as_str) == Some("pointcloud")
            })
        });
        let resource_payloads = self
            .resources
            .keys()
            .chain(self.resource_names.keys())
            .any(|(kind, _)| *kind == BundledKind::PointCloud);
        elements || resource_rows || resource_payloads
    }

    /// Whether any layout viewport row carries a minor-63 field (`frame`,
    /// `source_handle`, `locked` or `hide_plot`).
    ///
    /// The writer omits every one of those keys when it holds its legacy
    /// default, so a pre-63 document never pays the minor-63 gate and keeps the
    /// exact bytes it had. A present key is the only evidence of the tier: a
    /// minor-62 reader would refuse the unknown viewport field instead of
    /// dropping the frame link or the hide-plot flag.
    pub fn has_viewport_frames(&self) -> bool {
        self.tables.get(TableKind::Layouts).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("viewports")
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|viewports| {
                        viewports.iter().any(|viewport| {
                            ["frame", "source_handle", "locked", "hide_plot"]
                                .iter()
                                .any(|key| viewport.get(*key).is_some())
                        })
                    })
            })
        })
    }

    /// Whether the document carries a minor-67 viewport P2 field: a viewport
    /// row with `off: true`, or a drawing-header `maxactvp` value.
    ///
    /// The writer omits `off` at its default (`false`) and omits `maxactvp` at
    /// its default (`64`), so a document without either feature keeps its lower
    /// minor and byte-identical layout/header rows. A present key is the only
    /// evidence of the tier; a pre-67 reader refuses the archive at the version
    /// gate instead of dropping the display state.
    pub fn has_viewport_p2(&self) -> bool {
        let layout_off = self.tables.get(TableKind::Layouts).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("viewports")
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|viewports| {
                        viewports
                            .iter()
                            .any(|viewport| viewport.get("off").is_some())
                    })
            })
        });
        let maxactvp = self
            .header
            .variables
            .get("maxactvp")
            .is_some_and(|value| !value.is_null());
        layout_off || maxactvp
    }

    /// Whether any element geometry is a `cad:Hatch` carrying the minor-64
    /// `assoc` record (boundary association paths).
    ///
    /// The writer omits `assoc` on a non-associative hatch, so an ordinary
    /// hatch keeps its lower minor and byte-identical payload. A present non-null
    /// `assoc` on a `cad:Hatch` geometry (top-level or inside a compound) is the
    /// evidence of the tier, and a pre-64 reader refuses the unknown field instead
    /// of dropping the association.
    pub fn has_hatch_assoc(&self) -> bool {
        fn hit(value: &serde_json::Value) -> bool {
            match value {
                serde_json::Value::Object(map) => {
                    if map.get("class").and_then(serde_json::Value::as_str) == Some("cad:Hatch") {
                        return map.get("assoc").is_some_and(|value| !value.is_null());
                    }
                    map.values().any(hit)
                }
                serde_json::Value::Array(items) => items.iter().any(hit),
                _ => false,
            }
        }
        self.shards
            .iter()
            .flat_map(|shard| shard.elements.iter())
            .any(|element| hit(&element.payload))
    }

    /// Whether any `cad:Table` cell carries the minor-65 `format` or `state`
    /// field (a cell data-format triple or a cell state byte).
    ///
    /// The writer omits both keys when they hold their pre-format defaults
    /// (`General`/`Unitless`/empty and state `0`), so an ordinary table keeps its
    /// exact pre-65 payload and lower minor. A present key on any cell of a
    /// `cad:Table` geometry (top-level or nested) is the evidence of the tier,
    /// and a pre-65 reader refuses the unknown cell field instead of dropping the
    /// format or the lock state.
    pub fn has_table_cell_format_state(&self) -> bool {
        fn cell_has(value: &serde_json::Value) -> bool {
            value.as_object().is_some_and(|cell| {
                cell.get("format").is_some_and(|value| !value.is_null())
                    || cell
                        .get("state")
                        .and_then(serde_json::Value::as_u64)
                        .is_some_and(|state| state != 0)
            })
        }
        fn table_has(value: &serde_json::Value) -> bool {
            let Some(object) = value.as_object() else {
                return false;
            };
            if object.get("class").and_then(serde_json::Value::as_str) == Some("cad:Table") {
                return object
                    .get("rows")
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|rows| {
                        rows.iter().any(|row| {
                            row.get("cells")
                                .and_then(serde_json::Value::as_array)
                                .is_some_and(|cells| cells.iter().any(cell_has))
                        })
                    });
            }
            object.values().any(table_has)
        }
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| table_has(&element.payload))
    }
}
