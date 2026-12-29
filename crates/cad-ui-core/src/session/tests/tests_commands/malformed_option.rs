
#[test]
fn malformed_option_lines_are_refused_and_not_recorded() {
    let session = fresh_session();
    for (line, grammar) in [
        ("OVERKILL TOLERANCE -1", "OVERKILL needs TOLERANCE"),
        ("OVERKILL IGNORE THICKNESS", "THICKNESS"),
        ("REVCLOUD ARC 0", "REVCLOUD needs ARC"),
        ("WIPEOUT FRAMES MAYBE", "WIPEOUT needs FRAMES"),
        ("TEXTMASK OFFSET -1", "TEXTMASK needs OFFSET"),
        ("TXT2MTXT ORDER BOGUS", "TXT2MTXT needs COMBINE"),
    ] {
        let before = recorded(&session).len();
        let error = session.command(line).unwrap_err();
        assert!(error.contains(grammar), "{line}: {error}");
        assert_eq!(
            recorded(&session).len(),
            before,
            "{line} must not be recorded as a command"
        );
    }
}
