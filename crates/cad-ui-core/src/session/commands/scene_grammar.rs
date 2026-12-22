//! The `SCENE <option>` typed grammar, split out of `arguments.rs` for the
//! code-size gate.
//!
//! `SCENE SAVE <name>`, `RESTORE <name>`, `DELETE <name>`, `LIST` and
//! `RENAME <old> <new>`; the keyword is case-insensitive. SAVE/RESTORE/DELETE
//! take the trimmed remainder as one name (it may contain spaces); RENAME takes
//! exactly two quote-aware tokens, so names with spaces or quotes can be
//! written as `RENAME "old name" "new name"` (inside quotes `\"` and `\\` are
//! escapes). Unquoted `RENAME A B` keeps working. Nothing else is admitted: a
//! bare selector is refused by name and an out-of-grammar line is the
//! invalid-argument refusal.

use cad_app::SceneCommand;

/// The SketchUp `SCENE` selector.
pub const SCENE_SELECTOR: &str = "SCENE";

/// Parse one `SCENE` option line.
pub fn parse_scene_argument(argument: &str) -> Option<SceneCommand> {
    let text = argument.trim();
    let (keyword, rest) = match text.find([' ', '\t']) {
        Some(index) => (&text[..index], text[index..].trim()),
        None => (text, ""),
    };
    match keyword.to_ascii_uppercase().as_str() {
        "LIST" if rest.is_empty() => Some(SceneCommand::List),
        "SAVE" if !rest.is_empty() => Some(SceneCommand::Save(rest.to_string())),
        "RESTORE" if !rest.is_empty() => Some(SceneCommand::Restore(rest.to_string())),
        "DELETE" if !rest.is_empty() => Some(SceneCommand::Delete(rest.to_string())),
        "RENAME" if !rest.is_empty() => {
            let (from, to) = split_scene_rename_names(rest)?;
            Some(SceneCommand::Rename { from, to })
        }
        _ => None,
    }
}

/// Split the RENAME remainder into exactly two names.
///
/// A quoted token keeps spaces and accepts only `\"` and `\\` escapes; an
/// unquoted token runs to whitespace and cannot contain a quote. A quoted token
/// must end at whitespace or the end of the input, an empty name is refused and
/// control characters (other than the separating tab) are refused.
fn split_scene_rename_names(text: &str) -> Option<(String, String)> {
    if text.chars().any(|ch| ch.is_control() && ch != '\t') {
        return None;
    }
    let mut tokens: Vec<String> = Vec::new();
    let mut chars = text.chars().peekable();
    loop {
        while matches!(chars.peek(), Some(ch) if ch.is_whitespace()) {
            chars.next();
        }
        let Some(&first) = chars.peek() else { break };
        let mut token = String::new();
        if first == '"' {
            chars.next();
            let mut closed = false;
            while let Some(ch) = chars.next() {
                match ch {
                    '"' => {
                        closed = true;
                        break;
                    }
                    '\\' => match chars.next() {
                        Some('"') => token.push('"'),
                        Some('\\') => token.push('\\'),
                        _ => return None,
                    },
                    ch if ch.is_control() => return None,
                    ch => token.push(ch),
                }
            }
            if !closed || matches!(chars.peek(), Some(ch) if !ch.is_whitespace()) {
                return None;
            }
        } else {
            while let Some(&ch) = chars.peek() {
                if ch.is_whitespace() {
                    break;
                }
                if ch == '"' || ch.is_control() {
                    return None;
                }
                token.push(ch);
                chars.next();
            }
        }
        if token.is_empty() {
            return None;
        }
        tokens.push(token);
        if tokens.len() > 2 {
            return None;
        }
    }
    if tokens.len() != 2 {
        return None;
    }
    let mut tokens = tokens.into_iter();
    Some((tokens.next()?, tokens.next()?))
}

/// The stable rejection reason for a `SCENE` line outside the grammar.
pub fn invalid_scene_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (SCENE needs SAVE <name>, RESTORE <name>, LIST, DELETE \
         <name> or RENAME <old> <new>; quote names containing spaces)",
        text.trim()
    )
}
