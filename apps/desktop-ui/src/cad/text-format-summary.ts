// The plain view's read-only format summary: what the markup declares, said in
// catalog words.
//
// `text-format.ts` decodes the string; this module turns that decode into the
// few rows the dialog shows, and owns the catalog keys they render through. It
// stays pure (no React, no host) so the mapping is testable without a renderer.
//
// **What the rows may claim.** Every value here is a fact of the *markup*: a
// `\f` family name, a `\H` number, a `\C` index, a `\L`/`\O`/`\K` toggle, a `\S`
// stack, the paragraph count, and the `mtext.*` codes the host reports as not
// fully applied. A row never claims that the drawing shows the value: this
// build's display layer parses these codes into runs but its outline output is
// still uncoloured and undecorated (and the `\f…|b1`/`|i1` flags are not applied
// at all), which is exactly what `note` says on screen.
import type { Translator } from '../i18n.ts';
import { mtextRunText, parseMtext } from './text-format.ts';
import type { MtextColor, MtextIssue, MtextParse, MtextRun } from './text-format.ts';

/**
 * Every catalog key the plain view renders.
 *
 * Declared once, as data, for the same reason `POPUP_TEXT_KEYS` is: the copy
 * lives only in `crates/cad-ui-core/i18n`, and a component addresses a key
 * through this registry instead of repeating a literal. The two colour keys are
 * the app's existing symbolic-colour names, not new copy.
 */
export const TEXT_FORMAT_KEYS = Object.freeze({
  viewLabel: 'dialog.textedit.view.label',
  viewRaw: 'dialog.textedit.view.raw',
  viewPlain: 'dialog.textedit.view.plain',
  plainHint: 'dialog.textedit.plain.hint',
  summary: 'dialog.textedit.plain.summary',
  paragraphs: 'dialog.textedit.plain.paragraphs',
  fonts: 'dialog.textedit.plain.fonts',
  heights: 'dialog.textedit.plain.heights',
  colors: 'dialog.textedit.plain.colors',
  emphasis: 'dialog.textedit.plain.emphasis',
  stacks: 'dialog.textedit.plain.stacks',
  metrics: 'dialog.textedit.plain.metrics',
  issues: 'dialog.textedit.plain.issues',
  none: 'dialog.textedit.plain.none',
  inherit: 'dialog.textedit.plain.inherit',
  heightRelative: 'dialog.textedit.plain.height_relative',
  widthFactor: 'dialog.textedit.plain.width_factor',
  oblique: 'dialog.textedit.plain.oblique',
  aci: 'dialog.textedit.plain.aci',
  issueCount: 'dialog.textedit.plain.issue_count',
  note: 'dialog.textedit.plain.note',
  bold: 'dialog.textedit.plain.bold',
  italic: 'dialog.textedit.plain.italic',
  underline: 'dialog.textedit.plain.underline',
  overline: 'dialog.textedit.plain.overline',
  strike: 'dialog.textedit.plain.strike',
  byLayer: 'color.symbol.bylayer',
  byBlock: 'color.symbol.byblock',
});

/** Every distinct value the markup really carries, in first-appearance order. */
export interface MtextFormatSummary {
  /** Paragraph count as the host counts them (always at least one). */
  readonly paragraphs: number;
  readonly fonts: readonly string[];
  /** Absolute `\H` heights in drawing units. */
  readonly absoluteHeights: readonly number[];
  /** Relative `\H…x` factors. */
  readonly relativeHeights: readonly number[];
  readonly colors: readonly MtextColor[];
  /** `\W` factors that are not the normal `1`. */
  readonly widthFactors: readonly number[];
  /** `\Q` angles that are not the upright `0`. */
  readonly obliqueAngles: readonly number[];
  readonly bold: boolean;
  readonly italic: boolean;
  readonly underline: boolean;
  readonly overline: boolean;
  readonly strike: boolean;
  /** `\S` stacks, counted. */
  readonly stacks: number;
  readonly issues: readonly MtextIssue[];
}

/** One summary row: a label key and the already-translated value. */
export interface MtextSummaryRow {
  readonly id: string;
  readonly labelKey: string;
  readonly value: string;
}

