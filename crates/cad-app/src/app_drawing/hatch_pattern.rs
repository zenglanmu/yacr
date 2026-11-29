//! AutoCAD `.pat` pattern library (`HATCH` pattern definitions by name).
//!
//! This module is the single reader of `.pat` definition text:
//!
//! ```text
//! ; a comment
//! *NAME, description
//! angle, base-x, base-y, delta-x, delta-y [, dash ...]
//! ```
//!
//! The three built-in HATCH patterns are themselves `.pat` text
//! ([`BUILTIN_PATTERN_TEXT`], our ADR U-1 transcription), parsed once per process
//! by [`PatternLibrary::builtin`], so **every** predefined HATCH resolves its rows
//! through this loader (header name → rows → hatch-plane frame). A user
//! `acad.pat`/`acadiso.pat` file goes through the same [`PatternLibrary::parse`]
//! and [`PatternLibrary::resolve`].
//!
//! **One loader, every entrance**: the HATCH tool parameter `hatchPattern` is a
//! closed **1-based index** over the implemented (built-in) library, `HATCH
//! PATTERN <name>` / `HATCHEDIT PATTERN <name>` select a built-in name from it, and
//! `HATCH PATTERNFILE <path.pat> [<name>]` / `HATCHEDIT PATTERNFILE …` apply a user
//! `.pat` entry parsed from text the **host** read (see
//! [`super::hatch_edit_pattern_file`] for the shared resolution). No user pattern
//! is ever silently accepted, approximated or clamped onto a built-in: an
//! unparsable file, an ambiguous file and a name in neither source are named
//! refusals.
//!
//! Split into its own file to keep every code file inside the 1000-line gate.

#![allow(unused_imports, unused_macros)]
use super::*;

#[cfg(test)]
mod pattern_library_tests {
    //! `.pat` library contracts (inline: the module is private to `app_drawing`,
    //! so the crate-level test modules cannot reach it).

    use super::*;
    use cad_domain::hatch::predefined_patterns;

    /// Parse a library and return its refusal message.
    fn refusal(text: &str) -> String {
        match PatternLibrary::parse(text) {
            Ok(library) => panic!("expected a refusal, got {library:?}"),
            Err(CadError::InvalidInput(message)) | Err(CadError::Unsupported(message)) => message,
            Err(other) => panic!("expected a named refusal, got {other:?}"),
        }
    }

    #[test]
    fn hatch_builtin_pat_library_matches_the_predefined_table() {
        let library = PatternLibrary::builtin();
        let table = predefined_patterns();
        assert_eq!(library.definitions().len(), table.len());
        for (definition, entry) in library.definitions().iter().zip(table) {
            assert_eq!(definition.name(), entry.name, "name and order");
            // The public table conversion and the parsed `.pat` rows must produce
            // the identical domain pattern (this is the anti-drift pin for the two
            // transcriptions of the same numbers).
            assert_eq!(
                definition.to_hatch_pattern(2.0, 30.0, true),
                entry.to_hatch_pattern(2.0, 30.0, true),
                "pattern {}",
                entry.name
            );
        }
    }

