#[cfg(test)]
mod tests {
    use super::*;
    use crate::DrawingDatabaseBuilder;
    use cad_domain::DatabaseId;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn standard_metric_pins_the_metric_defaults() {
        let style = DimStyle::standard_metric(DimStyleId(0));
        assert_eq!(style.name, "Standard");
        assert!(approx(style.text_height, 2.5));
        assert!(approx(style.arrow_size, 2.5));
        assert!(approx(style.ext_offset, 0.625));
        assert!(approx(style.ext_beyond, 1.25));
        assert!(approx(style.text_gap, 0.625));
        assert_eq!(style.text_vertical, 1);
        assert_eq!(style.decimals, 2);
        assert_eq!(style.zero_suppression, 8);
        // Reconciled rows (ADR 0017 N7).
        assert_eq!(style.postfix, "");
        assert!(style.text_inside_horizontal && style.text_outside_horizontal);
        assert!(style.text_outside_flow_line);
        // DIMCEN is unverified (U-4): pinned to the neutral 0.
        assert!(approx(style.center_mark, 0.0));
        assert_eq!(style.linear_unit_format, 2);
        assert_eq!(style.decimal_separator, 46);
        // Extended variables keep their documented initial values.
        assert_eq!(style.dim_line_linetype(), "ByBlock");
        assert_eq!(style.dim_line_lineweight(), "ByBlock");
        assert_eq!(style.ext_line_lineweight(), "ByBlock");
        assert!(approx(style.text_fraction_scale(), 1.0));
        assert_eq!(style.fraction_format(), 0);
        assert_eq!(style.arc_length_symbol(), 0);
        for block in [
            style.arrow_block_1(),
            style.arrow_block_2(),
            style.leader_arrow_block(),
        ] {
            assert_eq!(block, "", "no arrow block is named by default");
        }
        // Batch A1 stored-only defaults (minor 71).
        assert!(!style.fixed_length_ext);
        assert!(approx(style.fixed_length_ext_length, 1.0));
        assert!(approx(style.radius_jog_angle, 45.0));
        assert_eq!(style.text_fill, 0);
        assert_eq!(style.text_fill_color, 0);
        assert!(!style.text_direction);
        assert!(!style.suppress_outside_arrows);
        assert_eq!(style.text_move, 0);
        assert!(!style.place_text_manually);
        assert_eq!(style.angular_unit_format, 0);
        assert_eq!(style.angular_decimals, 0);
        assert_eq!(style.angular_zero_suppression, 0);
        // Batch A2 stored-only defaults (minor 73): pinned metric values.
        assert!(!style.display_alternate_units);
        assert_eq!(style.alt_unit_format, 2);
        assert_eq!(style.alt_decimals, 3);
        assert!(approx(style.alt_multiplier, 0.0394));
        assert!(approx(style.alt_round, 0.0));
        assert_eq!(style.alt_post, "");
        assert_eq!(style.alt_zero_suppression, 0);
        assert!(!style.tolerance_generate);
        assert!(!style.tolerance_limits);
        assert_eq!(style.tolerance_decimals, 2);
        assert!(approx(style.tolerance_upper, 0.0));
        assert!(approx(style.tolerance_lower, 0.0));
        assert_eq!(style.tolerance_vertical, 1);
        assert_eq!(style.tolerance_zero_suppression, 8);
        assert_eq!(style.alt_tolerance_decimals, 3);
        assert_eq!(style.alt_tolerance_zero_suppression, 0);
        assert_eq!(style.fraction_format, 0);
        // Batch A3 stored-only defaults (minor 75).
        assert!(!style.annotative);
        assert_eq!(style.ext_line1_linetype, "ByBlock");
        assert_eq!(style.ext_line2_linetype, "ByBlock");
        assert!(approx(style.sub_units_factor, 100.0));
        assert_eq!(style.sub_unit_suffix, "");
        assert!(approx(style.alt_sub_units_factor, 100.0));
        assert_eq!(style.alt_sub_unit_suffix, "");
    }

    #[test]
    fn batch_a1_fields_are_stored_only_and_do_not_change_the_resolved_snapshot() {
        let base =
            DimStyle::standard_metric(DimStyleId(0)).resolved("Standard".into(), StyleId(0), None);
        let mut style = DimStyle::standard_metric(DimStyleId(0));
        style.fixed_length_ext = true;
        style.fixed_length_ext_length = 2.0;
        style.radius_jog_angle = 60.0;
        style.text_fill = 2;
        style.text_fill_color = 3;
        style.text_direction = true;
        style.suppress_outside_arrows = true;
        style.text_move = 2;
        style.place_text_manually = true;
        let changed = style.resolved("Standard".into(), StyleId(0), None);
        assert_eq!(
            changed, base,
            "the non-angular Batch A1 fields are stored-only: resolved must not consume them"
        );
    }

