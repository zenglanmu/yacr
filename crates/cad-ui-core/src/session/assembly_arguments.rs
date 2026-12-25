//! Typed `INSERTCOMPONENT`, `REPLACECOMPONENT` and `MATE` command-line forms.

use cad_app::{
    AssemblyInsertComponent, AssemblyMateSpec, CommandId, CommandPayload, ComponentPatternInput,
    ReplaceComponentInput,
};
use cad_domain::assembly::MateKind;
use cad_domain::Point3;

/// Parse one `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>` line.
///
/// `count` is a total instance count (`2..=64`), `dx`/`dy`/`dz` are finite
/// decimals and the offset vector must be non-zero. The command layer owns the
/// selection and transaction rules.
pub(super) fn parse_componentpattern_argument(
    argument: &str,
) -> Result<ComponentPatternInput, &'static str> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 5 || !parts[0].eq_ignore_ascii_case("LINEAR") {
        return Err(
            "componentpattern.argument: COMPONENTPATTERN takes LINEAR <count> <dx> <dy> <dz>",
        );
    }
    if parts[1].is_empty() || !parts[1].bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("componentpattern.count: count must be an integer 2..=64");
    }
    let count: usize = parts[1]
        .parse()
        .map_err(|_| "componentpattern.count: count must be an integer 2..=64")?;
    if !(2..=64).contains(&count) {
        return Err("componentpattern.count: count must be an integer 2..=64");
    }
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
    Ok(ComponentPatternInput {
        count,
        offset: Point3 {
            x: values[0],
            y: values[1],
            z: values[2],
        },
    })
}

impl super::CadSession {
    /// `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>`: linear copies of the
    /// selected model-space INSERT components.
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

    /// `INSERTCOMPONENT [<name>] <x> <y>`: place a component block.
    pub(super) fn insertcomponent_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.len() < 2 {
            return self.refuse_argument(format!(
                "insertcomponent.invalid: INSERTCOMPONENT takes [<name>] <x> <y>; got {text}"
            ));
        }
        let y = parts[parts.len() - 1].parse::<f64>().map_err(|_| {
            "insertcomponent.invalid: the last two tokens must be x and y".to_string()
        });
        let x = parts[parts.len() - 2].parse::<f64>();
        let (Ok(x), Ok(y)) = (x, y) else {
            return self.refuse_argument(format!(
                "insertcomponent.invalid: INSERTCOMPONENT takes [<name>] <x> <y>; got {text}"
            ));
        };
        if !(x.is_finite() && y.is_finite()) {
            return self.refuse_argument(
                "insertcomponent.invalid: the insertion point must be finite".to_string(),
            );
        }
        let name = (parts.len() > 2).then(|| parts[..parts.len() - 2].join(" "));
        self.dispatch_typed_argument(
            "INSERTCOMPONENT",
            CommandId::InsertComponent,
            CommandPayload::InsertComponent(AssemblyInsertComponent {
                name,
                insertion: Point3 { x, y, z: 0.0 },
            }),
        )
    }

    /// `MATE COINCIDENT|PARALLEL|PERPENDICULAR|LOCK|LOCKROTATION` or
    /// `MATE DISTANCE <value>` or `MATE ANGLE <degrees>` between two selected
    /// components.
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
                    "assembly.mate.unsupported: MATE takes COINCIDENT, PARALLEL, PERPENDICULAR, LOCK, LOCKROTATION, DISTANCE <value> or ANGLE <degrees>; got {text}"
                ))
            }
        };
        self.dispatch_typed_argument("MATE", CommandId::Mate, CommandPayload::Mate(spec))
    }
}
