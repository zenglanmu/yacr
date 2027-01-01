pub const MLEDIT_SELECTOR: &str = "MLEDIT";
pub const DASH_MLEDIT_SELECTOR: &str = "-MLEDIT";
pub const MLEADER_SELECTOR: &str = "MLEADER";
pub const MLEADERALIGN_SELECTOR: &str = "MLEADERALIGN";
pub const MLEADEREDIT_SELECTOR: &str = "MLEADEREDIT";
pub const TOLERANCE_SELECTOR: &str = "TOLERANCE";

/// `MLEDIT <option> <x> <y>` / `MLEDIT BREAK <x1> <y1> <x2> <y2>`.
///
/// The four clean-up spellings need the crossing pick; `BREAK` needs the two
/// band corners. A clean-up option with four coordinate tokens or a `BREAK` with
/// two is outside the grammar and is refused by name.
pub fn parse_mledit_argument(argument: &str) -> Option<MlEditCommand> {
    let tokens = tokens(argument);
    let (word, rest) = tokens.split_first()?;
    let mode = if word.eq_ignore_ascii_case("MERGE") {
        MlEditMode::Merge
    } else if word.eq_ignore_ascii_case("CLOSED") {
        MlEditMode::Closed
    } else if word.eq_ignore_ascii_case("CROSS") {
        MlEditMode::Cross
    } else if word.eq_ignore_ascii_case("TEE") {
        MlEditMode::Tee
    } else if word.eq_ignore_ascii_case("OPEN") {
        MlEditMode::Open
    } else if word.eq_ignore_ascii_case("BREAK") {
        MlEditMode::Break
    } else {
        return None;
    };
    let first = Point3 {
        x: parse_signed_decimal(rest.first()?)?,
        y: parse_signed_decimal(rest.get(1)?)?,
        z: 0.0,
    };
    match mode {
        MlEditMode::Break => {
            if rest.len() != 4 {
                return None;
            }
            Some(MlEditCommand {
                mode,
                first,
                second: Some(Point3 {
                    x: parse_signed_decimal(rest[2])?,
                    y: parse_signed_decimal(rest[3])?,
                    z: 0.0,
                }),
            })
        }
        _ => {
            if rest.len() != 2 {
                return None;
            }
            Some(MlEditCommand {
                mode,
                first,
                second: None,
            })
        }
    }
}

/// `MLEADERALIGN <LEFT|RIGHT|CENTER> [positive spacing]`,
/// `MLEADERALIGN DISTRIBUTE [positive spacing]` or
/// `MLEADERALIGN COLUMN <positive column count> <positive spacing>`.
///
/// The four alignment modes are alternatives of one invocation, not combinable
/// flags: each invocation performs one edit, matching the single-choice Options
/// prompt. `DISTRIBUTE` (alias `D`) takes an optional positive pitch; `COLUMN`
/// (alias `COL`) takes a positive whole column count and a mandatory positive
/// pitch. A missing/extra token, a zero or signed pitch, a non-digit or zero
/// count, or any combination of two mode words is outside the grammar
/// (`mleaderalign.argument`, nothing written). The command layer re-validates the
/// payload and owns the semantic refusals (`mleaderalign.spacing`,
/// `mleaderalign.column_count`, `mleaderalign.payload`).
pub fn parse_mleaderalign_argument(argument: &str) -> Option<MLeaderAlignCommand> {
    let tokens = tokens(argument);
    let (word, rest) = tokens.split_first()?;
    if word.eq_ignore_ascii_case("DISTRIBUTE") || word.eq_ignore_ascii_case("D") {
        if rest.len() > 1 {
            return None;
        }
        let spacing = match rest.first() {
            Some(token) => Some(parse_positive_decimal(token)?),
            None => None,
        };
        return Some(MLeaderAlignCommand {
            mode: MLeaderAlignMode::Distribute,
            spacing,
            columns: None,
        });
    }
    if word.eq_ignore_ascii_case("COLUMN") || word.eq_ignore_ascii_case("COL") {
        if rest.len() != 2 {
            return None;
        }
        let count = parse_positive_usize(rest[0])?;
        let spacing = parse_positive_decimal(rest[1])?;
        return Some(MLeaderAlignCommand {
            mode: MLeaderAlignMode::Column,
            spacing: Some(spacing),
            columns: Some(count),
        });
    }
    if tokens.len() > 2 {
        return None;
    }
    let mode = if word.eq_ignore_ascii_case("LEFT") || word.eq_ignore_ascii_case("L") {
        MLeaderAlignMode::Left
    } else if word.eq_ignore_ascii_case("RIGHT") || word.eq_ignore_ascii_case("R") {
        MLeaderAlignMode::Right
    } else if word.eq_ignore_ascii_case("CENTER") || word.eq_ignore_ascii_case("C") {
        MLeaderAlignMode::Center
    } else {
        return None;
    };
    let spacing = match tokens.get(1) {
        Some(token) => Some(parse_positive_decimal(token)?),
        None => None,
    };
    Some(MLeaderAlignCommand {
        mode,
        spacing,
        columns: None,
    })
}
/// A positive whole count: ASCII digits only (no sign, fraction or exponent),
/// parsed into `usize` and strictly greater than zero.
fn parse_positive_usize(token: &str) -> Option<usize> {
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let value = token.parse::<usize>().ok()?;
    (value > 0).then_some(value)
}

