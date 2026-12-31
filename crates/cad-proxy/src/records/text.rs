//! Typed LegacyText (types 10/11) and StyledUnicodeText (type 38) records.
//!
//! These are validated against the documented layout and retained as data:
//! legacy text bytes are codepage-dependent (never guessed as UTF-8) and styled
//! text has no render target here, so both make the stream `Partial`.

use cad_domain::{CadResult, SemanticGeometry};

use crate::ReplayState;

use super::input::{corrupt, retain, Input};
use super::{LEGACY_TEXT_RETAINED, STYLED_UNICODE_TEXT_RETAINED};

pub(super) fn decode_legacy_text(
    data: &[u8],
    record_type: u32,
    state: &mut ReplayState,
) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    input.point()?; // position
    input.point()?; // normal
    input.point()?; // direction
    if record_type == 10 {
        input.number()?; // height
        input.number()?; // width factor
        input.number()?; // oblique angle
        input.byte_text()?;
    } else {
        input.byte_text()?;
        let declared_length = input.word()? as i32;
        let processing_mode = input.word()? as i32;
        if declared_length < -1 || !matches!(processing_mode, 0 | 1) {
            return Err(corrupt(
                "proxy LegacyText record has an invalid declared length or processing mode",
            ));
        }
        input.number()?; // height
        input.number()?; // width factor
        input.number()?; // oblique angle
        input.number()?; // tracking
        for _ in 0..5 {
            input.flag()?;
        }
        input.byte_text()?; // font file
        input.byte_text()?; // big font file
    }
    input.finish()?;
    retain(state, record_type, "LegacyText", LEGACY_TEXT_RETAINED, data);
    Ok(Vec::new())
}

pub(super) fn decode_styled_unicode_text(
    data: &[u8],
    state: &mut ReplayState,
) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    input.point()?; // position
    input.point()?; // normal
    input.point()?; // direction
    let text = input.unicode_text()?;
    let declared_length = input.word()? as i32;
    let processing_mode = input.word()? as i32;
    if !matches!(processing_mode, 0 | 1) || declared_length < -1 {
        return Err(corrupt(
            "proxy StyledUnicodeText record has an invalid declared length or processing mode",
        ));
    }
    if declared_length >= 0 && declared_length as usize != text.encode_utf16().count() {
        return Err(corrupt(
            "proxy StyledUnicodeText declared length does not match its text",
        ));
    }
    input.number()?; // height
    input.number()?; // width factor
    input.number()?; // oblique angle
    input.number()?; // tracking
    for _ in 0..7 {
        input.flag()?; // five text flags plus bold and italic
    }
    input.word()?; // charset
    input.word()?; // pitch and family
    input.unicode_text()?; // family
    input.unicode_text()?; // font file
    input.unicode_text()?; // big font file
    input.finish()?;
    retain(
        state,
        38,
        "StyledUnicodeText",
        STYLED_UNICODE_TEXT_RETAINED,
        data,
    );
    Ok(Vec::new())
}
