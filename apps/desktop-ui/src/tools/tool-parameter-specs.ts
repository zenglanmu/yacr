// The active tool's typed-parameter contract (ADR 0016 decision A): the control
// spec table mirrored from the frozen host table, and which parameters each tool
// owns.
//
// The rows live in two sibling modules (the drafting/fill shapes and the geometry
// ones) plus the ownership table; this file stays the module's public entry point
// so every existing importer keeps compiling. The rows are the host mirror — the
// view code reads them and never the other way round.
import type { ToolParameterSpecMap } from './tool-parameter-spec-types.ts';
import { TOOL_PARAMETER_SPECS_FILL } from './tool-parameter-specs-fill.ts';
import { TOOL_PARAMETER_SPECS_GEOMETRY } from './tool-parameter-specs-geometry.ts';
export * from './tool-parameter-spec-types.ts';
export * from './tool-parameter-owners.ts';

/**
 * The per-parameter control spec, mirrored from the frozen host table
 * (`cad_app::draw_tool::parameter`, ADR 0016 decision A).
 *
 * - `kind`      — `'number'` (bounded stepper) or `'flag'` (toggle);
 * - `statusKey` — the field of `cad_status.tool.params` that projects the live
 *   value (POLYGON's legacy `sides`; later phases project each parameter under
 *   its own machine key);
 * - `step`      — the increment a numeric stepper offers (integer parameters step
 *   by 1; the fill angle steps by 15°);
 * - `offered`   — the host's own predicate: whether the host would **accept** a
 *   value as a target (the stepper never offers a value this rejects);
 * - `choices`   — for a closed-set numeric parameter, the exact integer codes the
 *   host accepts (and therefore the only ones the stepper can reach);
 * - `choiceLabelKeys` — the catalog key of each code's name, for a closed set a
 *   user reads by name (the predefined HATCH patterns). Such a row renders a
 *   named chooser instead of a stepper; the value on the wire is unchanged, so
 *   the choice's name and the integer index are the same choice;
 * - `choiceLayout` — `'segments'` (the default named chooser) or `'grid'` (the
 *   compact grid MTEXT's 3×3 attachment codes open from one chip). Presentation
 *   only: the wire still carries the integer code;
 * - `activeWhen` — the sibling code a row only applies under (the pattern name
 *   under the predefined pattern type, the gradient rows under the gradient type,
 *   the pattern-only rows under the two pattern types). The row stays visible but
 *   inert while the sibling says otherwise; its hint (and
 *   [`TOOL_PARAMETER_INACTIVE_KEY`]) says why, rather than the control
 *   disappearing;
 * - `swatch`    — the row's value is an integer ACI index shown as a colour
 *   swatch (HATCH's two gradient stops), not a number to step. What travels on the
 *   wire is unchanged: the same integer through the same one IPC;
 * - `projectable` — whether a value from `cad_status` may be **rendered**. It
 *   defaults to `offered` (an out-of-range projection is a contract violation and
 *   renders nothing), so no parameter currently overrides it;
 * - `labelKey` / `hintKey` — catalog keys (present in both catalogs);
 * - `icon`      — an optional status-bar icon, present only where one exists.
 */
export const TOOL_PARAMETER_SPECS: ToolParameterSpecMap = Object.freeze({
  ...TOOL_PARAMETER_SPECS_FILL,
  ...TOOL_PARAMETER_SPECS_GEOMETRY,
});