/// `MLEADER [STYLE <name>] [DOGLEG <length>] [DOGLEGANGLE <degrees>]
/// [ATTACH <1-3> <0-10>] [TEXTANGLE <mode>] [PATHTYPE LINE|SPLINE]
/// [CONTENT MTEXT|BLOCK <name>|TOLERANCE] <arrow_x> <arrow_y> <landing_x>
/// <landing_y> [text…]`.
///
/// The options are optional, order-independent and may each appear once; they
/// must come **before** the four coordinates, and everything after them is the
/// annotation text (internal/trailing spaces preserved, only the leading separator
/// dropped — the same policy as `TOLERANCE`). A duplicated option, a missing
/// value or a non-numeric coordinate is outside the grammar.
///
/// `DOGLEGANGLE` takes **degrees** on the line and converts once to the radian
/// payload field; `ATTACH` takes the raw DXF attachment codes (horizontal, then
/// vertical) and leaves the range check to the command layer, which refuses by
/// name with the accepted codes. `STYLE` takes one `MLEADERSTYLE` name token
/// (a name containing spaces is outside this line grammar; `MLEADERSTYLE SET`
/// covers it) and resolves against the drawing's table in the command layer,
/// which refuses an unknown name by name.
///
/// `CONTENT <kind>` selects the annotation: `MTEXT` (the default, storing the
/// trailing text), `TOLERANCE` (the trailing text is the `|`-separated
/// feature-control frame string) or `BLOCK <name>` (one name token; the leader
/// carries the inserted block and takes no trailing text — the command layer
/// refuses text by name and resolves the block against the drawing). The
/// command layer owns the semantic refusals (`mleader.block_missing`,
/// `mleader.block_text_unexpected`, `mleader.tolerance_text_required`).
///
/// `PATHTYPE LINE|SPLINE` selects the created leader line's own path type
/// (`LEADER_LINE 170`, override bit `1`); omitted, the resolved style path
/// applies. `INVISIBLE` is outside the creation grammar — creation derives a
/// displayable path (the command layer refuses an invisible path by name when
/// one reaches it from a programmatic payload).
///
/// `PATH <count> <x1> <y1> … <xcount> <ycount> [text…]` is the **multi-vertex**
/// creation form: `count` is the number of supplied leader points, the first is
/// the arrow, the last the landing point and every point between them is an
/// extra leader bend. `count` must be between `2` and
/// [`MAX_CREATED_LEADER_VERTICES`]; outside that range the line is the named
/// [`MLeaderParseError::PointBudget`] refusal. The count is mandatory so the
/// coordinate run is unambiguous even when the annotation text starts with a
/// number (the legacy four-coordinate form reads **exactly** four numbers and
/// treats the rest as text, byte for byte unchanged). `PATH` terminates the
/// option prefix: the tokens after its last coordinate are the annotation text,
/// exactly like the text tail of the legacy form. The old four-coordinate form
/// is the two-point case and yields the same creation as `PATH 2 <x1> <y1>
/// <x2> <y2>`.
///
/// `TEXTANGLE <mode>` (alias: `ANGLE`) is the AutoCAD **angle constraint**. It
/// takes a **mode**, not an angle, because DXF `174`/`175` stores an angle
/// *type*: `HORIZONTAL` (`1`), `PARALLEL` (`0`) or `OPTIMIZED` (`2`). A number is
/// refused by name ([`MLeaderTextAngleError::RotationAngle`]) rather than guessed
/// into a mode, and so is an unknown word
/// ([`MLeaderTextAngleError::UnknownMode`]).
pub fn parse_mleader_argument(argument: &str) -> Result<MLeaderCreateInput, MLeaderParseError> {
    let mut rest = argument.trim_start();
    let mut style: Option<String> = None;
    let mut dogleg_length: Option<f64> = None;
    let mut dogleg_angle: Option<f64> = None;
    let mut attachment: Option<MLeaderAttachment> = None;
    let mut text_angle: Option<MLeaderTextAngle> = None;
    let mut path_type: Option<MLeaderPathType> = None;
    let mut content: Option<MLeaderContentSpec> = None;
    loop {
        let Some((word, after_word)) = split_first_token(rest) else {
            return Err(MLeaderParseError::Invalid);
        };
        let (value, after_value) =
            split_first_token(after_word).ok_or(MLeaderParseError::Invalid)?;
        if word.eq_ignore_ascii_case("TEXTANGLE") || word.eq_ignore_ascii_case("ANGLE") {
            if text_angle.is_some() {
                return Err(MLeaderParseError::Invalid);
            }
            text_angle = Some(parse_text_angle_mode(value)?);
            rest = after_value;
        } else if word.eq_ignore_ascii_case("STYLE") {
            if style.is_some() {
                return Err(MLeaderParseError::Invalid);
            }
            style = Some(value.to_string());
            rest = after_value;
        } else if word.eq_ignore_ascii_case("DOGLEG") {
            if dogleg_length.is_some() {
                return Err(MLeaderParseError::Invalid);
            }
            dogleg_length = Some(parse_positive_decimal(value).ok_or(MLeaderParseError::Invalid)?);
            rest = after_value;
        } else if word.eq_ignore_ascii_case("DOGLEGANGLE") {
            if dogleg_angle.is_some() {
                return Err(MLeaderParseError::Invalid);
            }
            let degrees = parse_signed_decimal(value).ok_or(MLeaderParseError::Invalid)?;
            dogleg_angle = Some(degrees.to_radians());
            rest = after_value;
        } else if word.eq_ignore_ascii_case("CONTENT") {
            if content.is_some() {
                return Err(MLeaderParseError::Invalid);
            }
            // The three spellings are the stored content kinds: `MTEXT` (the
            // default), `BLOCK <name>` (one name token — a name with spaces is
            // outside this line grammar, as with `STYLE`) and `TOLERANCE` (whose
            // frame text is the ordinary trailing remainder).
            if value.eq_ignore_ascii_case("MTEXT") {
                content = Some(MLeaderContentSpec::MText);
                rest = after_value;
            } else if value.eq_ignore_ascii_case("TOLERANCE") {
                content = Some(MLeaderContentSpec::Tolerance);
                rest = after_value;
            } else if value.eq_ignore_ascii_case("BLOCK") {
                let (name, after_name) =
                    split_first_token(after_value).ok_or(MLeaderParseError::Invalid)?;
                content = Some(MLeaderContentSpec::Block(name.to_string()));
                rest = after_name;
            } else {
                return Err(MLeaderParseError::Invalid);
            }
        } else if word.eq_ignore_ascii_case("PATHTYPE") {
            if path_type.is_some() {
                return Err(MLeaderParseError::Invalid);
            }
            if value.eq_ignore_ascii_case("LINE") {
                path_type = Some(MLeaderPathType::StraightLineSegments);
            } else if value.eq_ignore_ascii_case("SPLINE") {
                path_type = Some(MLeaderPathType::Spline);
            } else {
                return Err(MLeaderParseError::Invalid);
            }
            rest = after_value;
        } else if word.eq_ignore_ascii_case("ATTACH") {
            if attachment.is_some() {
                return Err(MLeaderParseError::Invalid);
            }
            let point = parse_attachment_code(value).ok_or(MLeaderParseError::Invalid)?;
            let (left_token, after_left) =
                split_first_token(after_value).ok_or(MLeaderParseError::Invalid)?;
            let left = parse_attachment_code(left_token).ok_or(MLeaderParseError::Invalid)?;
            attachment = Some(MLeaderAttachment { point, left });
            rest = after_left;
        } else if word.eq_ignore_ascii_case("PATH") {
            // `PATH <count> <x1> <y1> … <xcount> <ycount>`: the multi-vertex
            // creation form. The count is a plain non-negative integer and must
            // fall inside the creation budget; out of range is the named
            // `mleader.point_budget` refusal (not a syntax error).
            if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(MLeaderParseError::Invalid);
            }
            let count = value
                .parse::<usize>()
                .map_err(|_| MLeaderParseError::Invalid)?;
            if !(2..=MAX_CREATED_LEADER_VERTICES).contains(&count) {
                return Err(MLeaderParseError::PointBudget(count));
            }
            let mut points = Vec::with_capacity(count);
            let mut after_points = after_value;
            for _ in 0..count {
                let (x_token, after_x) =
                    split_first_token(after_points).ok_or(MLeaderParseError::Invalid)?;
                let x = parse_signed_decimal(x_token).ok_or(MLeaderParseError::Invalid)?;
                let (y_token, after_y) =
                    split_first_token(after_x).ok_or(MLeaderParseError::Invalid)?;
                let y = parse_signed_decimal(y_token).ok_or(MLeaderParseError::Invalid)?;
                points.push(Point3 { x, y, z: 0.0 });
                after_points = after_y;
            }
            let arrow = points[0];
            let landing = *points.last().expect("count is at least two");
            return Ok(MLeaderCreateInput {
                arrow,
                landing,
                text: after_points.trim_start().to_string(),
                style,
                dogleg_length,
                dogleg_angle,
                attachment,
                text_angle,
                path_type,
                content,
                bends: Some(points[1..points.len() - 1].to_vec()),
            });
        } else {
            // The first non-option token is the arrow X: the options are a prefix.
            break;
        }
    }
    let mut coordinates = [0.0_f64; 4];
    for slot in &mut coordinates {
        let (token, after) = split_first_token(rest).ok_or(MLeaderParseError::Invalid)?;
        *slot = parse_signed_decimal(token).ok_or(MLeaderParseError::Invalid)?;
        rest = after;
    }
    Ok(MLeaderCreateInput {
        arrow: Point3 {
            x: coordinates[0],
            y: coordinates[1],
            z: 0.0,
        },
        landing: Point3 {
            x: coordinates[2],
            y: coordinates[3],
            z: 0.0,
        },
        text: rest.trim_start().to_string(),
        style,
        dogleg_length,
        dogleg_angle,
        attachment,
        text_angle,
        path_type,
        content,
        bends: None,
    })
}

