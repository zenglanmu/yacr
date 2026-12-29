
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attribute_definition_grammar_parses_options_and_quotes() {
        let payload = parse_attribute_definition(
            "TITLE ROOM \"A 101\" PROMPT \"Room?\" POSITION 1 2 3 HEIGHT 2.5 ROTATION 90 ORDER 4 CONSTANT LOCK",
        )
        .expect("grammar");
        assert_eq!(payload.block, "TITLE");
        assert_eq!(payload.tag, "ROOM");
        assert_eq!(payload.default_value, "A 101");
        assert_eq!(payload.prompt, "Room?");
        assert_eq!(
            payload.position,
            Point3 {
                x: 1.0,
                y: 2.0,
                z: 3.0
            }
        );
        assert_eq!(payload.height, 2.5);
        assert!((payload.rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        assert_eq!(payload.order, Some(4));
        assert!(payload.flags.constant);
        assert!(payload.flags.locked_position);
        assert!(!payload.flags.invisible);
        assert!(!payload.flags.multiple_lines);

        let multiline = parse_attribute_definition("TITLE ROOM \"A\\P B\" MULTILINE ON WRAP 10")
            .expect("grammar");
        assert!(multiline.flags.multiple_lines);
        assert_eq!(multiline.wrap_width, Some(10.0));
        assert!(
            parse_attribute_definition("TITLE ROOM A MULTI")
                .expect("bare MULTI")
                .flags
                .multiple_lines
        );
        assert!(
            !parse_attribute_definition("TITLE ROOM A MULTILINE OFF")
                .expect("MULTILINE OFF")
                .flags
                .multiple_lines
        );
    }

    #[test]
    fn attribute_definition_grammar_rejects_malformed_lines() {
        for text in [
            "",
            "TITLE",
            "TITLE ROOM",
            "TITLE ROOM A HEIGHT 0",
            "TITLE ROOM A HEIGHT -1",
            "TITLE ROOM A POSITION 1",
            "TITLE ROOM A UNKNOWN",
            "TITLE ROOM A ORDER x",
        ] {
            assert_eq!(parse_attribute_definition(text), None, "{text}");
        }
    }

    #[test]
    fn attribute_edit_grammars_bind_the_selector_scope() {
        let edit = parse_attribute_edit("TITLE ROOM \"B 2\"", AttributeEditScope::Selection)
            .expect("simple edit");
        assert_eq!(edit.scope, AttributeEditScope::Selection);
        assert_eq!(edit.assignments[0].value, "B 2");
        let global = parse_attribute_edit("TITLE ROOM B", AttributeEditScope::AllInstances)
            .expect("global edit");
        assert_eq!(global.scope, AttributeEditScope::AllInstances);
        assert!(parse_attribute_edit("TITLE ROOM", AttributeEditScope::Selection).is_none());
        let enhanced = parse_eattedit("TITLE ROOM=B FLOOR=2 POSITION 1 2 HEIGHT 3 ROTATION 45")
            .expect("enhanced");
        assert_eq!(enhanced.assignments.len(), 2);
        assert_eq!(
            enhanced.position,
            Some(Point3 {
                x: 1.0,
                y: 2.0,
                z: 0.0
            })
        );
        assert_eq!(enhanced.height, Some(3.0));
        assert!(enhanced.rotation.is_some());
        assert!(parse_eattedit("TITLE ROOM").is_none());
    }

    #[test]
    fn attribute_report_grammars_and_display_modes() {
        assert_eq!(parse_attribute_sync("TITLE").expect("sync").block, "TITLE");
        assert_eq!(
            parse_attribute_order("TITLE B,A").expect("order").tags,
            vec!["B".to_string(), "A".to_string()]
        );
        assert_eq!(
            parse_attribute_order("TITLE B, A").expect("order").tags,
            vec!["B".to_string(), "A".to_string()]
        );
        assert_eq!(parse_attribute_order("TITLE"), None);
        assert_eq!(parse_attribute_order("TITLE B,,A"), None);
        assert_eq!(
            parse_attribute_display("normal"),
            Some(AttributeDisplayMode::Normal)
        );
        assert_eq!(
            parse_attribute_display("ON"),
            Some(AttributeDisplayMode::On)
        );
        assert_eq!(
            parse_attribute_display("off"),
            Some(AttributeDisplayMode::Off)
        );
        assert_eq!(parse_attribute_display("maybe"), None);
    }

    #[test]
    fn attribute_selectors_are_admitted_argument_rows() {
        for selector in [
            ATTDEF_SELECTOR,
            DASH_ATTDEF_SELECTOR,
            ATTEDIT_SELECTOR,
            DASH_ATTEDIT_SELECTOR,
            EATTEDIT_SELECTOR,
            ATTIPEDIT_SELECTOR,
            GATTE_SELECTOR,
            ATTSYNC_SELECTOR,
            ATTREDEF_SELECTOR,
            BATTORDER_SELECTOR,
            BATTMAN_SELECTOR,
            ATTDISP_SELECTOR,
            ATTOUT_SELECTOR,
            ATTIN_SELECTOR,
        ] {
            assert!(
                crate::session::commands::ARGUMENT_SELECTORS.contains(&selector),
                "{selector}"
            );
        }
    }

    #[test]
    fn attdef_style_justify_and_eattedit_text_options_parse_into_the_payload() {
        let definition = parse_attribute_definition(
            "TITLE ROOM A STYLE Header JUSTIFY CENTER MIDDLE POSITION 1 2 STYLE Header",
        )
        .expect("definition grammar");
        assert_eq!(definition.style.as_deref(), Some("Header"));
        assert_eq!(definition.h_align, TextAlignH::Center);
        assert_eq!(definition.v_align, TextAlignV::Middle);
        assert_eq!(
            definition.position.z, 0.0,
            "a following option is not a z coordinate"
        );

        let edit = parse_eattedit(
            "TITLE ROOM=B STYLE Header JUSTIFY RIGHT TOP HEIGHT 3.5 ROTATION 45 WIDTH 0.8 \
             OBLIQUE 15 WRAP 10 ANNOTATIVE ON LAYER DETAIL COLOR #ff0000 LINETYPE DASHED \
             LINEWEIGHT 0.35 BACKWARDS ON UPSIDE_DOWN OFF",
        )
        .expect("enhanced grammar");
        assert_eq!(edit.style.as_deref(), Some("Header"));
        assert_eq!(edit.h_align, Some(TextAlignH::Right));
        assert_eq!(edit.v_align, Some(TextAlignV::Top));
        assert_eq!(edit.height, Some(3.5));
        assert!((edit.rotation.expect("rotation") - std::f64::consts::FRAC_PI_4).abs() < 1e-12);
        assert_eq!(edit.width_factor, Some(0.8));
        assert!((edit.oblique.expect("oblique") - 15.0_f64.to_radians()).abs() < 1e-12);
        assert_eq!(edit.wrap_width, Some(10.0));
        assert_eq!(edit.annotative, Some(true));
        assert_eq!(edit.layer.as_deref(), Some("DETAIL"));
        assert_eq!(edit.color.as_deref(), Some("#ff0000"));
        assert_eq!(edit.linetype.as_deref(), Some("DASHED"));
        assert_eq!(edit.lineweight.as_deref(), Some("0.35"));
        assert_eq!(edit.backwards, Some(true));
        assert_eq!(edit.upside_down, Some(false));
        assert!(edit.has_option_edits());

        // WRAP 0 is the documented clear form; the parser accepts it.
        assert_eq!(
            parse_eattedit("TITLE ROOM=B WRAP 0").and_then(|edit| edit.wrap_width),
            Some(0.0)
        );
        // Unknown justification, missing values and non-positive metrics are
        // outside the grammar.
        for text in [
            "TITLE ROOM=B JUSTIFY SIDEWAYS MIDDLE",
            "TITLE ROOM=B JUSTIFY CENTER SIDEWAYS",
            "TITLE ROOM=B STYLE",
            "TITLE ROOM=B WIDTH 0",
            "TITLE ROOM=B WRAP -1",
            "TITLE ROOM=B ANNOTATIVE MAYBE",
            "TITLE ROOM=B LAYER",
            "TITLE ROOM=B COLOR",
            "TITLE ROOM=B LINETYPE",
            "TITLE ROOM=B LINEWEIGHT",
            "TITLE ROOM=B BACKWARDS",
            "TITLE ROOM=B BACKWARDS MAYBE",
            "TITLE ROOM=B UPSIDE_DOWN",
            "TITLE ROOM=B UPSIDE_DOWN MAYBE",
            "TITLE ROOM=B UPSIDEDOWN MAYBE",
        ] {
            assert_eq!(parse_eattedit(text), None, "{text}");
        }
        // Both generation-flag spellings parse an ON/OFF boolean.
        let generation = parse_eattedit("TITLE ROOM=B BACKWARDS OFF UPSIDEDOWN ON")
            .expect("generation-flag grammar");
        assert_eq!(generation.backwards, Some(false));
        assert_eq!(generation.upside_down, Some(true));
        assert!(generation.has_option_edits());
        let definition_generation =
            parse_attribute_definition("TITLE ROOM A BACKWARDS UPSIDE_DOWN")
                .expect("definition generation flags");
        assert!(definition_generation.backwards);
        assert!(definition_generation.upside_down);
        assert_eq!(
            parse_attribute_definition("TITLE ROOM A JUSTIFY SIDEWAYS MIDDLE"),
            None
        );
        assert_eq!(parse_attribute_definition("TITLE ROOM A STYLE"), None);
    }

    #[test]
    fn battman_edit_and_remove_grammars_decode_the_definition_patch() {
        let edit = parse_battman_edit(
            "TITLE ROOM TAG \"ROOM NAME\" PROMPT \"Which room?\" DEFAULT \"A 101\" \
             MODES INVISIBLE,VERIFY,LOCK,ANNOTATIVE",
        )
        .expect("edit grammar");
        assert_eq!(edit.block, "TITLE");
        assert_eq!(edit.tag, "ROOM");
        assert_eq!(edit.new_tag.as_deref(), Some("ROOM NAME"));
        assert_eq!(edit.prompt.as_deref(), Some("Which room?"));
        assert_eq!(edit.default_value.as_deref(), Some("A 101"));
        let flags = edit.flags.expect("modes decoded");
        assert!(flags.invisible && flags.verify && flags.locked_position && flags.annotative);
        assert!(!flags.constant && !flags.preset);
        assert!(!flags.multiple_lines);
        let multiline = parse_battman_edit("TITLE ROOM MODES INVISIBLE,MULTILINE").expect("modes");
        assert!(multiline.flags.expect("modes").multiple_lines);

        // Explicit empty prompt/default clear the stored text; `MODES NONE`
        // clears every flag.
        let cleared = parse_battman_edit("TITLE ROOM PROMPT \"\" DEFAULT \"\" MODES NONE")
            .expect("clearing grammar");
        assert_eq!(cleared.prompt.as_deref(), Some(""));
        assert_eq!(cleared.default_value.as_deref(), Some(""));
        assert_eq!(cleared.flags, Some(AttributeFlags::default()));
        assert_eq!(cleared.new_tag, None);

        let remove = parse_battman_remove("TITLE \"ROOM NAME\"").expect("remove grammar");
        assert_eq!(remove.block, "TITLE");
        assert_eq!(remove.tag, "ROOM NAME");
        assert!(matches!(
            parse_battman("REMOVE TITLE ROOM"),
            Some(AttributeCommand::ManagerRemove(_))
        ));
        assert!(matches!(
            parse_battman("EDIT TITLE ROOM TAG ROOM2"),
            Some(AttributeCommand::ManagerEdit(_))
        ));
        // `BATTMAN APPLY <block>`: the manager's Apply action.
        let apply = parse_battman("APPLY TITLE").expect("apply grammar");
        assert!(
            matches!(
                apply,
                AttributeCommand::ManagerApply(ref payload) if payload.block == "TITLE"
            ),
            "{apply:?}"
        );
        let spaced = parse_battman("APPLY \"My Block\"").expect("quoted apply grammar");
        assert!(matches!(
            spaced,
            AttributeCommand::ManagerApply(ref payload) if payload.block == "My Block"
        ));
        // `BATTMAN SETTINGS APPLY ON|OFF`: the session-only switch. It is not a
        // command payload (nothing is written to the drawing).
        assert_eq!(parse_battman_settings("SETTINGS APPLY ON"), Some(true));
        assert_eq!(parse_battman_settings("settings apply off"), Some(false));
        assert_eq!(parse_battman_settings("settings APPLY On"), Some(true));
        assert_eq!(parse_battman("SETTINGS APPLY ON"), None);
    }

    #[test]
    fn battman_grammar_refuses_unmodelled_or_malformed_forms() {
        for text in [
            "",
            "EDIT",
            "EDIT TITLE",
            "EDIT TITLE ROOM",
            "EDIT \"\" ROOM TAG X",
            "EDIT TITLE ROOM TAG",
            "EDIT TITLE \"\" TAG X",
            "EDIT TITLE ROOM TAG A TAG B",
            "EDIT TITLE ROOM PROMPT A PROMPT B",
            "EDIT TITLE ROOM MODES",
            "EDIT TITLE ROOM MODES NONE,VERIFY",
            "EDIT TITLE ROOM MULTILINE",
            "EDIT TITLE ROOM UNKNOWN X",
            "REMOVE",
            "REMOVE TITLE",
            "REMOVE TITLE ROOM EXTRA",
            "REMOVE \"\" ROOM",
            "REMOVE TITLE \"\"",
            "APPLY",
            "APPLY TITLE EXTRA",
            "APPLY \"\"",
            "SETTINGS",
            "SETTINGS APPLY",
            "SETTINGS APPLY MAYBE",
            "SETTINGS APPLY ON EXTRA",
            "SETTINGS NOPE ON",
            "SETTINGS APPLY ON,OFF",
            "LIST TITLE ROOM",
        ] {
            assert_eq!(parse_battman(text), None, "{text}");
            assert_eq!(parse_battman_settings(text), None, "{text}");
        }
        // An unbalanced quote is outside every grammar.
        assert_eq!(parse_battman("EDIT TITLE ROOM PROMPT \"oops"), None);
        assert_eq!(parse_battman_settings("SETTINGS APPLY \"ON"), None);
    }

    #[test]
    fn battman_typed_lines_reach_the_argument_splitter_while_bare_battman_stays_name_only() {
        // The selector is admitted as an argument-taking base name; the tail
        // (including subcommand case) reaches `parse_battman` verbatim.
        assert_eq!(
            crate::session::typed_command_argument("BATTMAN EDIT TITLE ROOM TAG ROOM2"),
            Some(("BATTMAN", "EDIT TITLE ROOM TAG ROOM2"))
        );
        assert_eq!(
            crate::session::typed_command_argument("battman REMOVE title room"),
            Some(("BATTMAN", "REMOVE title room"))
        );
        assert_eq!(
            crate::session::typed_command_argument("BATTMAN APPLY TITLE"),
            Some(("BATTMAN", "APPLY TITLE"))
        );
        assert_eq!(
            crate::session::typed_command_argument("battman SETTINGS APPLY OFF"),
            Some(("BATTMAN", "SETTINGS APPLY OFF"))
        );
        // The bare selector stays the report/dialog path, never an argument.
        assert_eq!(crate::session::typed_command_argument("BATTMAN"), None);
    }
}
