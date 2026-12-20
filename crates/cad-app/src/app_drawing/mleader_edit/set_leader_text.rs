#![allow(unused_imports, unused_macros)]
use super::*;

/// Replace the annotation string of one MTEXT-content multileader.
///
/// This is the same single write path `TEXTEDIT` uses for a MULTILEADER
/// ([`MultiLeaderGeometry::with_text`]), so the derived display is rebuilt from
/// the new string and can never show the old annotation. Only the string
/// changes: `override_mask`, the style snapshot, `MLeaderText`'s
/// width/location/rotation/height/attachment, the roots, lines, `reserved` bag
/// and the plane frame are carried over.
///
/// Refusals (named, nothing written):
///
/// * `mleaderedit.content` — the leader carries content that is not MText
///   (content-less, block or tolerance); those models have no replaceable
///   annotation string this command could write;
/// * `mleaderedit.text` — the replacement is empty or whitespace-only, the same
///   rule `TEXTEDIT` and the creation path apply;
/// * `mleaderedit.text_too_long` — more than [`MAX_TOOL_TEXT_CHARS`]
///   characters, the shared text-channel bound.
///
/// The newline policy is the one authority in `text_policy`: `\r\n`, `\r` and
/// `\n` become the stored `\P` paragraph break (the form the viewport's MTEXT
/// parser interprets), and every other code passes through verbatim. `Ok(None)`
/// is the declared no-op: the stored string is already exactly the requested
/// (converted) value, so no transaction is opened.
pub(crate) fn set_leader_text(
    leader: &MultiLeaderGeometry,
    text: &str,
) -> CadResult<Option<MultiLeaderGeometry>> {
    if leader.content().kind() != MLeaderContentKind::Text {
        return Err(unsupported(
            "mleaderedit",
            "content",
            format!(
                "the multileader carries {} content, not MTEXT; only MTEXT content stores a \
                 replaceable annotation string, so block/tolerance/content-less leaders are \
                 refused rather than rewritten",
                leader.content().kind().token()
            ),
        ));
    }
    if text.trim().is_empty() {
        return Err(invalid(
            "mleaderedit",
            "text",
            "the replacement annotation text must not be empty or whitespace-only",
        ));
    }
    let characters = text.chars().count();
    if characters > crate::MAX_TOOL_TEXT_CHARS {
        return Err(invalid(
            "mleaderedit",
            "text_too_long",
            format!(
                "MLEADEREDIT TEXT allows at most {} characters, got {characters}",
                crate::MAX_TOOL_TEXT_CHARS
            ),
        ));
    }
    let stored = crate::app_drawing::text_policy::newlines_to_paragraph_breaks(text);
    if leader.text().string == stored {
        return Ok(None);
    }
    leader.with_text(&stored).map(Some)
}