/// One `TEXTANGLE` mode token.
///
/// A numeric token is answered with its own refusal: the stored group is an
/// angle *type*, so `90` (or `nan`/`inf`) names a quantity the field cannot hold,
/// and clamping it into a mode would be a guess.
fn parse_text_angle_mode(token: &str) -> Result<MLeaderTextAngle, MLeaderParseError> {
    if let Some(mode) = MLeaderTextAngle::from_token(token) {
        return Ok(mode);
    }
    // A number (finite or not) is a different quantity; `parse::<f64>` admits
    // `90`, `1e2`, `nan` and `inf` alike, and each is refused as a rotation.
    let error = if token.parse::<f64>().is_ok() {
        MLeaderTextAngleError::RotationAngle(token.to_string())
    } else {
        MLeaderTextAngleError::UnknownMode(token.to_string())
    };
    Err(MLeaderParseError::TextAngle(error))
}

/// One raw DXF attachment code (a plain non-negative integer).
fn parse_attachment_code(token: &str) -> Option<i16> {
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    token.parse::<i16>().ok()
}

/// The parsed `MLEADER` creation line (see [`parse_mleader_argument`]).
#[derive(Debug, Clone, PartialEq)]
pub struct MLeaderCreateInput {
    pub arrow: Point3,
    pub landing: Point3,
    /// Extra leader vertices strictly between `arrow` and the landing point
    /// (`PATH <count> …`): `None` for the legacy four-coordinate form and
    /// `Some(empty)` when `PATH 2 …` was typed. The created line is
    /// `[arrow, bends…, dogleg_start]`, so the count includes the first and last
    /// supplied points.
    pub bends: Option<Vec<Point3>>,
    /// The annotation text. An empty remainder is **not** a grammar error: it
    /// creates a content-less leader (arrow, leader line and dogleg only).
    pub text: String,
    /// The requested `MLEADERSTYLE` name, or `None` for the session's current
    /// style (resolved and refused in the command layer).
    pub style: Option<String>,
    /// The requested dogleg length, or `None` for the resolved style value.
    pub dogleg_length: Option<f64>,
    /// The requested dogleg direction in radians, or `None` for the derived side.
    pub dogleg_angle: Option<f64>,
    /// The requested text attachment pair, or `None` for the style/default pair.
    pub attachment: Option<MLeaderAttachment>,
    /// The requested text angle type, or `None` for the resolved style value.
    pub text_angle: Option<MLeaderTextAngle>,
    /// The requested leader path type (`LINE` or `SPLINE`), or `None` for the
    /// resolved style path.
    pub path_type: Option<MLeaderPathType>,
    /// The requested annotation content kind, or `None` for the text-driven
    /// default (MText, or content-less for an empty text).
    pub content: Option<MLeaderContentSpec>,
}

