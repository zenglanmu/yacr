//! Typed `INSERTCOMPONENT`, `REPLACECOMPONENT`, `EXPLODEASSEMBLY`, `MIRRORCOMPONENT`
//! and `MATE` command-line forms.

use cad_app::{
    AssemblyInsertComponent, AssemblyMateSpec, CommandId, CommandPayload, ComponentPatternInput,
    ComponentPatternMode, ExplodeInput, ExtendedCommandId, MirrorComponentInput,
    ReplaceComponentInput,
};
use cad_domain::assembly::MateKind;
use cad_domain::{Point3, WorldAxis};

use super::commands::parse_signed_decimal;

const COMPONENTPATTERN_ARGUMENT: &str = "componentpattern.argument: COMPONENTPATTERN takes \
LINEAR <count> <dx> <dy> <dz> or CIRCULAR <count> <angle_deg> <cx> <cy> <cz>";

const INSERTCOMPONENT_ARGUMENT: &str = "insertcomponent.invalid: INSERTCOMPONENT takes \
    [<name>] <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>]";

const EXPLODEASSEMBLY_ARGUMENT: &str =
    "explode.argument: EXPLODEASSEMBLY takes three finite numbers dx dy dz";
const MIRRORCOMPONENT_ARGUMENT: &str =
    "mirrorcomponent.argument: MIRRORCOMPONENT takes X, Y or Z and an optional plane offset";
const MATEFLIP_ARGUMENT: &str =
    "mateflip.argument: MATEFLIP takes no argument or one mate number starting at 1";
const INSERTCOMPONENT_OPTION_VALUE: &str =
    "insertcomponent.invalid: the Z, ROTATE and SCALE options take one finite number each";
const INSERTCOMPONENT_OPTION_REPEAT: &str =
    "insertcomponent.invalid: the Z, ROTATE and SCALE options may each appear at most once";
const INSERTCOMPONENT_FINITE: &str = "insertcomponent.invalid: the insertion point must be finite";

/// Parse `INSERTCOMPONENT [<name>] <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>]`.
///
/// The optional `Z`, `ROTATE` and `SCALE` keyword pairs are stripped from the
/// end in any order, at most once each; their values must be finite `f64`s.
/// The positivity of `SCALE` is a host semantic rule (`insertcomponent.scale`),
/// matching how `ROTATE` only carries a finite number here and its bound lives
/// in the host. The remaining last two tokens are `x` and `y` (finite `f64`s)
/// and every earlier token joins into the block name, so a block literally
/// named `Z` still parses (`Z 1 2` leaves `1 2` as the last two tokens, not a
/// keyword pair).
pub(super) fn parse_insertcomponent_argument(
    argument: &str,
) -> Result<AssemblyInsertComponent, &'static str> {
    let mut parts: Vec<&str> = argument.split_whitespace().collect();
    let mut z: Option<f64> = None;
    let mut rotation: Option<f64> = None;
    let mut scale: Option<f64> = None;
    while parts.len() >= 2 {
        let keyword = parts[parts.len() - 2];
        let is_z = keyword.eq_ignore_ascii_case("Z");
        let is_rotate = keyword.eq_ignore_ascii_case("ROTATE");
        let is_scale = keyword.eq_ignore_ascii_case("SCALE");
        if !is_z && !is_rotate && !is_scale {
            break;
        }
        let value = parts[parts.len() - 1]
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .ok_or(INSERTCOMPONENT_OPTION_VALUE)?;
        let slot = if is_z {
            &mut z
        } else if is_rotate {
            &mut rotation
        } else {
            &mut scale
        };
        if slot.is_some() {
            return Err(INSERTCOMPONENT_OPTION_REPEAT);
        }
        *slot = Some(value);
        parts.truncate(parts.len() - 2);
    }
    if parts.len() < 2 {
        return Err(INSERTCOMPONENT_ARGUMENT);
    }
    let y = parts[parts.len() - 1]
        .parse::<f64>()
        .map_err(|_| INSERTCOMPONENT_ARGUMENT)?;
    let x = parts[parts.len() - 2]
        .parse::<f64>()
        .map_err(|_| INSERTCOMPONENT_ARGUMENT)?;
    if !(x.is_finite() && y.is_finite()) {
        return Err(INSERTCOMPONENT_FINITE);
    }
    let name = (parts.len() > 2).then(|| parts[..parts.len() - 2].join(" "));
    Ok(AssemblyInsertComponent {
        name,
        insertion: Point3 {
            x,
            y,
            z: z.unwrap_or(0.0),
        },
        rotation_deg: rotation.unwrap_or(0.0),
        scale: scale.unwrap_or(1.0),
    })
}

