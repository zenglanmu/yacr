//! The round-7 BIM command lines: `PHASING`, `CURTAINBYFACE`, `SHORTEN` and
//! `MITER`.
//!
//! Every numeric token is a finite signed decimal; the host owns the semantic
//! range checks (positive spacing/mullion/depth, the optional positive panel
//! thickness, the member-length bound on a shorten distance and the `(0, 90)`
//! miter angle). `PHASING` takes the whole trimmed remainder as its phase name.
//! `SHORTEN`/`MITER` take exactly two tokens: a case-insensitive `START`/`END`
//! end and the value; extra tokens are refused.

use cad_app::{
    ArchCommand, CommandId, CommandPayload, CurtainByFaceInput, MiterInput, PhasingInput,
    ShortenInput,
};

fn number(token: &str, index: usize, marker: &str) -> Result<f64, String> {
    super::super::commands::parse_signed_decimal(token).ok_or_else(|| {
        format!(
            "{marker}.payload: value {} is not a number: {token}",
            index + 1
        )
    })
}

fn steel_end(token: &str, marker: &str) -> Result<String, String> {
    match token.to_ascii_uppercase().as_str() {
        "START" => Ok("START".to_string()),
        "END" => Ok("END".to_string()),
        other => Err(format!(
            "{marker}.payload: the end must be START or END, got {other:?}"
        )),
    }
}

/// Parse one `PHASING <name>` line, refusing an empty name with
/// `phasing.payload`.
pub(crate) fn parse_phasing_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let name = argument.trim();
    if name.is_empty() {
        return Err(format!("phasing.payload: PHASING takes <name>; got {text}"));
    }
    Ok(CommandPayload::Architecture(ArchCommand::Phasing(
        PhasingInput {
            name: name.to_string(),
        },
    )))
}

/// Parse one `CURTAINBYFACE <spacing> <mullion> <depth> [PANEL <thickness>]
/// [name...]` line, refusing a malformed value with `curtainbyface.payload`.
///
/// The first token after the depth is checked for an ASCII case-insensitive
/// `PANEL` keyword: when present it requires a following thickness token (a
/// signed decimal passed through to the host, which owns the positive bound and
/// refuses zero/negative values as `curtainbyface.panel`), and the optional
/// name starts after that thickness. Otherwise the remaining tokens after the
/// depth are the name, exactly as before. A `PANEL` token in any later name
/// position is ordinary name text.
pub(crate) fn parse_curtain_by_face_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 3 {
        return Err(format!(
            "curtainbyface.payload: CURTAINBYFACE takes <spacing> <mullion> <depth> [PANEL <thickness>] [name...]; got {text}"
        ));
    }
    let spacing = number(parts[0], 0, "curtainbyface")?;
    let mullion = number(parts[1], 1, "curtainbyface")?;
    let depth = number(parts[2], 2, "curtainbyface")?;
    let (panel, name) = if parts
        .get(3)
        .is_some_and(|token| token.eq_ignore_ascii_case("PANEL"))
    {
        if parts.len() < 5 {
            return Err(format!(
                "curtainbyface.payload: PANEL takes <thickness>; got {text}"
            ));
        }
        let thickness = number(parts[4], 4, "curtainbyface")?;
        let name = (parts.len() > 5).then(|| parts[5..].join(" "));
        (Some(thickness), name)
    } else {
        let name = (parts.len() > 3).then(|| parts[3..].join(" "));
        (None, name)
    };
    Ok(CommandPayload::Architecture(ArchCommand::CurtainByFace(
        CurtainByFaceInput {
            spacing,
            mullion,
            depth,
            panel,
            name,
        },
    )))
}

/// Parse one `SHORTEN <START|END> <distance>` line, refusing a malformed value
/// with `shorten.payload`.
pub(crate) fn parse_shorten_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 2 {
        return Err(format!(
            "shorten.payload: SHORTEN takes <START|END> <distance>; got {text}"
        ));
    }
    let end = steel_end(parts[0], "shorten")?;
    let distance = number(parts[1], 1, "shorten")?;
    Ok(CommandPayload::Architecture(ArchCommand::Shorten(
        ShortenInput { end, distance },
    )))
}

/// Parse one `MITER <START|END> <angle_deg>` line, refusing a malformed value
/// with `miter.payload`.
pub(crate) fn parse_miter_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 2 {
        return Err(format!(
            "miter.payload: MITER takes <START|END> <angle_deg>; got {text}"
        ));
    }
    let end = steel_end(parts[0], "miter")?;
    let angle_deg = number(parts[1], 1, "miter")?;
    Ok(CommandPayload::Architecture(ArchCommand::Miter(
        MiterInput { end, angle_deg },
    )))
}

impl super::super::CadSession {
    pub(crate) fn phasing_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_phasing_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("PHASING", CommandId::Phasing, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn curtain_by_face_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_curtain_by_face_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("CURTAINBYFACE", CommandId::CurtainByFace, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn shorten_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_shorten_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("SHORTEN", CommandId::Shorten, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn miter_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_miter_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("MITER", CommandId::Miter, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