/// Why a `MLEADER` typed line produced no creation payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MLeaderParseError {
    /// Tokens outside the documented grammar (nothing to write).
    Invalid,
    /// The `TEXTANGLE`/`ANGLE` option named a value the stored field cannot hold.
    TextAngle(MLeaderTextAngleError),
    /// `PATH <count>` named a point count outside the creation budget
    /// `2..=MAX_CREATED_LEADER_VERTICES` (the named `mleader.point_budget`
    /// refusal; nothing to write).
    PointBudget(usize),
}

/// A `TEXTANGLE` token this line cannot store.
///
/// The group (`174` entity, `175` style) holds an angle **type** — one of three
/// codes — so both a word outside the three modes and a numeric rotation are
/// named refusals rather than guesses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MLeaderTextAngleError {
    /// A word that is not `HORIZONTAL`, `PARALLEL` or `OPTIMIZED`.
    UnknownMode(String),
    /// A numeric token (degrees, exponent, `nan` or `inf`): the field stores a
    /// mode, not a rotation.
    RotationAngle(String),
}

impl MLeaderTextAngleError {
    /// The stable refusal code of this option.
    pub fn code(&self) -> &'static str {
        "mleader.option_text_angle"
    }

    /// Why the token cannot be stored, naming the group and the accepted modes.
    pub fn detail(&self) -> String {
        match self {
            Self::UnknownMode(token) => format!(
                "'{token}' is not a text angle mode; group 174 (entity) / 175 (MLEADERSTYLE, \
                 mask 0x2000) stores an angle *type*, not a rotation, and the three accepted \
                 modes are HORIZONTAL (1), PARALLEL (0) and OPTIMIZED (2)"
            ),
            Self::RotationAngle(token) => format!(
                "'{token}' is a rotation angle, but group 174 (entity) / 175 (MLEADERSTYLE, mask \
                 0x2000) stores an angle *type*; nothing in this build writes a per-entity text \
                 rotation for a created leader, so the value cannot be stored — use HORIZONTAL \
                 (1), PARALLEL (0) or OPTIMIZED (2). A non-finite angle is refused for the same \
                 reason"
            ),
        }
    }
}