/// Parse `EXPLODEASSEMBLY <dx> <dy> <dz>`: exactly three finite signed decimals.
///
/// The zero vector is admitted by this grammar and refused by the host with
/// `explode.direction_invalid`; the host also owns the selection, INSERT and
/// transaction rules.
pub(super) fn parse_explodeassembly_argument(argument: &str) -> Result<ExplodeInput, &'static str> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 3 {
        return Err(EXPLODEASSEMBLY_ARGUMENT);
    }
    let dx = parse_signed_decimal(parts[0]).ok_or(EXPLODEASSEMBLY_ARGUMENT)?;
    let dy = parse_signed_decimal(parts[1]).ok_or(EXPLODEASSEMBLY_ARGUMENT)?;
    let dz = parse_signed_decimal(parts[2]).ok_or(EXPLODEASSEMBLY_ARGUMENT)?;
    Ok(ExplodeInput { dx, dy, dz })
}

fn parse_componentpattern_count(token: &str) -> Result<usize, &'static str> {
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("componentpattern.count: count must be an integer 2..=64");
    }
    let count: usize = token
        .parse()
        .map_err(|_| "componentpattern.count: count must be an integer 2..=64")?;
    if !(2..=64).contains(&count) {
        return Err("componentpattern.count: count must be an integer 2..=64");
    }
    Ok(count)
}

/// Parse one `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>` or
/// `COMPONENTPATTERN CIRCULAR <count> <angle_deg> <cx> <cy> <cz>` line.
///
/// `count` is a total instance count (`2..=64`). For LINEAR, `dx`/`dy`/`dz` are
/// finite decimals and the offset vector must be non-zero. For CIRCULAR,
/// `angle_deg` is a finite non-zero sweep with `|angle_deg| <= 360` and
/// `cx`/`cy`/`cz` are finite center coordinates on the world Z rotation axis.
/// The command layer owns the selection and transaction rules.
pub(super) fn parse_componentpattern_argument(
    argument: &str,
) -> Result<ComponentPatternInput, &'static str> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    let Some(form) = parts.first() else {
        return Err(COMPONENTPATTERN_ARGUMENT);
    };
    if form.eq_ignore_ascii_case("LINEAR") {
        if parts.len() != 5 {
            return Err(COMPONENTPATTERN_ARGUMENT);
        }
        let count = parse_componentpattern_count(parts[1])?;
        let mut values = [0.0_f64; 3];
        for (slot, token) in values.iter_mut().zip(&parts[2..]) {
            let value = token
                .parse::<f64>()
                .map_err(|_| "componentpattern.offset: dx, dy and dz must be finite numbers")?;
            if !value.is_finite() {
                return Err("componentpattern.offset: dx, dy and dz must be finite numbers");
            }
            *slot = value;
        }
        if values.iter().all(|value| *value == 0.0) {
            return Err("componentpattern.offset: the offset vector must be non-zero");
        }
        return Ok(ComponentPatternInput {
            count,
            mode: ComponentPatternMode::Linear {
                offset: Point3 {
                    x: values[0],
                    y: values[1],
                    z: values[2],
                },
            },
        });
    }
    if !form.eq_ignore_ascii_case("CIRCULAR") || parts.len() != 6 {
        return Err(COMPONENTPATTERN_ARGUMENT);
    }
    let count = parse_componentpattern_count(parts[1])?;
    let angle_deg = parts[2].parse::<f64>().map_err(|_| {
        "componentpattern.angle: angle_deg must be a finite non-zero number in [-360, 360]"
    })?;
    if !angle_deg.is_finite() || angle_deg == 0.0 || angle_deg.abs() > 360.0 {
        return Err(
            "componentpattern.angle: angle_deg must be a finite non-zero number in [-360, 360]",
        );
    }
    let mut values = [0.0_f64; 3];
    for (slot, token) in values.iter_mut().zip(&parts[3..]) {
        let value = token
            .parse::<f64>()
            .map_err(|_| "componentpattern.center: cx, cy and cz must be finite numbers")?;
        if !value.is_finite() {
            return Err("componentpattern.center: cx, cy and cz must be finite numbers");
        }
        *slot = value;
    }
    Ok(ComponentPatternInput {
        count,
        mode: ComponentPatternMode::Circular {
            angle_deg,
            center: Point3 {
                x: values[0],
                y: values[1],
                z: values[2],
            },
        },
    })
}