/** A number as the dialog prints it: no exponent, no trailing zeros. */
export function formatMtextNumber(value: number): string {
  if (!Number.isFinite(value)) return String(value);
  const rounded = Number(value.toFixed(3));
  return String(Object.is(rounded, -0) ? 0 : rounded);
}

function pushUnique<T, K>(list: T[], key: K, seen: Set<K>, value: T): void {
  if (seen.has(key)) return;
  seen.add(key);
  list.push(value);
}

/** Collect the distinct declared values of one parse. */
export function summarizeMtext(parse: MtextParse | null | undefined): MtextFormatSummary {
  const fonts: string[] = [];
  const absoluteHeights: number[] = [];
  const relativeHeights: number[] = [];
  const colors: MtextColor[] = [];
  const widthFactors: number[] = [];
  const obliqueAngles: number[] = [];
  const seen = {
    font: new Set<string>(),
    absoluteHeight: new Set<number>(),
    relativeHeight: new Set<number>(),
    color: new Set<string>(),
    widthFactor: new Set<number>(),
    oblique: new Set<number>(),
  };
  let bold = false;
  let italic = false;
  let underline = false;
  let overline = false;
  let strike = false;
  let stacks = 0;
  const paragraphs = parse?.paragraphs ?? [];
  for (const paragraph of paragraphs) {
    for (const run of paragraph.runs) {
      if (run.stack) stacks += 1;
      if (run.font !== null) pushUnique(fonts, run.font, seen.font, run.font);
      if (run.height.kind === 'absolute') {
        pushUnique(absoluteHeights, run.height.value, seen.absoluteHeight, run.height.value);
      } else if (run.height.kind === 'relative') {
        pushUnique(relativeHeights, run.height.factor, seen.relativeHeight, run.height.factor);
      }
      if (run.color) {
        const key =
          run.color.kind === 'aci'
            ? `aci:${run.color.index}`
            : `rgb:${run.color.red},${run.color.green},${run.color.blue}`;
        pushUnique(colors, key, seen.color, run.color);
      }
      if (run.widthFactor !== 1) {
        pushUnique(widthFactors, run.widthFactor, seen.widthFactor, run.widthFactor);
      }
      if (run.obliqueDeg !== 0) {
        pushUnique(obliqueAngles, run.obliqueDeg, seen.oblique, run.obliqueDeg);
      }
      bold = bold || run.bold;
      italic = italic || run.italic;
      underline = underline || run.underline;
      overline = overline || run.overline;
      strike = strike || run.strike;
    }
  }
  return {
    paragraphs: paragraphs.length,
    fonts,
    absoluteHeights,
    relativeHeights,
    colors,
    widthFactors,
    obliqueAngles,
    bold,
    italic,
    underline,
    overline,
    strike,
    stacks,
    issues: parse?.issues ?? [],
  };
}

/** One declared colour, in catalog words (`ByLayer`, `ByBlock`, ACI, or hex). */
export function mtextColorLabel(color: MtextColor, t: Translator): string {
  if (color.kind === 'rgb') {
    const hex = [color.red, color.green, color.blue]
      .map(channel => channel.toString(16).padStart(2, '0'))
      .join('');
    return `#${hex.toUpperCase()}`;
  }
  // ACI 0 is ByBlock and 256 is ByLayer; every other index is a palette entry.
  if (color.index === 0) return t(TEXT_FORMAT_KEYS.byBlock);
  if (color.index === 256) return t(TEXT_FORMAT_KEYS.byLayer);
  return t(TEXT_FORMAT_KEYS.aci, { index: color.index });
}

/**
 * The summary rows the dialog shows, in reading order.
 *
 * A row with nothing to say is omitted rather than printed as an empty line;
 * the two that always have a value (fonts, heights) fall back to the honest
 * "follows the text style" sentence. `paragraphs` is always shown: it is the
 * one count that is never ambiguous.
 */