    #[test]
    fn hatch_pat_library_parses_comments_names_rows_and_resolves_by_name() {
        let library = PatternLibrary::parse(
            "; a comment line\r\n\
             *LADDER, rungs\r\n\
             0, 0,0, 0,.5\r\n\
             90, 0,0, 1,0, .25,-.25 ; a trailing comment\r\n\
             \r\n\
             *SOLIDISH, one solid family\r\n\
             45, 1,2, .5,.5\r\n",
        )
        .expect("a well-formed library parses");
        assert_eq!(library.definitions().len(), 2);

        let ladder = library
            .resolve("  ladder ")
            .expect("trimmed, case-insensitive");
        assert_eq!(ladder.name(), "LADDER");
        let pattern = ladder.to_hatch_pattern(2.0, 0.0, false);
        assert_eq!(pattern.name, "LADDER");
        assert_eq!(pattern.lines.len(), 2);
        // Row 1: angle 0, so the offset is stored unchanged.
        assert_eq!(pattern.lines[0].angle, 0.0);
        assert_eq!(pattern.lines[0].base_x, 0.0);
        assert_eq!(pattern.lines[0].offset_y, 0.5);
        assert!(pattern.lines[0].dashes.is_empty());
        // Row 2: angle 90, so the (1, 0) delta rotates onto -X in the plane frame.
        assert!((pattern.lines[1].angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        assert!(pattern.lines[1].offset_x.abs() < 1e-12);
        assert!((pattern.lines[1].offset_y - 1.0).abs() < 1e-12);
        assert_eq!(pattern.lines[1].dashes, vec![0.25, -0.25]);

        // The double flag adds the perpendicular family (the same composition the
        // built-in patterns get).
        let doubled = ladder.to_hatch_pattern(1.0, 0.0, true);
        assert_eq!(doubled.families().len(), 4);
        assert!(library.resolve("solidish").is_ok());
    }

    #[test]
    fn hatch_pat_row_rotation_sets_the_plane_frame_offset() {
        let library =
            PatternLibrary::parse("*ROT, ninety\n90, 0,0, 0,.5\n").expect("one rotated row");
        let pattern = library
            .resolve("ROT")
            .unwrap()
            .to_hatch_pattern(1.0, 0.0, false);
        let families = pattern.families();
        assert_eq!(families.len(), 1);
        let spacing = families[0].offset[0].hypot(families[0].offset[1]);
        assert!((spacing - 0.5).abs() < 1e-12, "spacing {spacing}");
        // The family direction is the row angle plus the hatch angle.
        assert!((families[0].angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    }

    #[test]
    fn hatch_pat_missing_name_and_out_of_range_index_are_refused_by_name() {
        let library = PatternLibrary::parse("*ONLY, one\n0, 0,0, 0,1\n").expect("one pattern");
        let message = match library.resolve("ANSI31") {
            Err(CadError::InvalidInput(message)) => message,
            Err(other) => panic!("expected InvalidInput, got {other:?}"),
            Ok(_) => panic!("a missing name must be refused"),
        };
        assert!(
            message.starts_with("hatch.pattern_missing: pattern 'ANSI31'"),
            "{message}"
        );
        assert!(
            message.contains("ONLY"),
            "the message lists the library: {message}"
        );
        for index in [0.0, 2.0, 1.5, f64::NAN] {
            let message = match library.pattern_at_index(index) {
                Err(CadError::InvalidInput(message)) => message,
                other => panic!("index {index}: expected a refusal, got {other:?}"),
            };
            assert!(
                message.starts_with(&format!("HATCH pattern index {index} is not"))
                    || message.starts_with("HATCH pattern index NaN"),
                "{message}"
            );
        }
        assert_eq!(library.pattern_at_index(1.0).unwrap().name(), "ONLY");
    }

    #[test]
    fn hatch_pat_unsupported_constructs_are_refused_not_skipped() {
        // (library text, expected stable code prefix)
        let cases = [
            ("0, 0,0, 0,1\n", "hatch.pattern_file_syntax: line 1"),
            (
                "*BAD, rows\n0, 0,0, 0\n",
                "hatch.pattern_file_syntax: line 2",
            ),
            (
                "*BAD, rows\n0, 0,0, x,1\n",
                "hatch.pattern_file_syntax: line 2",
            ),
            (
                "*BAD, rows\n0, 0,0, 0,NaN\n",
                "hatch.pattern_file_syntax: line 2",
            ),
            (
                "*BAD, rows\n0, 0,0, 0,0\n",
                "hatch.pattern_file_spacing: line 2",
            ),
            (
                "*BAD, rows\n0, 0,0, 0,1, 0,0\n",
                "hatch.pattern_file_syntax: line 2",
            ),
            (
                "*DUP, one\n0, 0,0, 0,1\n*dup, two\n0, 0,0, 0,1\n",
                "hatch.pattern_file_duplicate: line 3",
            ),
            (
                "*EMPTY, no rows\n",
                "hatch.pattern_file_no_rows: pattern 'EMPTY'",
            ),
            (
                "*, unnamed\n0, 0,0, 0,1\n",
                "hatch.pattern_file_name: line 1",
            ),
            (
                "*BAD NAME, spaces\n0, 0,0, 0,1\n",
                "hatch.pattern_file_name: line 1",
            ),
            (
                "; only a comment\n",
                "hatch.pattern_file_syntax: the pattern library holds no",
            ),
        ];
        for (text, expected) in cases {
            let message = refusal(text);
            assert!(
                message.starts_with(expected),
                "{message} (expected {expected})"
            );
        }
        // The pattern budget is a named refusal too, never a silent truncation.
        let mut many = String::from("*MANY, rows\n");
        for _ in 0..PATTERN_LIBRARY_MAX_ROWS {
            many.push_str("0, 0,0, 0,1\n");
        }
        many.push_str("0, 0,0, 0,1\n");
        assert!(refusal(&many).starts_with("hatch.pattern_file_budget:"));
    }
}
mod builtin_pattern_text;
pub(crate) use builtin_pattern_text::{
    parse_pattern_row, pattern_file_refusal, validate_pattern_name, PatternDefinition,
    PatternLibrary, PatternRow, BUILTIN_PATTERN_TEXT, PATTERN_LIBRARY_MAX_NAME,
    PATTERN_LIBRARY_MAX_PATTERNS, PATTERN_LIBRARY_MAX_ROWS,
};