/// Parse `MIRRORCOMPONENT <X|Y|Z> [<offset>]`: one world axis (case-insensitive)
/// and an optional signed finite decimal plane offset. The host owns the
/// selection, INSERT-only and transaction rules.
pub(super) fn parse_mirrorcomponent_argument(
    argument: &str,
) -> Result<MirrorComponentInput, &'static str> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.is_empty() || parts.len() > 2 {
        return Err(MIRRORCOMPONENT_ARGUMENT);
    }
    let plane = match parts[0].to_ascii_uppercase().as_str() {
        "X" => WorldAxis::X,
        "Y" => WorldAxis::Y,
        "Z" => WorldAxis::Z,
        _ => return Err(MIRRORCOMPONENT_ARGUMENT),
    };
    let offset = match parts.get(1) {
        Some(token) => Some(parse_signed_decimal(token).ok_or(MIRRORCOMPONENT_ARGUMENT)?),
        None => None,
    };
    Ok(MirrorComponentInput { plane, offset })
}

/// Parse the optional single 1-based mate index of `MATEFLIP <index>`: one
/// all-digit token that fits a `u32` and is at least 1. Zero, negative,
/// decimal, non-numeric and multi-token arguments are outside the grammar; an
/// index above the session mate count is the command layer's
/// `mateflip.unknown_mate`.
pub(super) fn parse_mateflip_argument(argument: &str) -> Result<u32, &'static str> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 1 {
        return Err(MATEFLIP_ARGUMENT);
    }
    let token = parts[0];
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(MATEFLIP_ARGUMENT);
    }
    let index: u32 = token.parse().map_err(|_| MATEFLIP_ARGUMENT)?;
    if index == 0 {
        return Err(MATEFLIP_ARGUMENT);
    }
    Ok(index)
}