    #[test]
    fn angular_fields_feed_the_resolved_text_format_snapshot() {
        let base =
            DimStyle::standard_metric(DimStyleId(0)).resolved("Standard".into(), StyleId(0), None);
        assert_eq!(
            base.text_format,
            cad_domain::DimensionTextFormat::default(),
            "the pinned Standard snapshot is the default text-format snapshot"
        );
        let mut style = DimStyle::standard_metric(DimStyleId(0));
        style.angular_unit_format = 1;
        style.angular_decimals = 4;
        style.angular_zero_suppression = 3;
        let changed = style.resolved("Standard".into(), StyleId(0), None);
        assert_eq!(changed.text_format.angular_unit_format, 1);
        assert_eq!(changed.text_format.angular_decimals, 4);
        assert_eq!(changed.text_format.angular_zero_suppression, 3);
        assert_ne!(changed, base);
    }

    #[test]
    fn batch_a2_fields_feed_the_resolved_text_format_snapshot() {
        let base =
            DimStyle::standard_metric(DimStyleId(0)).resolved("Standard".into(), StyleId(0), None);
        let mut style = DimStyle::standard_metric(DimStyleId(0));
        style.display_alternate_units = true;
        style.alt_unit_format = 3;
        style.alt_decimals = 4;
        style.alt_multiplier = 25.4;
        style.alt_round = 0.25;
        style.alt_post = "[]".to_string();
        style.alt_zero_suppression = 12;
        style.tolerance_generate = true;
        style.tolerance_limits = true;
        style.tolerance_decimals = 5;
        style.tolerance_upper = 0.2;
        style.tolerance_lower = 0.1;
        style.tolerance_vertical = 2;
        style.tolerance_zero_suppression = 15;
        style.alt_tolerance_decimals = 4;
        style.alt_tolerance_zero_suppression = 8;
        let changed = style.resolved("Standard".into(), StyleId(0), None);
        let text = &changed.text_format;
        assert!(text.display_alternate_units);
        assert_eq!(text.alt_unit_format, 3);
        assert_eq!(text.alt_decimals, 4);
        assert!(approx(text.alt_multiplier, 25.4));
        assert!(approx(text.alt_round, 0.25));
        assert_eq!(text.alt_post, "[]");
        assert_eq!(text.alt_zero_suppression, 12);
        assert!(text.tolerance_generate);
        assert!(text.tolerance_limits);
        assert_eq!(text.tolerance_decimals, 5);
        assert!(approx(text.tolerance_upper, 0.2));
        assert!(approx(text.tolerance_lower, 0.1));
        assert_eq!(text.tolerance_zero_suppression, 15);
        assert_eq!(text.alt_tolerance_decimals, 4);
        assert_eq!(text.alt_tolerance_zero_suppression, 8);
        assert_eq!(text.tolerance_vertical, 2);
        assert_ne!(changed, base);
        // DIMTOLJ/DIMFRAC entered the snapshot with `.ymodel` minor 126:
        // changing them must change the resolved text-format snapshot.
        let mut only_text = DimStyle::standard_metric(DimStyleId(0));
        only_text.tolerance_vertical = 0;
        only_text.fraction_format = 1;
        let layout = only_text.resolved("Standard".into(), StyleId(0), None);
        assert_eq!(layout.text_format.tolerance_vertical, 0);
        assert_eq!(layout.text_format.fraction_format, 1);
        assert_ne!(layout, base);
        // Out-of-range stored values fall back to the official defaults and do
        // not reach the snapshot raw.
        let mut clamped = DimStyle::standard_metric(DimStyleId(0));
        clamped.tolerance_vertical = 9;
        clamped.fraction_format = 9;
        let clamped = clamped.resolved("Standard".into(), StyleId(0), None);
        assert_eq!(clamped.text_format.tolerance_vertical, 1);
        assert_eq!(clamped.text_format.fraction_format, 0);
        assert_eq!(clamped, base);
    }

    #[test]
    fn batch_a3_fields_are_stored_only_and_do_not_change_the_resolved_snapshot() {
        let base =
            DimStyle::standard_metric(DimStyleId(0)).resolved("Standard".into(), StyleId(0), None);
        let mut style = DimStyle::standard_metric(DimStyleId(0));
        style.annotative = true;
        style.scale = 0.0;
        style.ext_line1_linetype = "DASHED".to_string();
        style.ext_line2_linetype = "ByLayer".to_string();
        style.sub_units_factor = 10.0;
        style.sub_unit_suffix = "cm".to_string();
        style.alt_sub_units_factor = 25.4;
        style.alt_sub_unit_suffix = "in".to_string();
        let changed = style.resolved("Standard".into(), StyleId(0), None);
        assert_eq!(
            changed, base,
            "the Batch A3 fields are stored-only (and DIMSCALE 0 keeps resolved's positive \
             fallback of 1.0): resolved must not consume them"
        );
    }

