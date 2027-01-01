// The mechanical drawing/BOM/weldment typed-argument grammars round 210 added
// to `ARGUMENT_COMMANDS`: the BOM row/column/template editors plus the drawing,
// feature-history, datum and weldment forms whose host parsers already existed
// (`cad-ui-core::session::drawing_arguments/*`,
// `session/point_style/argument_command.rs`).
//
// Every predicate mirrors the **session parser** token shape only: the host
// (`cad-app`) stays the authority for row/column existence, sheet state, the
// numeric ranges and every named `drawing.*` / `drawing.bom_*` / `weldment.*`
// refusal. A few checks the session parser delegates to `cad-app` but the
// command line documents as syntax (extra-column keys, BOM template preset
// names, the `DRAWTITLE` field word) are applied here as the same pure shape,
// so an obviously malformed line keeps the shared `command.unsupported` answer
// instead of reaching IPC; a valid line never loses its named host sentence.
//
// This module imports only the shared token helpers, so the dependency stays
// one-way: `argument-commands.ts` imports from here, never the reverse.
import { tokens } from './argument-clip-grammar.ts';
import { splitQuotedTokens } from './argument-extras-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';
import { CONTROL, SWEEP_TWIST_MAX_DEGREES, U32_MAX, U64_MAX, byteLength, detailBoundaryWithScale, isBomColumnArgument, isBomCopyArgument, isBomDeleteArgument, isBomDerivedArgument, isBomInsertArgument, isBomKey, isBomMoveArgument, isBomSetArgument, isBomSortArgument, isBomTemplateArgument, isBomTemplatePresetArgument, isDatumArgument, isDetailViewArgument, isDraftCheckArgument, isDrawDimArgument, isDrawTitleArgument, isDrawViewArgument, isViewBaseArgument, isViewDetailArgument, isViewProjArgument, isViewSectionArgument, isFiniteDecimal, isPositiveFiniteDecimal, isPositiveItem, isSectionViewArgument, isThickenArgument, parseUnsigned, splitWhitespaceLimit } from "./set-delete.ts";

/**
 * `DRAWNOTE [BORDER [SHAPE]] x y [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>]
 * [JUSTIFY LEFT|CENTER|RIGHT] [PADDING <mm>] [TEXT] <text>`:
 * an optional case-insensitive leading `BORDER` keyword with an optional
 * case-insensitive outline style `BOX`, `CIRCLE`, `TRIANGLE`, `HEXAGON`,
 * `DIAMOND` or `PENTAGON` right after it, two finite paper
 * coordinates, an optional case-insensitive `LEADER` keyword with two finite
 * target coordinates, optional case-insensitive `HEIGHT`, `ANGLE` and
 * `JUSTIFY` and `PADDING` keywords in any order, each at most once (`HEIGHT` takes one
 * finite height greater than 0 and at most 1000 mm; `ANGLE` takes one finite
 * number of degrees; `JUSTIFY` takes `LEFT`, `CENTER` or `RIGHT`,
 * case-insensitively; `PADDING` takes one finite millimetre value at least 0
 * and at most 1000), plus
 * an optional uppercase `TEXT` marker after those keywords, and a
 * non-empty text tail. A `TEXT` marker is consumed and every remaining token is
 * literal text (so the text may start with `HEIGHT`, `ANGLE`, `JUSTIFY`,
 * `PADDING` or `TEXT`; `TEXT` with nothing after it is refused; without the
 * marker the old parsing stays).
 * Mirrors
 * `drawnote_argument.rs::parse_drawnote_argument` (a text whose first word is
 * `LEADER` enters the leader form, the first keyword word after that enters
 * its keyword form, a repeated keyword is refused, and the first non-keyword
 * word starts the text; `BORDER` anywhere else and keywords after the text
 * stay text).
 */