impl super::CadSession {
    /// `MIRRORCOMPONENT <X|Y|Z> [<offset>]`: mirrored copies of the selected
    /// model-space INSERT components across the world plane `axis = offset`.
    pub(super) fn mirrorcomponent_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let input = match parse_mirrorcomponent_argument(argument) {
            Ok(input) => input,
            Err(reason) => return self.refuse_argument(format!("{reason}; got {text}")),
        };
        self.dispatch_typed_argument(
            "MIRRORCOMPONENT",
            CommandId::MirrorComponent,
            CommandPayload::MirrorComponent(input),
        )
    }

    /// `EXPLODEASSEMBLY <dx> <dy> <dz>`: translate the selected model-space
    /// INSERT components along an explicit world direction vector.
    pub(super) fn explodeassembly_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let input = match parse_explodeassembly_argument(argument) {
            Ok(input) => input,
            Err(reason) => return self.refuse_argument(format!("{reason}; got {text}")),
        };
        self.dispatch_typed_argument(
            "EXPLODEASSEMBLY",
            CommandId::Extended(ExtendedCommandId::ExplodeAssembly),
            CommandPayload::Explode(input),
        )
    }

    /// `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>` or
    /// `COMPONENTPATTERN CIRCULAR <count> <angle_deg> <cx> <cy> <cz>`: linear
    /// or circular copies of the selected model-space INSERT components.
    pub(super) fn componentpattern_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let input = match parse_componentpattern_argument(argument) {
            Ok(input) => input,
            Err(reason) => return self.refuse_argument(format!("{reason}; got {text}")),
        };
        self.dispatch_typed_argument(
            "COMPONENTPATTERN",
            CommandId::ComponentPattern,
            CommandPayload::ComponentPattern(input),
        )
    }

    /// `REPLACECOMPONENT <name>`: retarget the selected components to one block.
    ///
    /// The whole trimmed tail is the block name (spaces included); the host
    /// resolves it against the drawing's block table and keeps every selected
    /// reference's transform and attributes.
    pub(super) fn replacecomponent_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let name = argument.trim();
        if name.is_empty() {
            return self.refuse_argument(format!(
                "assembly.replace.name: REPLACECOMPONENT needs a non-empty block name; got {text}"
            ));
        }
        if name.len() > 128 || name.chars().any(char::is_control) {
            return self.refuse_argument(format!(
                "assembly.replace.name: the block name must be at most 128 bytes and free of control characters; got {text}"
            ));
        }
        self.dispatch_typed_argument(
            "REPLACECOMPONENT",
            CommandId::ReplaceComponent,
            CommandPayload::ReplaceComponent(ReplaceComponentInput {
                name: name.to_string(),
            }),
        )
    }

    /// `INSERTCOMPONENT [<name>] <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>]`:
    /// place a component block, optionally at an elevation, in-plane rotation
    /// and uniform scale.
    pub(super) fn insertcomponent_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let input = match parse_insertcomponent_argument(argument) {
            Ok(input) => input,
            Err(reason) => return self.refuse_argument(format!("{reason}; got {text}")),
        };
        self.dispatch_typed_argument(
            "INSERTCOMPONENT",
            CommandId::InsertComponent,
            CommandPayload::InsertComponent(input),
        )
    }

    /// `MATE COINCIDENT|PARALLEL|PERPENDICULAR|LOCK|LOCKROTATION|CONCENTRIC|TANGENT|SYMMETRIC`
    /// or `MATE DISTANCE <value>` or `MATE ANGLE <degrees>` between two selected
    /// components/faces/edges.
    pub(super) fn mate_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let spec = match parts.as_slice() {
            [kind] if kind.eq_ignore_ascii_case("COINCIDENT")
                || kind.eq_ignore_ascii_case("COINCIDENCE") =>
            {
                AssemblyMateSpec {
                    kind: MateKind::Coincident,
                    value: None,
                }
            }
            [kind] if kind.eq_ignore_ascii_case("PARALLEL") => AssemblyMateSpec {
                kind: MateKind::Parallel,
                value: None,
            },
            [kind] if kind.eq_ignore_ascii_case("PERPENDICULAR") => AssemblyMateSpec {
                kind: MateKind::Perpendicular,
                value: None,
            },
            [kind] if kind.eq_ignore_ascii_case("LOCK") => AssemblyMateSpec {
                kind: MateKind::Lock,
                value: None,
            },
            [kind] if kind.eq_ignore_ascii_case("LOCKROTATION") => AssemblyMateSpec {
                kind: MateKind::LockRotation,
                value: None,
            },
            [kind] if kind.eq_ignore_ascii_case("CONCENTRIC") => AssemblyMateSpec {
                kind: MateKind::Concentric,
                value: None,
            },
            [kind] if kind.eq_ignore_ascii_case("TANGENT") => AssemblyMateSpec {
                kind: MateKind::Tangent,
                value: None,
            },
            [kind] if kind.eq_ignore_ascii_case("SYMMETRIC") => AssemblyMateSpec {
                kind: MateKind::Symmetric,
                value: None,
            },
            [kind, value] if kind.eq_ignore_ascii_case("DISTANCE") => {
                let value = value.parse::<f64>().map_err(|_| {
                    "assembly.mate.invalid_value: MATE DISTANCE takes a number".to_string()
                });
                let Ok(value) = value else {
                    return self.refuse_argument(format!(
                        "assembly.mate.invalid_value: MATE DISTANCE takes a number; got {text}"
                    ));
                };
                if !value.is_finite() || value < 0.0 {
                    return self.refuse_argument(
                        "assembly.mate.invalid_value: the distance must be finite and non-negative"
                            .to_string(),
                    );
                }
                AssemblyMateSpec {
                    kind: MateKind::Distance,
                    value: Some(value),
                }
            }
            [kind, value] if kind.eq_ignore_ascii_case("ANGLE") => {
                let degrees = value.parse::<f64>().map_err(|_| {
                    "assembly.mate.invalid_value: MATE ANGLE takes a number".to_string()
                });
                let Ok(degrees) = degrees else {
                    return self.refuse_argument(format!(
                        "assembly.mate.invalid_value: MATE ANGLE takes a number; got {text}"
                    ));
                };
                if !degrees.is_finite() || !(0.0..=180.0).contains(&degrees) {
                    return self.refuse_argument(
                        "assembly.mate.invalid_value: the angle must be finite and in [0, 180] degrees"
                            .to_string(),
                    );
                }
                AssemblyMateSpec {
                    kind: MateKind::Angle,
                    value: Some(degrees),
                }
            }
            _ => {
                return self.refuse_argument(format!(
                    "assembly.mate.unsupported: MATE takes COINCIDENT, PARALLEL, PERPENDICULAR, LOCK, LOCKROTATION, CONCENTRIC, TANGENT, SYMMETRIC, DISTANCE <value> or ANGLE <degrees>; got {text}"
                ))
            }
        };
        self.dispatch_typed_argument("MATE", CommandId::Mate, CommandPayload::Mate(spec))
    }

    /// `MATEFLIP <index>`: flip the 1-based session mate `index` (bare
    /// `MATEFLIP` keeps the name-only path that flips the last mate).
    pub(super) fn mateflip_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let index = match parse_mateflip_argument(argument) {
            Ok(index) => index,
            Err(reason) => return self.refuse_argument(format!("{reason}; got {text}")),
        };
        self.dispatch_typed_argument(
            "MATEFLIP",
            CommandId::MateFlip,
            CommandPayload::MateFlip(index),
        )
    }
}
