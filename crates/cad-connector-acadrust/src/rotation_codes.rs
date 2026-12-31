#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_codes_map_to_the_database_enum() {
        assert_eq!(rotation_from_code(0), PlotRotation::None);
        assert_eq!(rotation_from_code(1), PlotRotation::Degrees90);
        assert_eq!(rotation_from_code(2), PlotRotation::Degrees180);
        assert_eq!(rotation_from_code(3), PlotRotation::Degrees270);
        // An unknown code is treated as no rotation, never a guessed angle.
        assert_eq!(rotation_from_code(99), PlotRotation::None);
    }

    #[test]
    fn unit_codes_map_to_the_database_enum() {
        assert_eq!(units_from_code(0), PlotPaperUnits::Inches);
        assert_eq!(units_from_code(1), PlotPaperUnits::Millimeters);
        assert_eq!(units_from_code(2), PlotPaperUnits::Pixels);
        assert_eq!(units_from_code(99), PlotPaperUnits::Inches);
    }

    #[test]
    fn layout_embedded_plot_fields_are_read_verbatim() {
        // The capability note claimed acadrust does not expose a LAYOUT's
        // `group 72`/`group 73`. It does; this record is built straight from
        // those typed fields. The paper name carries no unit token here, so the
        // parsed unit code is what is used (the name still wins when it does).
        let mut layout = acadrust::objects::Layout::new("Layout1");
        layout.paper_size = "Custom_(210.00_x_297.00)".into();
        layout.paper_width = 210.0;
        layout.paper_height = 297.0;
        layout.plot_paper_units = 1; // group 72
        layout.plot_rotation = 1; // group 73
        let record = record_from_layout(LayoutId(1), &layout);
        assert_eq!(record.paper_units, PlotPaperUnits::Millimeters);
        assert_eq!(record.rotation, PlotRotation::Degrees90);
        // Empty plot names decode to None, never to a fabricated device/table.
        assert_eq!(record.device_name, None);
        assert_eq!(record.plot_style_sheet, None);
        assert_eq!(record.page_setup_name, None);
    }

    #[test]
    fn layout_embedded_printer_and_style_names_are_read_verbatim() {
        let mut layout = acadrust::objects::Layout::new("Layout1");
        layout.paper_size = "ISO_A4_(210.00_x_297.00_MM)".into();
        layout.paper_width = 210.0;
        layout.paper_height = 297.0;
        layout.plot_printer_name = "DWG To PDF.pc3".into();
        layout.plot_style_sheet = "monochrome.ctb".into();
        let record = record_from_layout(LayoutId(1), &layout);
        assert_eq!(record.device_name.as_deref(), Some("DWG To PDF.pc3"));
        assert_eq!(record.plot_style_sheet.as_deref(), Some("monochrome.ctb"));
        assert_eq!(record.page_setup_name, None);
    }

    #[test]
    fn layout_embedded_page_name_is_imported_as_the_binding() {
        let mut layout = acadrust::objects::Layout::new("Layout1");
        layout.paper_size = "ISO_A4_(210.00_x_297.00_MM)".into();
        layout.paper_width = 210.0;
        layout.paper_height = 297.0;
        layout.plot_page_name = "  Plot A3  ".into();
        let record = record_from_layout(LayoutId(1), &layout);
        assert_eq!(record.page_setup_name.as_deref(), Some("Plot A3"));
    }

    #[test]
    fn a_standalone_plotsettings_printer_and_style_are_read_verbatim() {
        let mut settings = acadrust::objects::PlotSettings::new("Layout1");
        settings.paper_size = "ISO_A3_(297.00_x_420.00_MM)".into();
        settings.paper_width = 297.0;
        settings.paper_height = 420.0;
        settings.printer_name = "HP DesignJet.pc3".into();
        settings.current_style_sheet = "acad.ctb".into();
        let record = record_from_plot_settings(LayoutId(1), &settings);
        assert_eq!(record.device_name.as_deref(), Some("HP DesignJet.pc3"));
        assert_eq!(record.plot_style_sheet.as_deref(), Some("acad.ctb"));
        assert_eq!(record.page_setup_name.as_deref(), Some("Layout1"));
    }

    #[test]
    fn a_blank_or_unrepresentable_page_name_is_not_a_binding() {
        assert_eq!(page_setup_name_or_none(""), None);
        assert_eq!(page_setup_name_or_none("   "), None);
        assert_eq!(page_setup_name_or_none("Bad\tName"), None);
        assert_eq!(
            page_setup_name_or_none("  Plot A3 ").as_deref(),
            Some("Plot A3")
        );
        let source = PlotSource {
            page_setup_name: "Bad\tName".into(),
            ..PlotSource::default()
        };
        let features = unsupported_plot_features("Layout1", &source);
        assert_eq!(features.len(), 1);
        assert_eq!(features[0].code, PAGE_SETUP_NAME_UNSUPPORTED_CODE);
    }

    #[test]
    fn default_or_whitespace_plot_names_are_stored_as_none() {
        for raw in ["", "   ", "none_device", "NONE_DEVICE"] {
            assert_eq!(plot_name_or_none(raw), None, "raw {raw:?}");
        }
        assert_eq!(
            plot_name_or_none("  monochrome.ctb  ").as_deref(),
            Some("  monochrome.ctb  "),
            "a real name is kept verbatim"
        );
    }

    #[test]
    fn a_referenced_plot_style_sheet_is_an_explicit_unsupported() {
        let source = PlotSource {
            plot_style_sheet: "monochrome.ctb".into(),
            ..PlotSource::default()
        };
        let features = unsupported_plot_features("Layout1", &source);
        assert_eq!(features.len(), 1);
        assert_eq!(features[0].code, PLOT_STYLE_UNSUPPORTED_CODE);
        assert!(features[0].detail.contains("monochrome.ctb"));
    }

    #[test]
    fn an_empty_or_whitespace_plot_style_sheet_is_not_unsupported() {
        for style in ["", "   "] {
            let source = PlotSource {
                plot_style_sheet: style.into(),
                ..PlotSource::default()
            };
            assert!(
                unsupported_plot_features("Layout1", &source).is_empty(),
                "style {style:?} is the default and must not be reported"
            );
        }
    }

    #[test]
    fn a_non_default_shade_plot_is_an_explicit_unsupported() {
        let source = PlotSource {
            shade_plot_mode: 3, // rendered
            ..PlotSource::default()
        };
        let features = unsupported_plot_features("Layout1", &source);
        assert_eq!(features.len(), 1);
        assert_eq!(features[0].code, SHADE_PLOT_UNSUPPORTED_CODE);
    }

    #[test]
    fn paper_name_units_override_the_default_code() {
        // A standard paper name carries its unit token, so the name wins over
        // the (populated) group 72 code.
        assert_eq!(
            resolve_paper_units("ISO_A4_(210.00_x_297.00_MM)", 0),
            PlotPaperUnits::Millimeters
        );
        assert_eq!(
            resolve_paper_units("Letter_(8.50_x_11.00_Inches)", 0),
            PlotPaperUnits::Inches
        );
        // No unit token: keep the code.
        assert_eq!(
            resolve_paper_units("custom", 1),
            PlotPaperUnits::Millimeters
        );
    }

    #[test]
    fn a_zero_size_record_is_not_stored() {
        let mut b = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
        b.insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
        b.insert_layout(cad_db::Layout {
            id: LayoutId(1),
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
        let db = b.finish().unwrap();
        // A fresh database has no imported record, so the query returns the
        // explicit default page rather than an empty/zero sheet.
        assert!(db.plot_settings(LayoutId(1)).is_none());
        let fallback = db.plot_settings_for(LayoutId(1));
        assert!(matches!(
            fallback.provenance,
            PlotProvenance::DefaultPage { .. }
        ));
        assert_eq!(fallback.paper_width, 210.0);
    }

    #[test]
    fn has_paper_requires_both_dimensions() {
        let record = PlotSettingsRecord {
            layout: LayoutId(1),
            paper_size_name: String::new(),
            paper_width: 210.0,
            paper_height: 0.0,
            margins: PlotMargins::default(),
            rotation: PlotRotation::None,
            scale_numerator: 1.0,
            scale_denominator: 1.0,
            plot_type: PlotType::Layout,
            paper_units: PlotPaperUnits::Millimeters,
            device_name: None,
            plot_style_sheet: None,
            page_setup_name: None,
            provenance: PlotProvenance::Imported,
        };
        assert!(!has_paper(&record));
    }

    #[test]
    fn a_non_custom_scale_type_is_reported_with_its_code() {
        // Scale-to-fit (0) is not the custom ratio the record stores.
        let fit = PlotSource {
            plot_scale_type: 0,
            ..PlotSource::default()
        };
        let features = unsupported_plot_features("Layout1", &fit);
        assert_eq!(features.len(), 1, "{features:?}");
        assert_eq!(features[0].code, PLOT_SCALE_UNSUPPORTED_CODE);
        assert!(features[0].detail.contains("ScaleToFit"));
        assert!(features[0].detail.contains("75 = 0"));
        // A standard 1:2 code (17) is reported too; the custom ratio (1) is
        // the modelled type and stays clean.
        let standard = PlotSource {
            plot_scale_type: 17,
            ..PlotSource::default()
        };
        let features = unsupported_plot_features("Layout1", &standard);
        assert_eq!(features.len(), 1);
        assert_eq!(features[0].code, PLOT_SCALE_UNSUPPORTED_CODE);
        assert!(features[0].detail.contains("OneToTwo"));
        assert!(
            unsupported_plot_features("Layout1", &PlotSource::default()).is_empty(),
            "the clean source is the modelled custom scale"
        );
    }

    #[test]
    fn offset_window_view_and_flags_are_reported_separately() {
        let source = PlotSource {
            plot_origin_x: 5.0,
            plot_origin_y: -3.0,
            plot_window: [10.0, 20.0, 30.0, 40.0],
            plot_view_name: "PlotViewA".into(),
            plot_flags: acadrust::objects::PlotFlags {
                plot_centered: true,
                plot_hidden: true,
                ..acadrust::objects::PlotFlags::default()
            },
            ..PlotSource::default()
        };
        let features = unsupported_plot_features("Layout1", &source);
        let codes: Vec<&str> = features.iter().map(|feature| feature.code).collect();
        assert_eq!(
            codes,
            vec![
                PLOT_OFFSET_UNSUPPORTED_CODE,
                PLOT_WINDOW_UNSUPPORTED_CODE,
                PLOT_VIEW_UNSUPPORTED_CODE,
                PLOT_FLAGS_UNSUPPORTED_CODE,
            ]
        );
        assert!(features[0].detail.contains("centered true"));
        assert!(features[1].detail.contains("[10, 20, 30, 40]"));
        assert!(features[2].detail.contains("PlotViewA"));
        assert!(features[3].detail.contains("plot_hidden"));
        assert!(
            !features[3].detail.contains("plot_centered"),
            "centering has its own offset finding"
        );
    }

    #[test]
    fn a_default_layout_source_is_the_clean_shape() {
        // The source is built from the real acadrust types, not hand-written
        // defaults: a layout with the modelled values and the custom scale type
        // must produce no unsupported finding.
        let mut layout = acadrust::objects::Layout::new("Layout1");
        layout.paper_size = "ISO_A3_(297.00_x_420.00_MM)".into();
        layout.paper_width = 297.0;
        layout.paper_height = 420.0;
        layout.plot_paper_units = 1;
        layout.plot_rotation = 1;
        layout.plot_type = 1;
        layout.plot_scale_type = acadrust::objects::ScaledType::CustomScale.to_code();
        layout.plot_scale_numerator = 2.0;
        layout.plot_scale_denominator = 5.0;
        layout.plot_printer_name = "DWG To PDF.pc3".into();
        assert!(
            unsupported_plot_features("Layout1", &source_from_layout(&layout)).is_empty(),
            "all modelled fields must import without a plot finding"
        );
        // A default `Layout::new` has the writer's scale-to-fit default, so the
        // same layout without an explicit scale type reports the scale only.
        let mut bare = acadrust::objects::Layout::new("Layout1");
        bare.paper_width = 297.0;
        bare.paper_height = 420.0;
        let features = unsupported_plot_features("Layout1", &source_from_layout(&bare));
        assert_eq!(features.len(), 1, "{features:?}");
        assert_eq!(features[0].code, PLOT_SCALE_UNSUPPORTED_CODE);
    }
}