export function textFormatSummaryRows(
  summary: MtextFormatSummary | null | undefined,
  t: Translator,
): MtextSummaryRow[] {
  if (!summary) return [];
  const rows: MtextSummaryRow[] = [];
  const join = (values: readonly string[]): string => values.join(', ');
  const none = t(TEXT_FORMAT_KEYS.none);
  rows.push({
    id: 'paragraphs',
    labelKey: TEXT_FORMAT_KEYS.paragraphs,
    value: formatMtextNumber(summary.paragraphs),
  });
  rows.push({
    id: 'fonts',
    labelKey: TEXT_FORMAT_KEYS.fonts,
    value: summary.fonts.length > 0 ? join(summary.fonts) : t(TEXT_FORMAT_KEYS.inherit),
  });
  const heights = [
    ...summary.absoluteHeights.map(value => formatMtextNumber(value)),
    ...summary.relativeHeights.map(factor =>
      t(TEXT_FORMAT_KEYS.heightRelative, { factor: formatMtextNumber(factor) })),
  ];
  rows.push({
    id: 'heights',
    labelKey: TEXT_FORMAT_KEYS.heights,
    value: heights.length > 0 ? join(heights) : t(TEXT_FORMAT_KEYS.inherit),
  });
  rows.push({
    id: 'colors',
    labelKey: TEXT_FORMAT_KEYS.colors,
    value:
      summary.colors.length > 0
        ? join(summary.colors.map(color => mtextColorLabel(color, t)))
        : t(TEXT_FORMAT_KEYS.inherit),
  });
  const emphasis: string[] = [];
  if (summary.bold) emphasis.push(t(TEXT_FORMAT_KEYS.bold));
  if (summary.italic) emphasis.push(t(TEXT_FORMAT_KEYS.italic));
  if (summary.underline) emphasis.push(t(TEXT_FORMAT_KEYS.underline));
  if (summary.overline) emphasis.push(t(TEXT_FORMAT_KEYS.overline));
  if (summary.strike) emphasis.push(t(TEXT_FORMAT_KEYS.strike));
  rows.push({
    id: 'emphasis',
    labelKey: TEXT_FORMAT_KEYS.emphasis,
    value: emphasis.length > 0 ? join(emphasis) : none,
  });
  if (summary.stacks > 0) {
    rows.push({
      id: 'stacks',
      labelKey: TEXT_FORMAT_KEYS.stacks,
      value: formatMtextNumber(summary.stacks),
    });
  }
  const metrics: string[] = [];
  if (summary.widthFactors.length > 0) {
    metrics.push(
      `${t(TEXT_FORMAT_KEYS.widthFactor)} ${join(summary.widthFactors.map(formatMtextNumber))}`,
    );
  }
  if (summary.obliqueAngles.length > 0) {
    metrics.push(
      `${t(TEXT_FORMAT_KEYS.oblique)} ${join(summary.obliqueAngles.map(formatMtextNumber))}`,
    );
  }
  if (metrics.length > 0) {
    rows.push({
      id: 'metrics',
      labelKey: TEXT_FORMAT_KEYS.metrics,
      value: metrics.join(' · '),
    });
  }
  if (summary.issues.length > 0) {
    rows.push({
      id: 'issues',
      labelKey: TEXT_FORMAT_KEYS.issues,
      value: join(
        summary.issues.map(issue => `${issue.code} ${t(TEXT_FORMAT_KEYS.issueCount, { count: issue.count })}`),
      ),
    });
  }
  return rows;
}

/**
 * The plain text plus its summary, computed together from one decode.
 *
 * The dialog needs both from the same draft, and a second `parseMtext` call
 * would be a second chance for the two halves to disagree.
 */
export interface MtextPlainView {
  readonly paragraphs: readonly (readonly string[])[];
  readonly rows: readonly MtextSummaryRow[];
  readonly empty: boolean;
}

/** Build the plain view for one draft string. */
export function mtextPlainView(raw: unknown, t: Translator): MtextPlainView {
  const parse = parseMtext(raw);
  const lines = parse.paragraphs.map(paragraph =>
    paragraph.runs.map((run: MtextRun) => mtextRunText(run)),
  );
  const rows = textFormatSummaryRows(summarizeMtext(parse), t);
  const empty = lines.length === 1 && lines[0].join('').length === 0;
  return { paragraphs: lines, rows, empty };
}