/// `MLEADEREDIT ADD <x> <y>` / `REMOVE <index>` / `ADDVERTEX <line> <index>
/// <x> <y>` / `REMOVEVERTEX <line> <index>` / `PATHTYPE <index> <type>` /
/// `ARROWSIZE <index> <size>` / `BYSTYLE <index> <field>` / `TEXT <text…>`.
///
/// The indices are plain non-negative `usize` (0-based), the arrowhead size a
/// strictly positive plain decimal and the vertex coordinates signed decimals on
/// the flat work plane (`z = 0`); the command layer checks the line index against
/// the leader's stored line list, the vertex index against the line's vertex
/// list, the vertex count/budget, the coplanarity and the consecutive
/// coincidence, so an out-of-range index or an unusable value is its named
/// refusal, not a grammar error. `ADDVERTEX`/`REMOVEVERTEX` are **vertex** edits
/// of one leader line and never change the meaning of `ADD`/`REMOVE`, which add
/// and remove whole leader **lines**. `TEXT` takes the whole remainder verbatim
/// (internal spaces preserved, only the leading separator dropped), like the
/// `MLEADER` creation tail and `TOLERANCE`'s frame text; an empty remainder is
/// admitted here so the command layer answers with its own `mleaderedit.text`
/// refusal.
pub fn parse_mleaderedit_argument(argument: &str) -> Option<MLeaderEditCommand> {
    let tokens = tokens(argument);
    let (word, rest) = tokens.split_first()?;
    let action = if word.eq_ignore_ascii_case("TEXT") {
        // The annotation string is content, not grammar: keep its spelling and
        // its internal separators exactly as typed. Only the whitespace after
        // the keyword is a separator.
        let (_, tail) = split_first_token(argument.trim_start())?;
        MLeaderEditAction::SetText {
            text: tail.trim_start().to_string(),
        }
    } else if word.eq_ignore_ascii_case("ADD") {
        if rest.len() != 2 {
            return None;
        }
        MLeaderEditAction::Add {
            arrow: Point3 {
                x: parse_signed_decimal(rest[0])?,
                y: parse_signed_decimal(rest[1])?,
                z: 0.0,
            },
        }
    } else if word.eq_ignore_ascii_case("REMOVE") {
        if rest.len() != 1 {
            return None;
        }
        MLeaderEditAction::Remove {
            line_index: parse_line_index(rest[0])?,
        }
    } else if word.eq_ignore_ascii_case("ADDVERTEX") {
        if rest.len() != 4 {
            return None;
        }
        MLeaderEditAction::AddVertex {
            line_index: parse_line_index(rest[0])?,
            vertex_index: parse_line_index(rest[1])?,
            vertex: Point3 {
                x: parse_signed_decimal(rest[2])?,
                y: parse_signed_decimal(rest[3])?,
                z: 0.0,
            },
        }
    } else if word.eq_ignore_ascii_case("REMOVEVERTEX") {
        if rest.len() != 2 {
            return None;
        }
        MLeaderEditAction::RemoveVertex {
            line_index: parse_line_index(rest[0])?,
            vertex_index: parse_line_index(rest[1])?,
        }
    } else if word.eq_ignore_ascii_case("PATHTYPE") {
        if rest.len() != 2 {
            return None;
        }
        MLeaderEditAction::SetPathType {
            line_index: parse_line_index(rest[0])?,
            path_type: parse_line_path_type(rest[1])?,
        }
    } else if word.eq_ignore_ascii_case("ARROWSIZE") {
        if rest.len() != 2 {
            return None;
        }
        MLeaderEditAction::SetArrowheadSize {
            line_index: parse_line_index(rest[0])?,
            size: parse_positive_decimal(rest[1])?,
        }
    } else if word.eq_ignore_ascii_case("BYSTYLE") {
        if rest.len() != 2 {
            return None;
        }
        MLeaderEditAction::ClearOverride {
            line_index: parse_line_index(rest[0])?,
            field: parse_line_override_field(rest[1])?,
        }
    } else {
        return None;
    };
    Some(MLeaderEditCommand { action })
}