    #[test]
    fn resolved_applies_dimscale_to_sizes_but_not_the_measurement() {
        let mut style = DimStyle::standard_metric(DimStyleId(0));
        style.scale = 2.0;
        style.linear_factor = 1.0;
        let values = style.resolved("Standard".to_string(), StyleId(0), None);
        // DIMSCALE scales the sizes and offsets...
        assert!(approx(values.text_height, 5.0));
        assert!(approx(values.arrow_size, 5.0));
        assert!(approx(values.ext_offset, 1.25));
        // ...but not the measurement scale factor.
        assert!(approx(values.linear_factor, 1.0));
        // A signed DIMCEN keeps its sign (mark vs centre line).
        let mut negative = DimStyle::standard_metric(DimStyleId(0));
        negative.center_mark = -2.5;
        assert!(approx(
            negative
                .resolved("Standard".to_string(), StyleId(0), None)
                .center_mark,
            -2.5
        ));
    }

    #[test]
    fn resolved_carries_the_creation_only_dline_increment() {
        // DIMDLI is the DIMBASELINE row spacing (ADR 0017 decision C, P5f): it is
        // resolved like the other distance variables (DIMSCALE-scaled) and its
        // documented default is 3.75.
        let standard = DimStyle::standard_metric(DimStyleId(0));
        assert!(approx(
            standard
                .resolved("Standard".to_string(), StyleId(0), None)
                .dim_line_increment,
            3.75
        ));
        let mut wide = DimStyle::standard_metric(DimStyleId(0));
        wide.dim_line_increment = 7.5;
        assert!(approx(
            wide.resolved("Standard".to_string(), StyleId(0), None)
                .dim_line_increment,
            7.5
        ));
        // DIMSCALE scales it (it is a distance variable), and a non-positive or
        // non-finite table value falls back to the documented default instead of
        // collapsing the stack to zero spacing.
        let mut scaled = DimStyle::standard_metric(DimStyleId(0));
        scaled.scale = 2.0;
        assert!(approx(
            scaled
                .resolved("Standard".to_string(), StyleId(0), None)
                .dim_line_increment,
            7.5
        ));
        for bad in [0.0, -5.0, f64::NAN, f64::INFINITY] {
            let mut broken = DimStyle::standard_metric(DimStyleId(0));
            broken.dim_line_increment = bad;
            assert!(
                approx(
                    broken
                        .resolved("Standard".to_string(), StyleId(0), None)
                        .dim_line_increment,
                    3.75
                ),
                "DIMDLI {bad} must fall back to 3.75"
            );
        }
    }

    #[test]
    fn builder_always_has_a_standard_and_a_source_style_replaces_it_by_name() {
        // A hand-built database still gets the pinned Standard.
        let db = DrawingDatabaseBuilder::new(DatabaseId(1))
            .finish()
            .expect("finished");
        let standard = db.dim_style_by_name("Standard").expect("Standard present");
        assert_eq!(standard.linear_unit_format, 2);

        // A source Standard replaces the pinned one in place (same id, one name
        // entry) rather than leaving a duplicate.
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(2));
        let mut source = DimStyle::standard_metric(DimStyleId(7));
        source.decimals = 5;
        builder.insert_dim_style(source).expect("insert");
        let db = builder.finish().expect("finished");
        let standard = db.dim_style_by_name("Standard").expect("Standard present");
        assert_eq!(standard.decimals, 5, "the source Standard wins");
        assert_eq!(db.dim_styles().count(), 1, "no duplicate Standard");
    }

    #[test]
    fn a_style_id_owned_by_another_name_is_rejected() {
        // Review N9: reusing an id owned by a different name would overwrite the
        // entry and orphan the old name's index entry, so it is refused.
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(4));
        let mut first = DimStyle::standard_metric(DimStyleId(1));
        first.name = "First".to_string();
        builder.insert_dim_style(first).expect("first insert");

        let mut second = DimStyle::standard_metric(DimStyleId(1));
        second.name = "Second".to_string();
        assert!(
            builder.insert_dim_style(second).is_err(),
            "an id already owned by another name must be rejected"
        );

        let db = builder.finish().expect("finished");
        assert_eq!(
            db.dim_style_by_name("First")
                .map(|style| style.name.as_str()),
            Some("First"),
            "the original owner keeps its name and entry"
        );
        assert!(
            db.dim_style_by_name("Second").is_none(),
            "the rejected style is not inserted"
        );
    }

    #[test]
    fn resolve_dim_style_resolves_the_text_style_from_the_style_table() {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(3));
        builder
            .insert_style(crate::Style {
                id: StyleId(4),
                name: "Note".to_string(),
                resource_keys: vec!["arial.ttf".to_string()],
            })
            .expect("style");
        let mut dim = DimStyle::standard_metric(DimStyleId(1));
        dim.name = "Fancy".to_string();
        dim.text_style_name = "Note".to_string();
        builder.insert_dim_style(dim).expect("dim style");
        let db = builder.finish().expect("finished");
        let values = db.resolve_dim_style("Fancy").expect("resolved");
        assert_eq!(values.text_style, StyleId(4));
        assert_eq!(values.text_font.as_deref(), Some("arial.ttf"));
        assert_eq!(values.text_style_name, "Note");
    }
}
