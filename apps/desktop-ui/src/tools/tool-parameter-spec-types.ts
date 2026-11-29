/** The host's own per-parameter value predicate (never a clamp). */
export type ParameterPredicate = (value: number) => boolean;

// The host's own per-parameter value predicates (`cad_app::ToolParameter::validate`,
// ADR 0016 decision A), mirrored here so the UI never offers a value the host
// will refuse. The host refuses explicitly and never clamps, so an unoffered
// value is simply not shown as a step (and never silently rewritten).
export const integerInRange = (min: number, max: number): ParameterPredicate =>
  (value: number): boolean => Number.isSafeInteger(value) && value >= min && value <= max;
export const integerAtLeast = (min: number): ParameterPredicate =>
  (value: number): boolean => Number.isSafeInteger(value) && value >= min;
export const finiteAtLeast = (min: number): ParameterPredicate =>
  (value: number): boolean => Number.isFinite(value) && value >= min;
export const finiteAny = (): ParameterPredicate => (value: number): boolean => Number.isFinite(value);
export const finiteAbove = (low: number): ParameterPredicate =>
  (value: number): boolean => Number.isFinite(value) && value > low;
// Either sign, within a magnitude bound. PRESSPULL's distance is signed (outward
// / inward) and `0` is the accepted "unset" write the host refuses only at
// execute, so the control can be cleared.
export const finiteMagnitudeAtMost = (max: number): ParameterPredicate =>
  (value: number): boolean => Number.isFinite(value) && Math.abs(value) <= max;
// A closed set of integer codes (HATCH pattern type / style). The host refuses a
// code outside the set rather than clamping, so only the listed codes are offered.
export const integerIn = (...values: number[]): ParameterPredicate =>
  (value: number): boolean => Number.isSafeInteger(value) && values.includes(value);

/** A closed-set parameter's exact accepted integer codes. */
export interface ClosedSet {
  readonly choices: readonly number[];
  readonly offered: ParameterPredicate;
}

export const closedSet = (...values: number[]): ClosedSet => Object.freeze({
  choices: Object.freeze([...values]),
  offered: integerIn(...values),
});
// Finite, non-zero and within a single turn (0 < |angle| <= 360): 360/-360 (the
// full-circle default) ARE offered targets, while 0 and anything beyond a turn
// (±720, …) are refused — a fill angle is always an explicitly-bounded sweep.
export const partialTurn = (): ParameterPredicate =>
  (value: number): boolean => Number.isFinite(value) && value !== 0 && Math.abs(value) <= 360;

/** Fields every tool-parameter control spec shares. */
interface ToolParameterSpecBase {
  /** The field of `cad_status.tool.params` that projects the live value. */
  readonly statusKey: string;
  /** Catalog key of the control's label (present in both catalogs). */
  readonly labelKey: string;
  /** Catalog key of the control's hint (present in both catalogs). */
  readonly hintKey: string;
  /** An optional status-bar icon, present only where one exists. */
  readonly icon?: string;
  /** Whether a projected value may be rendered; defaults to `offered`. */
  readonly projectable?: ParameterPredicate;
  /**
   * The sibling parameter code this row is **scoped to**, or absent when the row
   * always applies.
   *
   * A scoped row stays **visible** — so its choices/values stay discoverable before
   * the sibling is switched — but renders inert, with its `hintKey` (plus
   * [`TOOL_PARAMETER_INACTIVE_KEY`]) as the reason. It is **scope, not capability**:
   * the host would still accept the write, so an inert row never disables dispatch
   * on that ground. An absent or unprojected sibling code never claims the row
   * applies.
   *
   * HATCH: the predefined pattern only means something while the pattern type is
   * `2`, its spacing/angle/`double` only while the fill is one of the pattern kinds
   * (`1` user-defined, `2` predefined), and the gradient rows only while the type
   * is `3` — under any other type the host ignores them.
   */
  readonly activeWhen?: { readonly statusKey: string; readonly values: readonly number[] };
}

/** A `'number'` parameter: a bounded stepper. */
export interface NumberToolParameterSpec extends ToolParameterSpecBase {
  readonly kind: 'number';
  /** The increment a numeric stepper offers (integers step by 1; angles by 15°). */
  readonly step: number;
  /** The host's own predicate: whether it would **accept** a value as a target. */
  readonly offered: ParameterPredicate;
  /** For a closed-set parameter, the exact integer codes the host accepts. */
  readonly choices?: readonly number[];
  /**
   * The catalog key of each code's user-visible **name**, keyed by the code.
   *
   * Only a closed set whose codes a user cannot be expected to decode carries
   * this: `hatchPattern` is `ANSI31`/`ANSI32`/`ANSI37` in the host's own
   * transcribed table, so the strip can name the pattern instead of showing the
   * index. A row without it stays a plain bounded stepper, and its codes are
   * spoken by its `hintKey` alone.
   *
   * Every code in `choices` must carry a name and no other code may appear:
   * [`toolParameterViews`] keeps the stepper when the two disagree, so an
   * incomplete table can neither invent a name nor hide a code the host accepts.
   * The names are copy, so they live in the catalogs — never here.
   */
  readonly choiceLabelKeys?: Readonly<Record<number, string>>;
  /**
   * How a **named** closed set is laid out on the strip.
   *
   * `'segments'` (the default) is one row of segments, which is what every set so
   * far uses. `'grid'` is a compact chip that opens the same names as a grid —
   * reserved for a set whose codes **are** a spatial arrangement, where nine
   * segments with readable names would take roughly 600 px of status strip and
   * push the drafting aids off a narrow window. MTEXT's nine attachment codes are
   * AutoCAD's 3×3 anchor grid, so the grid lays them out in the three rows and
   * three columns the codes mean: the arrangement itself is the diagram, and the
   * chip still sends the same integer a segment would.
   *
   * A row without `choiceLabelKeys` has no named set, so this field does nothing.
   */
  readonly choiceLayout?: 'segments' | 'grid';
  /**
   * Whether the value is a **colour** the strip shows as a swatch, not a number.
   *
   * HATCH's two gradient stops are the only such rows: the wire carries a bare
   * integer ACI index (`cad_set_tool_parameter {parameter, number}`), so the row
   * paints that index from the shared ACI palette and opens the shared in-DOM
   * colour chooser. Nothing free-form is offered — a `#RRGGBB` would have nowhere
   * to go — and the chooser's symbolic entries are empty, so ACI `0` (ByBlock, the
   * placeholder with no colour) can never be picked.
   *
   * A swatch row is still a numeric row: the same `offered` predicate guards the
   * write and the same one IPC carries it.
   */
  readonly swatch?: boolean;
  /**
   * Whether the value may also be **typed** into the strip, not only stepped.
   *
   * Only a real length needs it: a text height of `1.75` is a value no fixed
   * increment reaches, while a side count or a HATCH code is naturally stepped.
   * A typed value travels the same one IPC through the same `offered` guard, so
   * typing can never reach a value a step could not, and an unoffered one is
   * refused before dispatch (see [`commitToolParameterDraft`]).
   */
  readonly typed?: boolean;
}

/** A `'flag'` parameter: a toggle. */
export interface FlagToolParameterSpec extends ToolParameterSpecBase {
  readonly kind: 'flag';
}

/** The per-parameter control spec, mirrored from the frozen host table. */
export type ToolParameterSpec = NumberToolParameterSpec | FlagToolParameterSpec;

/** Every parameter spec, keyed by its stable machine key. */
export type ToolParameterSpecMap = Readonly<Record<string, ToolParameterSpec>>;
