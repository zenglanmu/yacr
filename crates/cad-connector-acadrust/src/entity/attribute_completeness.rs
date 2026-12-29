
/// Fold text-placement losses into a verdict and report each reason once.
fn attribute_completeness(
    reported: &mut BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
    losses: Vec<String>,
    handle: u64,
) -> Completeness {
    if losses.is_empty() {
        return Completeness::Complete;
    }
    for reason in &losses {
        if reported.insert(reason.clone()) {
            diagnostics.push(Diagnostic {
                object: None,
                code: "import.attribute_partial".into(),
                message: if reason == ATTRIBUTE_GENERATION_FLAG_REASON {
                    format!(
                        "attribute (handle {handle:X}) has DXF group-71 generation-flag bits this \
                         build does not model; the backwards and upside-down bits were kept"
                    )
                } else if reason == ATTRIBUTE_MULTILINE_UNMODELLED {
                    format!(
                        "attribute (handle {handle:X}) has embedded-MTEXT layout this build does \
                         not model; the multi-line flag and the text/width/height/style/\
                         line-spacing fields were kept"
                    )
                } else if reason == ATTRIBUTE_LINE_SPACING_DEGENERATE {
                    format!(
                        "attribute (handle {handle:X}) has a degenerate embedded-MTEXT \
                         line-spacing factor; the neutral factor is used instead"
                    )
                } else {
                    format!(
                        "attribute (handle {handle:X}) has a {reason} placement; the neutral value \
                         is used instead"
                    )
                },
            });
        }
    }
    Completeness::Partial(losses)
}