export function isDrawNoteArgument(argument: string): boolean {
  const parts = tokens(argument);
  let body = parts;
  if (parts.length > 0 && parts[0].toUpperCase() === 'BORDER') {
    body = parts.slice(1);
    if (
      body.length > 0
      && ['BOX', 'CIRCLE', 'TRIANGLE', 'HEXAGON', 'DIAMOND', 'PENTAGON'].includes(body[0].toUpperCase())
    ) {
      body = body.slice(1);
    }
  }
  if (body.length < 2) return false;
  if (!isFiniteDecimal(body[0]) || !isFiniteDecimal(body[1])) return false;
  const rest = body.slice(2);
  let noteStart = 0;
  if (rest.length > 0 && rest[0].toUpperCase() === 'LEADER') {
    if (rest.length < 3) return false;
    if (!isFiniteDecimal(rest[1]) || !isFiniteDecimal(rest[2])) return false;
    noteStart = 3;
  }
  let seenHeight = false;
  let seenAngle = false;
  let seenJustify = false;
  let seenPadding = false;
  for (;;) {
    const keyword = rest[noteStart]?.toUpperCase();
    if (keyword === 'HEIGHT') {
      if (seenHeight) return false;
      seenHeight = true;
      if (rest.length < noteStart + 2) return false;
      if (!isFiniteDecimal(rest[noteStart + 1])) return false;
      const height = Number(rest[noteStart + 1]);
      if (height <= 0 || height > 1000) return false;
      noteStart += 2;
      continue;
    }
    if (keyword === 'ANGLE') {
      if (seenAngle) return false;
      seenAngle = true;
      if (rest.length < noteStart + 2) return false;
      if (!isFiniteDecimal(rest[noteStart + 1])) return false;
      noteStart += 2;
      continue;
    }
    if (keyword === 'JUSTIFY') {
      if (seenJustify) return false;
      seenJustify = true;
      if (rest.length < noteStart + 2) return false;
      const alignment = rest[noteStart + 1].toUpperCase();
      if (alignment !== 'LEFT' && alignment !== 'CENTER' && alignment !== 'RIGHT') return false;
      noteStart += 2;
      continue;
    }
    if (keyword === 'PADDING') {
      if (seenPadding) return false;
      seenPadding = true;
      if (rest.length < noteStart + 2) return false;
      if (!isFiniteDecimal(rest[noteStart + 1])) return false;
      const padding = Number(rest[noteStart + 1]);
      if (padding < 0 || padding > 1000) return false;
      noteStart += 2;
      continue;
    }
    break;
  }
  if (rest[noteStart] === 'TEXT') noteStart += 1;
  return rest.slice(noteStart).join(' ').trim().length > 0;
}

/**
 * `FEATUREEDIT <order> <distance>` / `<order> LOFT CLOSED|OPEN` /
 * `<order> SWEEP TWIST <deg> LAW <0|1|2>`. The historical scalar form takes
 * one `u32` order (zero included) and one finite non-zero distance; the loft
 * form one case-insensitive `CLOSED`/`OPEN`; the sweep form both keywords, a
 * finite twist within the shared `SWEEP` range and one law number 0/1/2.
 * Mirrors `drawtitle_argument.rs::parse_featureedit_argument`.
 */
export function isFeatureEditArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length >= 2) {
    const kind = parts[1].toUpperCase();
    if (kind === 'LOFT') {
      if (parts.length !== 3) return false;
      if (parseUnsigned(parts[0], U32_MAX) === null) return false;
      const mode = parts[2].toUpperCase();
      return mode === 'CLOSED' || mode === 'OPEN';
    }
    if (kind === 'SWEEP') {
      if (parts.length !== 6) return false;
      if (parseUnsigned(parts[0], U32_MAX) === null) return false;
      if (parts[2].toUpperCase() !== 'TWIST') return false;
      if (!isFiniteDecimal(parts[3])) return false;
      if (Math.abs(Number(parts[3])) > SWEEP_TWIST_MAX_DEGREES) return false;
      if (parts[4].toUpperCase() !== 'LAW') return false;
      return parseUnsigned(parts[5], 2n) !== null;
    }
  }
  if (parts.length !== 2) return false;
  if (parseUnsigned(parts[0], U32_MAX) === null) return false;
  if (!isFiniteDecimal(parts[1])) return false;
  return Number(parts[1]) !== 0;
}

/** One whitespace-free `u32` order (`FEATURESUPPRESS`/`ROLLBACK` shapes). */
export function isUnsignedU32Argument(argument: string): boolean {
  return parseUnsigned(argument.trim(), U32_MAX) !== null;
}

/** One finite decimal strictly greater than zero (`STRUCTURALMEMBER`/`ENDCAP`/`ENDTRIM`). */
export function isPositiveDecimalArgument(argument: string): boolean {
  return isPositiveFiniteDecimal(argument.trim());
}

/**
 * `GUSSET <height> <thickness>` and `WELDBEAD <leg> <length>`: two positive
 * finite numbers (the session parser reads the first two tokens and ignores any
 * later ones, exactly like the host).
 */
export function isPositivePairArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length < 2) return false;
  return parts.slice(0, 2).every(isPositiveFiniteDecimal);
}

/**
 * `WELDPROFILE ADD <name> RECT <w> <h> | TUBE <size> <wall>` /
 * `WELDPROFILE RENAME <old> <new>` / `WELDPROFILE DELETE <name>`. `ADD` needs
 * at least five tokens, the kind word is `RECT`/`TUBE` and both dimensions are
 * finite decimals (their positivity/host range stays the host's); the names are
 * single tokens. Mirrors `rollback_argument.rs::weldprofile_argument`.
 */
export function isWeldProfileArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const action = parts[0].toUpperCase();
  if (action === 'ADD') {
    if (parts.length < 5) return false;
    const kind = parts[2].toUpperCase();
    if (kind !== 'RECT' && kind !== 'TUBE') return false;
    return isFiniteDecimal(parts[3]) && isFiniteDecimal(parts[4]);
  }
  if (action === 'RENAME') return parts.length === 3;
  if (action === 'DELETE') return parts.length === 2;
  return false;
}