/// A 0-based leader-line index (a plain non-negative `usize`).
fn parse_line_index(token: &str) -> Option<usize> {
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    token.parse::<usize>().ok()
}

/// `LINE` / `SPLINE` / `INVISIBLE`: the three DXF leader path types (`170`).
fn parse_line_path_type(token: &str) -> Option<MLeaderPathType> {
    if token.eq_ignore_ascii_case("LINE") {
        Some(MLeaderPathType::StraightLineSegments)
    } else if token.eq_ignore_ascii_case("SPLINE") {
        Some(MLeaderPathType::Spline)
    } else if token.eq_ignore_ascii_case("INVISIBLE") {
        Some(MLeaderPathType::Invisible)
    } else {
        None
    }
}

/// `PATH` / `ARROW`: the two per-line overrides this build can set and clear.
fn parse_line_override_field(token: &str) -> Option<MLeaderLineOverrideField> {
    if token.eq_ignore_ascii_case("PATH") {
        Some(MLeaderLineOverrideField::PathType)
    } else if token.eq_ignore_ascii_case("ARROW") {
        Some(MLeaderLineOverrideField::ArrowheadSize)
    } else {
        None
    }
}

/// `TOLERANCE <x> <y> <text>`.
///
/// The two coordinates are signed plain decimals on the flat work plane
/// (`z = 0`); everything after them is the frame text with internal/trailing
/// spaces preserved (only the leading separator whitespace is dropped). An empty
/// remainder is kept as an empty string so the command layer can answer with its
/// own `tolerance.text` refusal instead of a grammar error.
pub fn parse_tolerance_argument(argument: &str) -> Option<ToleranceCommand> {
    let text = argument.trim_start();
    let (x, rest) = split_first_token(text)?;
    let (y, rest) = split_first_token(rest)?;
    Some(ToleranceCommand {
        origin: Point3 {
            x: parse_signed_decimal(x)?,
            y: parse_signed_decimal(y)?,
            z: 0.0,
        },
        text: rest.trim_start().to_string(),
    })
}

/// Split off the first whitespace-delimited token (the remainder is untrimmed).
fn split_first_token(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    let token = &text[..end];
    if token.is_empty() {
        return None;
    }
    Some((token, &text[end..]))
}

fn tokens(argument: &str) -> Vec<&str> {
    argument.split_whitespace().collect()
}
