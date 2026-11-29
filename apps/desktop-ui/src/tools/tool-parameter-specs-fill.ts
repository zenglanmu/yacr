// The drafting/fill parameter specs: polygon, array, HATCH and its gradient rows.
import type { ToolParameterSpecMap } from './tool-parameter-spec-types.ts';
import {
  closedSet,
  finiteAbove,
  finiteAny,
  finiteAtLeast,
  integerAtLeast,
  integerInRange,
  partialTurn,
} from './tool-parameter-spec-types.ts';

export const TOOL_PARAMETER_SPECS_FILL: ToolParameterSpecMap = Object.freeze({
  polygonSides: {
    kind: 'number', statusKey: 'sides', step: 1, icon: 'polygon',
    offered: integerInRange(3, 1024),
    labelKey: 'status.tool_parameter.polygon_sides',
    hintKey: 'status.tool_parameter.polygon_sides.hint',
  },
  filletRadius: {
    kind: 'number', statusKey: 'filletRadius', step: 1,
    offered: finiteAtLeast(0),
    labelKey: 'status.tool_parameter.fillet_radius',
    hintKey: 'status.tool_parameter.fillet_radius.hint',
  },
  chamferDistanceA: {
    kind: 'number', statusKey: 'chamferDistanceA', step: 1,
    offered: finiteAtLeast(0),
    labelKey: 'status.tool_parameter.chamfer_distance_a',
    hintKey: 'status.tool_parameter.chamfer_distance_a.hint',
  },
  chamferDistanceB: {
    kind: 'number', statusKey: 'chamferDistanceB', step: 1,
    offered: finiteAtLeast(0),
    labelKey: 'status.tool_parameter.chamfer_distance_b',
    hintKey: 'status.tool_parameter.chamfer_distance_b.hint',
  },
  alignScale: {
    kind: 'flag', statusKey: 'alignScale',
    labelKey: 'status.tool_parameter.align_scale',
    hintKey: 'status.tool_parameter.align_scale.hint',
  },
  // ALIGN's capture shape: the number of point pairs (1 move, 2 move + rotate,
  // 3 rigid rotation + translation). The host fixes the step count from this
  // value at tool start, so the strip must offer only the three implemented
  // counts.
  alignPairs: {
    kind: 'number', statusKey: 'alignPairs', step: 1,
    ...closedSet(1, 2, 3),
    choiceLabelKeys: Object.freeze({
      1: 'status.tool_parameter.align_pairs.single',
      2: 'status.tool_parameter.align_pairs.two',
      3: 'status.tool_parameter.align_pairs.three',
    }),
    labelKey: 'status.tool_parameter.align_pairs',
    hintKey: 'status.tool_parameter.align_pairs.hint',
  },
  arrayRows: {
    kind: 'number', statusKey: 'arrayRows', step: 1,
    offered: integerAtLeast(1),
    labelKey: 'status.tool_parameter.array_rows',
    hintKey: 'status.tool_parameter.array_rows.hint',
  },
  arrayColumns: {
    kind: 'number', statusKey: 'arrayColumns', step: 1,
    offered: integerAtLeast(1),
    labelKey: 'status.tool_parameter.array_columns',
    hintKey: 'status.tool_parameter.array_columns.hint',
  },
  arrayRowSpacing: {
    kind: 'number', statusKey: 'arrayRowSpacing', step: 1,
    offered: finiteAny(),
    labelKey: 'status.tool_parameter.array_row_spacing',
    hintKey: 'status.tool_parameter.array_row_spacing.hint',
  },
  arrayColumnSpacing: {
    kind: 'number', statusKey: 'arrayColumnSpacing', step: 1,
    offered: finiteAny(),
    labelKey: 'status.tool_parameter.array_column_spacing',
    hintKey: 'status.tool_parameter.array_column_spacing.hint',
  },
  arrayItems: {
    kind: 'number', statusKey: 'arrayItems', step: 1,
    offered: integerAtLeast(1),
    labelKey: 'status.tool_parameter.array_items',
    hintKey: 'status.tool_parameter.array_items.hint',
  },
  arrayFillAngle: {
    kind: 'number', statusKey: 'arrayFillAngle', step: 15,
    offered: partialTurn(),
    labelKey: 'status.tool_parameter.array_fill_angle',
    hintKey: 'status.tool_parameter.array_fill_angle.hint',
  },
  arrayRotateItems: {
    kind: 'flag', statusKey: 'arrayRotateItems',
    labelKey: 'status.tool_parameter.array_rotate_items',
    hintKey: 'status.tool_parameter.array_rotate_items.hint',
  },
  // HATCH (ADR 0018 decision D, P6b; gradient channel 2026-10-27). The rows
  // mirror `cad_app::draw_tool::parameter`: the closed sets use `choices` so a
  // control can only reach the implemented codes, spacing must be finite and
  // strictly positive (it doubles as the pattern scale / `HPSCALE`), the angle is
  // any finite number of degrees (no implicit wrap — the host accepts it as
  // typed) and `double` is a flag.
  //
  // The four fill kinds are the closed set `0` solid, `1` user-defined, `2`
  // predefined, `3` gradient. Pattern type `2` selects one of the **three**
  // predefined patterns the host transcribed (`ANSI31`, `ANSI32`, `ANSI37`) by its
  // 1-based index; type `3` is a two-colour gradient whose own four rows live
  // below. Custom pattern names, `.pat` files and associativity still have no
  // parameter here because they are not implemented.
  hatchPatternType: {
    kind: 'number', statusKey: 'hatchPatternType', step: 1,
    ...closedSet(0, 1, 2, 3),
    labelKey: 'status.tool_parameter.hatch_pattern_type',
    hintKey: 'status.tool_parameter.hatch_pattern_type.hint',
  },
  hatchPattern: {
    // The 1-based index of the implemented predefined pattern table. The upper
    // bound is the host table length (ANSI31, ANSI32, ANSI37), so an offered
    // value can never name a pattern the host does not implement.
    kind: 'number', statusKey: 'hatchPattern', step: 1,
    ...closedSet(1, 2, 3),
    // The three implemented patterns are read **by name**: the wire keeps the
    // 1-based index (1 ANSI31, 2 ANSI32, 3 ANSI37), and the strip offers the names
    // as a segmented chip, so nothing has to be decoded from a number.
    choiceLabelKeys: Object.freeze({
      1: 'status.tool_parameter.hatch_pattern.ansi31',
      2: 'status.tool_parameter.hatch_pattern.ansi32',
      3: 'status.tool_parameter.hatch_pattern.ansi37',
    }),
    // A pattern name only applies to the predefined type (2): solid, user-defined
    // and gradient fills ignore the index, so under those codes the chooser stays
    // visible but inert and its hint says why.
    activeWhen: Object.freeze({ statusKey: 'hatchPatternType', values: Object.freeze([2]) }),
    labelKey: 'status.tool_parameter.hatch_pattern',
    hintKey: 'status.tool_parameter.hatch_pattern.hint',
  },
  // --- the gradient fill (pattern type 3) -----------------------------------
  // The gradient kind is a **named** chooser, like the pattern names: the two
  // codes are two ramps a user reads by name, and a raw 0/1 stepper would be a
  // number nobody can decode. The domain's third spelling (`CYLINDER`) is
  // deliberately absent — it bakes as spherical, so offering it would be a second
  // name for one behaviour.
  hatchGradientKind: {
    kind: 'number', statusKey: 'hatchGradientKind', step: 1,
    ...closedSet(0, 1),
    choiceLabelKeys: Object.freeze({
      0: 'status.tool_parameter.hatch_gradient_kind.linear',
      1: 'status.tool_parameter.hatch_gradient_kind.spherical',
    }),
    activeWhen: Object.freeze({ statusKey: 'hatchPatternType', values: Object.freeze([3]) }),
    labelKey: 'status.tool_parameter.hatch_gradient_kind',
    hintKey: 'status.tool_parameter.hatch_gradient_kind.hint',
  },
  hatchGradientAngle: {
    // Degrees, like the pattern angle (the host converts to radians exactly once
    // when it builds the entity), so the two angle rows step by the same 15° and
    // any finite value is accepted — no implicit wrap.
    kind: 'number', statusKey: 'hatchGradientAngle', step: 15,
    offered: finiteAny(),
    activeWhen: Object.freeze({ statusKey: 'hatchPatternType', values: Object.freeze([3]) }),
    labelKey: 'status.tool_parameter.hatch_gradient_angle',
    hintKey: 'status.tool_parameter.hatch_gradient_angle.hint',
  },
  hatchGradientColorA: {
    // A bare integer ACI index on the wire (the channel has no colour type), shown
    // as a swatch. `1..=255` — deliberately narrower than the channel's `0..=255`,
    // because index `0` is the ByBlock placeholder with no sRGB triple and the
    // command refuses it by name; the row must never offer a value the drawing
    // would refuse. `step` is unused (a swatch has no `-`/`+`), kept at 1 so the
    // row stays an ordinary numeric row.
    kind: 'number', statusKey: 'hatchGradientColorA', step: 1,
    offered: integerInRange(1, 255),
    swatch: true,
    activeWhen: Object.freeze({ statusKey: 'hatchPatternType', values: Object.freeze([3]) }),
    labelKey: 'status.tool_parameter.hatch_gradient_color_a',
    hintKey: 'status.tool_parameter.hatch_gradient_color_a.hint',
  },
  hatchGradientColorB: {
    // The ramp's end stop; the same ACI rule as the start stop.
    kind: 'number', statusKey: 'hatchGradientColorB', step: 1,
    offered: integerInRange(1, 255),
    swatch: true,
    activeWhen: Object.freeze({ statusKey: 'hatchPatternType', values: Object.freeze([3]) }),
    labelKey: 'status.tool_parameter.hatch_gradient_color_b',
    hintKey: 'status.tool_parameter.hatch_gradient_color_b.hint',
  },
  // --- pattern-only rows ----------------------------------------------------
  // Spacing, angle and double exist for the two pattern kinds only: the command
  // never consults them for a solid or a gradient fill, so under those codes the
  // rows stay visible but inert (scope, never capability — a write is still
  // accepted, the host simply ignores it).
  hatchSpacing: {
    // A real length: the 1-unit step every other length uses would make every
    // spacing below the default 1 unreachable, so this one steps by 0.5. The
    // host accepts any finite spacing > 0; it is also the predefined pattern
    // scale (`HPSCALE`). The stepper cannot enter arbitrary decimals (there is
    // no free-entry field).
    kind: 'number', statusKey: 'hatchSpacing', step: 0.5,
    offered: finiteAbove(0),
    activeWhen: Object.freeze({ statusKey: 'hatchPatternType', values: Object.freeze([1, 2]) }),
    labelKey: 'status.tool_parameter.hatch_spacing',
    hintKey: 'status.tool_parameter.hatch_spacing.hint',
  },
  hatchAngle: {
    kind: 'number', statusKey: 'hatchAngle', step: 15,
    offered: finiteAny(),
    activeWhen: Object.freeze({ statusKey: 'hatchPatternType', values: Object.freeze([1, 2]) }),
    labelKey: 'status.tool_parameter.hatch_angle',
    hintKey: 'status.tool_parameter.hatch_angle.hint',
  },
  hatchDouble: {
    kind: 'flag', statusKey: 'hatchDouble',
    activeWhen: Object.freeze({ statusKey: 'hatchPatternType', values: Object.freeze([1, 2]) }),
    labelKey: 'status.tool_parameter.hatch_double',
    hintKey: 'status.tool_parameter.hatch_double.hint',
  },
  hatchStyle: {
    kind: 'number', statusKey: 'hatchStyle', step: 1,
    ...closedSet(0, 1, 2),
    labelKey: 'status.tool_parameter.hatch_style',
    hintKey: 'status.tool_parameter.hatch_style.hint',
  },
});