/**
 * `WELDSYMBOL <kind> <length> <angle> [LEADER <x> <y>]`: a kind token, two
 * finite decimals and an optional case-insensitive `LEADER` with two finite
 * coordinates; exactly three or six tokens. The kind word and the ranges are
 * the host's named refusals (`weldment.symbol_kind` / `.symbol_length` /
 * `.symbol_angle`), so they are not rejected here. Mirrors
 * `rollback_argument.rs::weldsymbol_argument`.
 */
export function isWeldSymbolArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length !== 3 && parts.length !== 6) return false;
  if (!isFiniteDecimal(parts[1]) || !isFiniteDecimal(parts[2])) return false;
  if (parts.length === 3) return true;
  if (parts[3].toUpperCase() !== 'LEADER') return false;
  return isFiniteDecimal(parts[4]) && isFiniteDecimal(parts[5]);
}

/** The BOM row/column/template editors, spread into `ARGUMENT_COMMANDS`. */
export const BOM_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  BOMSET: Object.freeze({ parse: isBomSetArgument }),
  BOMDELETE: Object.freeze({ parse: isBomDeleteArgument }),
  BOMINSERT: Object.freeze({ parse: isBomInsertArgument }),
  BOMCOPY: Object.freeze({ parse: isBomCopyArgument }),
  BOMMOVEUP: Object.freeze({ parse: isBomMoveArgument }),
  BOMMOVEDOWN: Object.freeze({ parse: isBomMoveArgument }),
  BOMSORT: Object.freeze({ parse: isBomSortArgument }),
  BOMCOLUMN: Object.freeze({ parse: isBomColumnArgument }),
  BOMDERIVED: Object.freeze({ parse: isBomDerivedArgument }),
  BOMTEMPLATE: Object.freeze({ parse: isBomTemplateArgument }),
  BOMTEMPLATESAVE: Object.freeze({ parse: isBomTemplatePresetArgument }),
  BOMTEMPLATEAPPLY: Object.freeze({ parse: isBomTemplatePresetArgument }),
  BOMTEMPLATEDELETE: Object.freeze({ parse: isBomTemplatePresetArgument }),
});

/**
 * The remaining mechanical typed lines this audit found missing: drawing views
 * and annotations, feature history, datums, draft check and the weldment/trim
 * family.
 */
export const MECHANICAL_DRAWING_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  DRAWTITLE: Object.freeze({ parse: isDrawTitleArgument }),
  DRAWDIM: Object.freeze({ parse: isDrawDimArgument }),
  DRAWVIEW: Object.freeze({ parse: isDrawViewArgument }),
  SECTIONVIEW: Object.freeze({ parse: isSectionViewArgument }),
  DETAILVIEW: Object.freeze({ parse: isDetailViewArgument }),
  VIEWDETAIL: Object.freeze({ parse: isViewDetailArgument }),
  VIEWSECTION: Object.freeze({ parse: isViewSectionArgument }),
  VIEWBASE: Object.freeze({ parse: isViewBaseArgument }),
  VIEWPROJ: Object.freeze({ parse: isViewProjArgument }),
  DRAWNOTE: Object.freeze({ parse: isDrawNoteArgument }),
  FEATUREEDIT: Object.freeze({ parse: isFeatureEditArgument }),
  FEATURESUPPRESS: Object.freeze({ parse: isUnsignedU32Argument }),
  FEATUREUNSUPPRESS: Object.freeze({ parse: isUnsignedU32Argument }),
  ROLLBACK: Object.freeze({ parse: isUnsignedU32Argument }),
  DATUMPLANE: Object.freeze({ parse: isDatumArgument }),
  DATUMAXIS: Object.freeze({ parse: isDatumArgument }),
  DRAFTCHECK: Object.freeze({ parse: isDraftCheckArgument }),
  THICKEN: Object.freeze({ parse: isThickenArgument }),
  STRUCTURALMEMBER: Object.freeze({ parse: isPositiveDecimalArgument }),
  ENDCAP: Object.freeze({ parse: isPositiveDecimalArgument }),
  GUSSET: Object.freeze({ parse: isPositivePairArgument }),
  WELDBEAD: Object.freeze({ parse: isPositivePairArgument }),
  WELDPROFILE: Object.freeze({ parse: isWeldProfileArgument }),
  ENDTRIM: Object.freeze({ parse: isPositiveDecimalArgument }),
  WELDSYMBOL: Object.freeze({ parse: isWeldSymbolArgument }),
});
export { isBomColumnArgument, isBomCopyArgument, isBomDeleteArgument, isBomDerivedArgument, isBomInsertArgument, isBomMoveArgument, isBomSetArgument, isBomSortArgument, isBomTemplateArgument, isBomTemplatePresetArgument, isDatumArgument, isDetailViewArgument, isDraftCheckArgument, isDrawDimArgument, isDrawTitleArgument, isDrawViewArgument, isViewBaseArgument, isViewDetailArgument, isViewProjArgument, isViewSectionArgument, isSectionViewArgument, isThickenArgument } from "./set-delete.ts";
