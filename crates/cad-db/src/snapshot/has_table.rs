impl DocumentSnapshot {
    /// Whether any `cad:Table` style snapshot carries a minor-69 field: a
    /// non-default table `direction` (`up`) or a row-level `format` triple
    /// (`data_row_format` on the style, or `format` on a title/header row).
    ///
    /// The writer omits each key at its default (`Down`, `General`/`Unitless`/
    /// empty), so an ordinary table keeps its exact pre-69 payload and lower
    /// minor. A present non-null key is the evidence of the tier, and a pre-69
    /// reader refuses the unknown field instead of ignoring the direction or
    /// the row format.
    pub fn has_table_style_fields(&self) -> bool {
        fn row_has_format(row: &serde_json::Value) -> bool {
            row.as_object()
                .is_some_and(|row| row.get("format").is_some_and(|value| !value.is_null()))
        }
        fn style_has_fields(style: &serde_json::Value) -> bool {
            let Some(object) = style.as_object() else {
                return false;
            };
            let direction = object.get("direction").is_some_and(|value| {
                value
                    .as_str()
                    .is_some_and(|token| !token.eq_ignore_ascii_case("down"))
            });
            let data_format = object
                .get("data_row_format")
                .is_some_and(|value| !value.is_null());
            let row_format = ["title_row", "header_row"]
                .iter()
                .any(|key| object.get(*key).is_some_and(row_has_format));
            direction || data_format || row_format
        }
        fn table_has(value: &serde_json::Value) -> bool {
            let Some(object) = value.as_object() else {
                return false;
            };
            if object.get("class").and_then(serde_json::Value::as_str) == Some("cad:Table") {
                return object.get("style").is_some_and(style_has_fields);
            }
            object.values().any(table_has)
        }
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| table_has(&element.payload))
    }

    /// Whether any `MLEADERSTYLE` row carries one of the 22 minor-70 extended
    /// fields (the Modify-dialog columns).
    ///
    /// The writer omits each key at its `standard_metric` default, so a present
    /// key is the evidence of the tier. A pre-70 reader refuses any unknown
    /// row key, so a lower-minor archive that carries one is refused instead of
    /// silently losing the stored value.
    pub fn has_mleader_style_extended(&self) -> bool {
        const EXTENDED_KEYS: [&str; 22] = [
            "leader_color",
            "leader_linetype",
            "leader_lineweight",
            "arrowhead_block",
            "break_size",
            "max_leader_points",
            "first_segment_angle",
            "second_segment_angle",
            "enable_landing",
            "annotative",
            "scale_factor",
            "default_text",
            "text_color",
            "text_always_left",
            "text_frame",
            "right_attachment",
            "top_attachment",
            "bottom_attachment",
            "block_name",
            "block_connection",
            "block_color",
            "block_scale",
        ];
        self.tables
            .get(TableKind::MLeaderStyles)
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    EXTENDED_KEYS
                        .iter()
                        .any(|key| row.get(*key).is_some_and(|value| !value.is_null()))
                })
            })
    }

    /// Whether any `DIMSTYLE` row carries one of the 12 minor-71 Batch A1
    /// fields (fixed-length extension lines, radius jog angle, text fill,
    /// text direction, fit options and angular units).
    ///
    /// The writer omits each key at its `standard_metric` default, so a present
    /// key is the evidence of the tier. A pre-71 reader refuses any unknown
    /// row key, so a lower-minor archive carrying one is refused instead of
    /// silently losing the stored value.
    pub fn has_dim_style_a1(&self) -> bool {
        const A1_KEYS: [&str; 12] = [
            "fixed_length_ext",
            "fixed_length_ext_length",
            "radius_jog_angle",
            "text_fill",
            "text_fill_color",
            "text_direction",
            "suppress_outside_arrows",
            "text_move",
            "place_text_manually",
            "angular_unit_format",
            "angular_decimals",
            "angular_zero_suppression",
        ];
        self.tables.get(TableKind::DimStyles).is_some_and(|rows| {
            rows.iter().any(|row| {
                A1_KEYS
                    .iter()
                    .any(|key| row.get(*key).is_some_and(|value| !value.is_null()))
            })
        })
    }

    /// Whether any `DIMSTYLE` row carries one of the 16 minor-73 Batch A2
    /// stored-only fields (Alternate Units and Tolerances).
    ///
    /// The writer omits each key at its `standard_metric` default, so a present
    /// key is the evidence of the tier. A pre-73 reader refuses any unknown
    /// row key, so a lower-minor archive carrying one is refused instead of
    /// silently losing the stored value.
    pub fn has_dim_style_a2(&self) -> bool {
        const A2_KEYS: [&str; 16] = [
            "display_alternate_units",
            "alt_unit_format",
            "alt_decimals",
            "alt_multiplier",
            "alt_round",
            "alt_post",
            "alt_zero_suppression",
            "tolerance_generate",
            "tolerance_limits",
            "tolerance_decimals",
            "tolerance_upper",
            "tolerance_lower",
            "tolerance_vertical",
            "tolerance_zero_suppression",
            "alt_tolerance_decimals",
            "alt_tolerance_zero_suppression",
        ];
        self.tables.get(TableKind::DimStyles).is_some_and(|rows| {
            rows.iter().any(|row| {
                A2_KEYS
                    .iter()
                    .any(|key| row.get(*key).is_some_and(|value| !value.is_null()))
            })
        })
    }

    /// Whether any plot-settings row carries a minor-66 read-only plot name
    /// (`device_name` or `plot_style_sheet`).
    ///
    /// The writer omits both keys at their default, so a document whose page
    /// setups name no device/table keeps its lower tier and byte-identical row.
    /// A present non-empty string is the evidence of the tier, and a pre-66
    /// reader refuses the unknown row field instead of dropping it.
    pub fn has_plot_device_style(&self) -> bool {
        self.tables
            .get(TableKind::PlotSettings)
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    ["device_name", "plot_style_sheet"].iter().any(|key| {
                        row.get(*key)
                            .and_then(serde_json::Value::as_str)
                            .is_some_and(|value| !value.trim().is_empty())
                    })
                })
            })
    }

    /// Whether any element payload carries the kernel-record sidecar
    /// (`kernel_record` in a `cad:Body3d` payload, minor 57).
    pub fn has_kernel_record(&self) -> bool {
        fn hit(value: &serde_json::Value) -> bool {
            match value {
                serde_json::Value::Object(map) => map
                    .iter()
                    .any(|(key, value)| (key == "kernel_record" && !value.is_null()) || hit(value)),
                serde_json::Value::Array(items) => items.iter().any(hit),
                _ => false,
            }
        }
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| hit(&element.payload))
    }

    /// Whether the display record asks for cast shadows (`shadows.cast`,
    /// minor 56).
    ///
    /// The writer omits `cast` unless it is true, so a present `true` is the only
    /// evidence of the tier; a missing or `false` flag keeps the document at the
    /// minor its other features imply. A scene row captures its own display
    /// snapshot, so a scene saved while cast was on still carries the field after
    /// the live document switches it off; both rows must raise the tier or an
    /// older reader would meet an unknown key inside a minor-24 scene.
    pub fn has_cast_shadows(&self) -> bool {
        fn row_cast(row: &serde_json::Value) -> bool {
            row.get("shadows")
                .and_then(|shadows| shadows.get("cast"))
                .and_then(|cast| cast.as_bool())
                .unwrap_or(false)
        }
        let document = self
            .tables
            .get(TableKind::Display)
            .is_some_and(|rows| rows.iter().any(row_cast));
        let scenes = self.tables.get(TableKind::Scenes).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("display")
                    .and_then(|display| display.get("shadows"))
                    .and_then(|shadows| shadows.get("cast"))
                    .and_then(|cast| cast.as_bool())
                    .unwrap_or(false)
            })
        });
        document || scenes
    }

    /// Whether this document carries scenes (`tables/scenes.json`, minor 20).
    pub fn has_scenes(&self) -> bool {
        self.tables
            .get(TableKind::Scenes)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any scene row records bodies to clear soften on (minor 29).
    pub fn has_scene_soften_cleared(&self) -> bool {
        self.tables.get(TableKind::Scenes).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("soften_cleared")
                    .and_then(|cleared| cleared.as_array())
                    .is_some_and(|cleared| !cleared.is_empty())
            })
        })
    }

    /// Whether the document holds a section plane (`tables/sections.json`,
    /// minor 32).
    pub fn has_sections(&self) -> bool {
        self.tables
            .get(TableKind::Sections)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any scene row captures the section plane (minor 32).
    ///
    /// A `null` row is a real "no plane" capture and still needs the tier.
    pub fn has_scene_section(&self) -> bool {
        self.tables
            .get(TableKind::Scenes)
            .is_some_and(|rows| rows.iter().any(|row| row.get("section").is_some()))
    }

    /// Whether any scene row captures hidden top-level entities (minor 31).
    ///
    /// Unlike the soften list, an **empty** array is a real capture ("nothing
    /// was hidden") and still needs the tier: a minor-30 reader would refuse
    /// the unknown `hidden` key rather than restore the wrong hidden state.
    pub fn has_scene_hidden(&self) -> bool {
        self.tables
            .get(TableKind::Scenes)
            .is_some_and(|rows| rows.iter().any(|row| row.get("hidden").is_some()))
    }

    /// Whether any scene row captures explicit soften angles (minor 28).
    ///
    /// The writer omits an empty capture, so a scene without explicit soften
    /// keeps the lower tier.
    pub fn has_scene_soften(&self) -> bool {
        self.tables.get(TableKind::Scenes).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("soften")
                    .and_then(|soften| soften.as_array())
                    .is_some_and(|soften| !soften.is_empty())
            })
        })
    }

    /// Whether the guide table carries a non-default style row (minor 30).
    pub fn has_guide_style(&self) -> bool {
        self.tables
            .get(TableKind::Guides)
            .is_some_and(|rows| rows.iter().any(|row| row.get("style").is_some()))
    }

    /// Whether any guide row is a **point** marker (minor 27).
    ///
    /// A line row carries `direction`; a point row is just `{point}`. A line-only
    /// table keeps the minor-26 tier.
    pub fn has_guide_points(&self) -> bool {
        self.tables.get(TableKind::Guides).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.as_object()
                    .is_some_and(|row| !row.contains_key("direction"))
            })
        })
    }

    /// Whether this document carries persisted 2D constraints
    /// (`tables/constraints.json`, minor 33).
    pub fn has_constraints(&self) -> bool {
        self.tables
            .get(TableKind::Constraints)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether the constraint table uses the axis/coordinate dimension kinds
    /// (`.ymodel` minor 34).
    pub fn has_coordinate_dimensions(&self) -> bool {
        self.tables.get(TableKind::Constraints).is_some_and(|rows| {
            rows.iter().any(|row| {
                matches!(
                    row.get("kind").and_then(serde_json::Value::as_str),
                    Some(
                        "horizontal_distance"
                            | "vertical_distance"
                            | "coordinate_x"
                            | "coordinate_y"
                    )
                )
            })
        })
    }

    /// Whether the constraint table drives a LINE end-point coordinate
    /// (`.ymodel` minor 35).
    pub fn has_endpoint_coordinate_dimensions(&self) -> bool {
        self.tables.get(TableKind::Constraints).is_some_and(|rows| {
            rows.iter().any(|row| {
                matches!(
                    row.get("kind").and_then(serde_json::Value::as_str),
                    Some("coordinate_x_end" | "coordinate_y_end")
                )
            })
        })
    }

    /// Whether the constraint table drives a POINT entity's coordinate
    /// (`.ymodel` minor 36).
    pub fn has_point_coordinate_dimensions(&self) -> bool {
        self.tables.get(TableKind::Constraints).is_some_and(|rows| {
            rows.iter().any(|row| {
                matches!(
                    row.get("kind").and_then(serde_json::Value::as_str),
                    Some("coordinate_x_point" | "coordinate_y_point")
                )
            })
        })
    }

    /// Whether the constraint table carries a `tangent` row
    /// (`tables/constraints.json`, `.ymodel` minor 86).
    ///
    /// The row is the only evidence of the tier: a pre-86 reader refuses the
    /// unknown `kind` token instead of dropping the relation, so a document
    /// with one must be stamped 86 while every other constraint table keeps
    /// its lower minor.
    pub fn has_tangent_constraint(&self) -> bool {
        self.tables.get(TableKind::Constraints).is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("kind").and_then(serde_json::Value::as_str) == Some("tangent"))
        })
    }

    /// Whether the constraint table carries a `midpoint` row
    /// (`tables/constraints.json`, `.ymodel` minor 87).
    ///
    /// A pre-87 reader refuses the unknown `kind` token instead of dropping the
    /// relation, so a document with one must be stamped 87 while every other
    /// constraint table keeps its lower minor.
    pub fn has_midpoint_constraint(&self) -> bool {
        self.tables.get(TableKind::Constraints).is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("kind").and_then(serde_json::Value::as_str) == Some("midpoint"))
        })
    }

    /// Whether the constraint table carries a `symmetric` row
    /// (`tables/constraints.json`, `.ymodel` minor 87).
    ///
    /// The row is the only evidence of the tier: a pre-87 reader refuses the
    /// unknown `kind` token instead of dropping the mirrored-point relation, so
    /// a document with one must be stamped 87 while every other constraint
    /// table keeps its lower minor.
    pub fn has_symmetric_constraint(&self) -> bool {
        self.tables.get(TableKind::Constraints).is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("kind").and_then(serde_json::Value::as_str) == Some("symmetric"))
        })
    }

    /// Whether the constraint table carries a `fix` row
    /// (`tables/constraints.json`, `.ymodel` minor 88).
    ///
    /// The row is the only evidence of the tier: a pre-88 reader refuses both
    /// the unknown `kind` token and the additive `fixed` array instead of
    /// dropping the locked geometry, so a document with one must be stamped 88
    /// while every other constraint table keeps its lower minor.
    pub fn has_fix_constraint(&self) -> bool {
        self.tables.get(TableKind::Constraints).is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("kind").and_then(serde_json::Value::as_str) == Some("fix"))
        })
    }

    /// Whether this document carries assembly mates (`tables/mates.json`,
    /// minor 37).
    pub fn has_mates(&self) -> bool {
        self.tables
            .get(TableKind::Mates)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries applied part-feature history
    /// (`tables/feature-history.json`, minor 38).
    /// Whether this document carries an editable drawing BOM
    /// (`tables/drawing-bom.json`, minor 39).
    /// Whether this document carries a non-default BOM column template
    /// (`tables/drawing-bom-template.json`, minor 40).
    /// Whether this document defines extra BOM columns
    /// (`tables/drawing-bom-columns.json`, minor 41).
    /// Whether this document carries an applied-history rollback marker
    /// (`tables/feature-rollback.json`, minor 42).
    /// Whether this document carries a cross-sheet BOM roll-up
    /// (`tables/bom-rollup.json`, minor 43).
    /// Whether this document carries weldment members
    /// (`tables/weldment.json`, minor 44).
    /// Whether this document carries weldment end caps
    /// (`tables/weldment-features.json`, minor 45).
    /// Whether this document carries weldment gussets
    /// (`tables/weldment-gussets.json`, minor 46).
    /// Whether this document carries weld beads
    /// (`tables/weldment-welds.json`, minor 47).
    /// Whether this document carries a weldment profile catalog
    /// (`tables/weldment-profiles.json`, minor 48).
    /// Whether this document carries a derived weldment cut list
    /// (`tables/weldment-cutlist.json`, minor 49).
    /// Whether this document defines derived BOM columns
    /// (`tables/drawing-bom-derived.json`, minor 50).
    /// Whether this document carries weld symbols
    /// (`tables/weldment-symbols.json`, minor 53).
    /// Whether this document carries named BOM templates
    /// (`tables/bom-templates.json`, minor 54).
    pub fn has_bom_templates(&self) -> bool {
        self.tables
            .get(TableKind::BomTemplates)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_weldment_symbols(&self) -> bool {
        self.tables
            .get(TableKind::WeldmentSymbols)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_drawing_bom_derived(&self) -> bool {
        self.tables
            .get(TableKind::DrawingBomDerived)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any persisted weldment member carries an end trim
    /// (`tables/weldment.json` rows with `end_trim`, minor 51).
    pub fn has_weldment_end_trim(&self) -> bool {
        self.tables
            .get(TableKind::Weldment)
            .is_some_and(|rows| rows.iter().any(|row| row.get("end_trim").is_some()))
    }

    pub fn has_weldment_cutlist(&self) -> bool {
        self.tables
            .get(TableKind::WeldmentCutList)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_weldment_profiles(&self) -> bool {
        self.tables
            .get(TableKind::WeldmentProfiles)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_weldment_welds(&self) -> bool {
        self.tables
            .get(TableKind::WeldmentWelds)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries rebar cover settings
    /// (`tables/rebar-cover.json`, minor 102).
    pub fn has_rebar_cover(&self) -> bool {
        self.tables
            .get(TableKind::RebarCover)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries project phase settings
    /// (`tables/phases.json`, minor 103).
    pub fn has_phasing(&self) -> bool {
        self.tables
            .get(TableKind::Phasing)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries a color scheme
    /// (`tables/color-schemes.json`, minor 104).
    pub fn has_color_scheme(&self) -> bool {
        self.tables
            .get(TableKind::ColorScheme)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries project worksets
    /// (`tables/worksets.json`, minor 105).
    pub fn has_worksets(&self) -> bool {
        self.tables
            .get(TableKind::Worksets)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries view templates
    /// (`tables/view-templates.json`, minor 106).
    pub fn has_view_templates(&self) -> bool {
        self.tables
            .get(TableKind::ViewTemplates)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any stored view-template row carries a captured detail level
    /// (`detail_level` in `tables/view-templates.json`, minor 112).
    pub fn has_view_template_detail_level(&self) -> bool {
        self.tables
            .get(TableKind::ViewTemplates)
            .is_some_and(|rows| rows.iter().any(|row| row.get("detail_level").is_some()))
    }

    /// Whether any stored view-template row carries a captured view-filter list
    /// (`filters` in `tables/view-templates.json`, minor 113).
    pub fn has_view_template_filters(&self) -> bool {
        self.tables
            .get(TableKind::ViewTemplates)
            .is_some_and(|rows| rows.iter().any(|row| row.get("filters").is_some()))
    }

    /// Whether this document carries design options
    /// (`tables/design-options.json`, minor 107).
    pub fn has_design_options(&self) -> bool {
        self.tables
            .get(TableKind::DesignOptions)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries view filters
    /// (`tables/view-filters.json`, minor 108).
    pub fn has_view_filters(&self) -> bool {
        self.tables
            .get(TableKind::ViewFilters)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any stored view-filter row carries a parameter condition
    /// (`parameter`/`value` in `tables/view-filters.json`, minor 110).
    pub fn has_view_filter_params(&self) -> bool {
        self.tables.get(TableKind::ViewFilters).is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("parameter").is_some() || row.get("value").is_some())
        })
    }

    /// Whether this document carries global parameters
    /// (`tables/global-parameters.json`, minor 109).
    pub fn has_global_parameters(&self) -> bool {
        self.tables
            .get(TableKind::GlobalParameters)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries a keynote library
    /// (`tables/keynote-library.json`, minor 111).
    pub fn has_keynote_library(&self) -> bool {
        self.tables
            .get(TableKind::KeynoteLibrary)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries project information
    /// (`tables/project-info.json`, minor 114). An empty object row (every
    /// field unset) is treated as no table.
    pub fn has_project_info(&self) -> bool {
        self.tables.get(TableKind::ProjectInfo).is_some_and(|rows| {
            rows.iter()
                .any(|row| row.as_object().is_some_and(|object| !object.is_empty()))
        })
    }

    /// Whether this document carries a georeference
    /// (`tables/georeference.json`, minor 117). An empty table or an empty
    /// object row is treated as no table.
    pub fn has_georeference(&self) -> bool {
        self.tables
            .get(TableKind::Georeference)
            .is_some_and(|rows| {
                rows.iter()
                    .any(|row| row.as_object().is_some_and(|object| !object.is_empty()))
            })
    }

    /// Whether any `cad:Table` payload carries the minor-115 border line-type
    /// name (`linetype` on a style, title/header row or cell border).
    pub fn has_table_border_linetype(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| {
                payload_has_table_field(&element.payload, table_payload_has_border_linetype)
            })
    }

    /// Whether any `cad:Table` payload carries the minor-115 row text angle
    /// (`data_row_rotation` on the style or `rotation` on a title/header row).
    pub fn has_table_row_rotation(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| {
                payload_has_table_field(&element.payload, table_payload_has_row_rotation)
            })
    }

    /// Whether any attribute definition or insert value carries the minor-116
    /// `single_line_value` string.
    pub fn has_attribute_single_line_value(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| payload_has_attribute_single_line_value(&element.payload))
    }

    /// Whether any block row carries the minor-119 read-only dynamic-block
    /// parameter list (`dynamic_parameters` in `tables/blocks.json`).
    ///
    /// The writer omits the key for blocks without projected parameters, so a
    /// present non-empty array is the evidence of the tier. A pre-119 reader
    /// would refuse the unknown row key rather than drop the descriptors.
    pub fn has_dynamic_block_parameters(&self) -> bool {
        self.tables.get(TableKind::Blocks).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("dynamic_parameters")
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|parameters| !parameters.is_empty())
            })
        })
    }

    /// Whether any element row carries the minor-122 per-INSERT read-only
    /// dynamic-block parameter list (`dynamic_parameters` on a `cad:Element`
    /// payload).
    ///
    /// The writer omits the key for references without projected parameters
    /// (and for every non-INSERT element), so a present non-empty array is the
    /// evidence of the tier. A pre-122 reader would refuse the unknown element
    /// key rather than drop the instance values.
    pub fn has_insert_dynamic_parameters(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| {
                element
                    .payload
                    .get("dynamic_parameters")
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|parameters| !parameters.is_empty())
            })
    }

    /// Whether any element row carries the minor-132 retained construct-line
    /// record (`construct` on a `cad:Element` payload).
    ///
    /// The writer emits the key only for an `AcDbXline` / `AcDbRay` element
    /// that has retained base/direction semantics, so a present non-null object
    /// is the evidence of the tier. A pre-132 reader refuses the unknown element
    /// key rather than silently dropping the record and downgrading the next
    /// export to a finite LINE.
    pub fn has_construct_line(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| {
                element
                    .payload
                    .get("construct")
                    .is_some_and(|construct| !construct.is_null())
            })
    }
}

/// Whether a `TableBorder` JSON object carries the minor-115 `linetype` key.
fn table_border_has_linetype(border: &serde_json::Value) -> bool {
    border
        .as_object()
        .is_some_and(|object| object.get("linetype").is_some_and(|value| !value.is_null()))
}
/// Whether any of a border set's four edges carries a minor-115 line-type name.
fn table_borders_have_linetype(borders: &serde_json::Value) -> bool {
    ["top", "right", "bottom", "left"]
        .iter()
        .any(|edge| borders.get(*edge).is_some_and(table_border_has_linetype))
}
/// Whether a table row style object carries a non-null minor-115 `rotation`.
fn table_row_style_has_rotation(row: &serde_json::Value) -> bool {
    row.as_object()
        .is_some_and(|object| object.get("rotation").is_some_and(|value| !value.is_null()))
}
/// Whether one `cad:Table` payload carries a minor-115 `linetype` name on any
/// border (style, title/header row or cell border).
fn table_payload_has_border_linetype(table: &serde_json::Value) -> bool {
    let style = table.get("style");
    if style.is_some_and(|style| {
        style
            .get("borders")
            .is_some_and(table_borders_have_linetype)
            || ["title_row", "header_row"].iter().any(|key| {
                style
                    .get(*key)
                    .and_then(|row| row.get("borders"))
                    .is_some_and(table_borders_have_linetype)
            })
    }) {
        return true;
    }
    table
        .get("rows")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("cells")
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|cells| {
                        cells.iter().any(|cell| {
                            cell.get("borders").is_some_and(table_borders_have_linetype)
                        })
                    })
            })
        })
}
/// Whether one `cad:Table` payload carries a non-null minor-115 row text angle
/// (`data_row_rotation` on the style or `rotation` on a title/header row).
fn table_payload_has_row_rotation(table: &serde_json::Value) -> bool {
    table.get("style").is_some_and(|style| {
        style.as_object().is_some_and(|object| {
            object
                .get("data_row_rotation")
                .is_some_and(|value| !value.is_null())
        }) || ["title_row", "header_row"]
            .iter()
            .any(|key| style.get(*key).is_some_and(table_row_style_has_rotation))
    })
}
/// Walk an element payload tree looking for one condition on a `cad:Table`.
fn payload_has_table_field(
    value: &serde_json::Value,
    check: fn(&serde_json::Value) -> bool,
) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            if map.get("class").and_then(serde_json::Value::as_str) == Some("cad:Table")
                && check(value)
            {
                return true;
            }
            map.values()
                .any(|child| payload_has_table_field(child, check))
        }
        serde_json::Value::Array(items) => items
            .iter()
            .any(|child| payload_has_table_field(child, check)),
        _ => false,
    }
}
/// Whether a payload tree carries a minor-116 attribute `single_line_value`: a
/// `cad:AttributeDefinition` or a `cad:Insert.attributes` value with the key.
fn payload_has_attribute_single_line_value(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            if map.get("class").and_then(serde_json::Value::as_str)
                == Some("cad:AttributeDefinition")
                && map
                    .get("single_line_value")
                    .is_some_and(|value| !value.is_null())
            {
                return true;
            }
            if let Some(attributes) = map.get("attributes").and_then(serde_json::Value::as_array) {
                if attributes.iter().any(|value| {
                    value
                        .get("single_line_value")
                        .is_some_and(|value| !value.is_null())
                }) {
                    return true;
                }
            }
            map.values().any(payload_has_attribute_single_line_value)
        }
        serde_json::Value::Array(items) => {
            items.iter().any(payload_has_attribute_single_line_value)
        }
        _ => false,
    }
}
