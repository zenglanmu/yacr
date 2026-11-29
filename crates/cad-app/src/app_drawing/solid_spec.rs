//! The typed solid-construction payload → [`PrimitiveSpec`] mapping.
//!
//! Split out of [`super::solids`] so that file stays inside the code-size gate.
//! Everything here is the **input** half of a primitive command: arity, finiteness,
//! extent and option-legality rules. Every refusal happens here, before the
//! modeler is called, so a bad payload is an input error rather than a kernel
//! answer, and nothing is ever written for it.
//!
//! # The two coordinate forms
//!
//! * [`SolidPrimitiveCommand::Points`] — the explicit 3D form (the pre-existing
//!   contract): every point keeps its own z, so the session `ELEV` token never
//!   translates it. A caller that wants a body at a specific z says so.
//! * Every other variant — the AutoCAD option constructions. Their base points
//!   are **plan** coordinates (`[x, y]`) and the base plane's z is the session
//!   `ELEV` token, exactly as a plan pick takes its z from the current elevation
//!   in AutoCAD. This is the one consumer of `ELEV` for explicit 3D solids; the
//!   create funnel's `Body3d` exemption (see `super::elevation`) means the z is
//!   applied **once**, here, and never translated again. The two forms whose
//!   AutoCAD prompt is explicitly 3D — `Center` with a corner and `SPHERE 2P` —
//!   carry `Point3` and keep their own z instead.
//!
//! # Declared limits
//!
//! * Every scalar extent is strictly positive. AutoCAD's scalar prompts also
//!   accept a negative length/height to build in the opposite direction; that
//!   direction is expressible through the explicit 3D [`SolidPrimitiveCommand::Points`]
//!   form (which normalises opposite corners), and the option form refuses a
//!   non-positive extent by name (`<kind>.degenerate_extent`) instead of
//!   guessing a sign.
//! * All seven families are +Z primitives: the base lies on the work plane and
//!   the axis is world +Z. The AutoCAD `Axis endpoint` height option (an axis
//!   in any 3D direction) and the `3P` / `Ttr` / `Elliptical` base options are
//!   **not** modelled, because the modeler seam has no oriented-axis or
//!   elliptical primitive. `PYRAMID`'s regular `n`-gon base is modelled
//!   ([`SolidPrimitiveCommand::PyramidPolygon`], reusing the `POLYGON` ring
//!   math) together with its `Top radius` truncation; its `Edge` base pick and
//!   the base-from-an-existing-polygon prompt are interactive-prompt branches
//!   (ADR global scope) and are refused by absence rather than approximated.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::{PlanCircle, PlanLength, SolidPrimitiveCommand};
use cad_kernel_adapter::{PrimitiveKind, PrimitiveSpec};

mod cone_spec;
mod solid_primitive_spec;
pub(crate) use cone_spec::{
    cone_spec, max_point, min_point, option_name, option_not_supported, plan_circle, plan_length,
    plan_z, planar_distance, point3, require_arity, require_distinct_radii, require_extent,
    require_extents, require_finite, require_non_negative, require_plan_point, require_tube_fits,
    torus_spec,
};
pub(crate) use solid_primitive_spec::{
    basal_extents, cylinder_spec, pyramid_spec, solid_primitive_spec, sphere_spec, wedge_points,
};
