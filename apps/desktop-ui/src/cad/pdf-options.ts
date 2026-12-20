// PDF Options dialog model (pure data, no React/DOM) and the one persisted
// preference it edits.
//
// The Plot dialog's `PDF Options...` entry reports the nine options a PDF
// target exposes in the reference dialog. This build's PLOT always writes one
// vector file (.svg or .pdf) chosen in the platform save dialog. One row is a
// real, persisted setting: **Include layer information** (`pdfIncludeLayers`,
// default off). When on, the next .pdf plot writes one Optional Content Group
// per drawing layer and wraps each layer's paths in `/OC /L<n> BDC ... EMC`;
// when off the PDF is the historical layer-free document. The setting is a
// global host preference, never a per-drawing edit (a per-layout record would
// require a format-minor change), and SVG ignores it.
//
// Every other row stays read-only: a fixed truth, not applicable, or a pending
// reason. The PDF writer still emits paths only — no font or image resource, no
// hyperlinks and no bookmarks — and paints paths in document order, so an
// overlapping line overwrites the one beneath it.
//
// Context: the entry is only useful while Plot to file is in effect (this build
// always plots to file; the save dialog's extension decides SVG versus PDF).
// The dialog itself states that its rows describe the .pdf target only.

import { readSettings, writeSetting } from '../options/options.ts';
import type { SettleOptions } from '../options/options.ts';
import type { Invoke, SettingsSnapshot } from '../options/options-draft.ts';

/** How one PDF Options row reports itself. */
export type PdfOptionState = 'fixed' | 'not_applicable' | 'pending' | 'editable';

/** One PDF Options row. */
export interface PdfOptionRow {
  readonly id: string;
  readonly labelKey: string;
  readonly state: PdfOptionState;
  /** Fixed checkbox value (`true`/`false`), or `null` when not a fixed boolean. */
  readonly checked: boolean | null;
  /** Catalog key of a fixed non-checkbox value (e.g. Merge = Overwrite), else `null`. */
  readonly valueKey: string | null;
  /** The fixed truth / pending / not-applicable reason, or the editable preference's explanation. */
  readonly reasonKey: string;
  /**
   * The `cad_set_setting` key this row edits, or `null` when the row is
   * read-only. Only `include_layer_information` is editable today.
   */
  readonly settingKey: string | null;
}

/** One titled group of PDF Options rows (`titleKey: null` carries a lead row). */
export interface PdfOptionGroup {
  readonly id: string;
  readonly titleKey: string | null;
  readonly rows: readonly PdfOptionRow[];
}

/**
 * The nine rows in the reference dialog's order and grouping: one lead row,
 * three Quality rows and five Data rows.
 */
export const PDF_OPTION_GROUPS: readonly PdfOptionGroup[] = Object.freeze([
  {
    id: 'general',
    titleKey: null,
    rows: [
      {
        id: 'show_results_in_viewer',
        labelKey: 'pdf_options.option.show_results_in_viewer',
        state: 'pending',
        checked: null,
        valueKey: null,
        reasonKey: 'pdf_options.reason.show_results_pending',
        settingKey: null,
      },
    ],
  },
  {
    id: 'quality',
    titleKey: 'pdf_options.group.quality',
    rows: [
      {
        id: 'vector_quality',
        labelKey: 'pdf_options.option.vector_quality',
        state: 'pending',
        checked: null,
        valueKey: null,
        reasonKey: 'pdf_options.reason.vector_quality_pending',
        settingKey: null,
      },
      {
        id: 'raster_image_quality',
        labelKey: 'pdf_options.option.raster_image_quality',
        state: 'pending',
        checked: null,
        valueKey: null,
        reasonKey: 'pdf_options.reason.raster_image_quality_pending',
        settingKey: null,
      },
      {
        id: 'merge_control',
        labelKey: 'pdf_options.option.merge_control',
        state: 'fixed',
        checked: null,
        valueKey: 'pdf_options.value.lines_overwrite',
        reasonKey: 'pdf_options.reason.merge_overwrite',
        settingKey: null,
      },
    ],
  },
  {
    id: 'data',
    titleKey: 'pdf_options.group.data',
    rows: [
      {
        id: 'include_layer_information',
        labelKey: 'pdf_options.option.include_layer_information',
        state: 'editable',
        // The default the host reports before the user opts in.
        checked: false,
        valueKey: null,
        reasonKey: 'pdf_options.reason.layers_setting',
        settingKey: 'pdfIncludeLayers',
      },
      {
        id: 'include_hyperlinks',
        labelKey: 'pdf_options.option.include_hyperlinks',
        state: 'pending',
        checked: null,
        valueKey: null,
        reasonKey: 'pdf_options.reason.hyperlinks_pending',
        settingKey: null,
      },
      {
        id: 'create_bookmarks',
        labelKey: 'pdf_options.option.create_bookmarks',
        state: 'pending',
        checked: null,
        valueKey: null,
        reasonKey: 'pdf_options.reason.bookmarks_pending',
        settingKey: null,
      },
      {
        id: 'capture_fonts',
        labelKey: 'pdf_options.option.capture_fonts',
        state: 'not_applicable',
        checked: null,
        valueKey: null,
        reasonKey: 'pdf_options.reason.capture_fonts_na',
        settingKey: null,
      },
      {
        id: 'convert_all_text_to_geometry',
        labelKey: 'pdf_options.option.convert_all_text_to_geometry',
        state: 'fixed',
        checked: true,
        valueKey: null,
        reasonKey: 'pdf_options.reason.text_to_geometry',
        settingKey: null,
      },
    ],
  },
]);

/** `PDF_OPTION_GROUPS` flattened in the dialog's order (all nine rows). */
export const PDF_OPTION_ROWS: readonly PdfOptionRow[] = Object.freeze(
  PDF_OPTION_GROUPS.flatMap(group => group.rows),
);

/** Look up one row by id, or `null` when it is not a modelled row. */
export function pdfOptionRow(id: string): PdfOptionRow | null {
  return PDF_OPTION_ROWS.find(row => row.id === id) ?? null;
}

/** Catalog keys of the dialog chrome and of each row state. */
export const PDF_OPTIONS_STATE_KEYS: Readonly<Record<PdfOptionState, string>> = Object.freeze({
  fixed: 'pdf_options.state.fixed',
  not_applicable: 'pdf_options.state.not_applicable',
  pending: 'pdf_options.state.pending',
  editable: 'pdf_options.state.editable',
});

/** The complete dialog model. */
export const PDF_OPTIONS_MODEL = Object.freeze({
  titleKey: 'pdf_options.title',
  contextNoteKey: 'pdf_options.context_note',
  readOnlyNoteKey: 'pdf_options.read_only_note',
  closeKey: 'pdf_options.close',
  groups: PDF_OPTION_GROUPS,
  rows: PDF_OPTION_ROWS,
});

/** The Plot dialog's `PDF Options...` entry state. */
export interface PdfOptionsEntry {
  readonly visible: boolean;
  readonly enabled: boolean;
  readonly pendingKey: string | null;
}

/**
 * The `PDF Options...` entry for the Plot dialog's current context.
 *
 * The entry only exists while Plot to file is in effect. All rows describe the
 * PDF target, so a plot that could target something else would hide the entry
 * instead of implying the rows apply to every output. A ready drawing is then
 * the only other requirement; the dialog's only write is the persisted layer
 * preference through `cad_set_setting`.
 */
export function pdfOptionsEntry(input: {
  readonly hasDocument: boolean;
  readonly plotToFile: boolean;
}): PdfOptionsEntry {
  if (!input.plotToFile) {
    return {
      visible: false,
      enabled: false,
      pendingKey: 'pdf_options.entry.not_plot_to_file',
    };
  }
  if (!input.hasDocument) {
    return {
      visible: true,
      enabled: false,
      pendingKey: 'pdf_options.entry.no_document',
    };
  }
  return { visible: true, enabled: true, pendingKey: null };
}

// ---------------------------------------------------------------------------
// Include layer information: the one persisted preference
// ---------------------------------------------------------------------------

/** The `cad_settings` field and `cad_set_setting` key for PDF layer info. */
export const PDF_LAYERS_SETTING = 'pdfIncludeLayers';

/**
 * Read the PDF layer preference from a `cad_settings` snapshot.
 *
 * `null` means the host did not report a boolean: the caller keeps the control
 * disabled and never guesses a value.
 */
export function pdfIncludeLayersSetting(
  settings: SettingsSnapshot | null | undefined,
): boolean | null {
  const value = settings?.[PDF_LAYERS_SETTING];
  return typeof value === 'boolean' ? value : null;
}

/** What the host says about the PDF layer preference. */
export type PdfLayersPreference = 'on' | 'off' | 'unknown';

/**
 * Ask the host for the persisted PDF layer preference.
 *
 * A waiting or failed read is `unknown`, never `off`: an unavailable snapshot
 * is not the user's decision, so the row disables itself instead of showing a
 * fabricated unchecked value that the next plot would ignore.
 */
export async function readPdfLayersPreference(
  invoke: Invoke,
): Promise<PdfLayersPreference> {
  const read = await readSettings(invoke);
  if (read.kind !== 'ok') return 'unknown';
  const value = pdfIncludeLayersSetting(read.settings);
  if (value === null) return 'unknown';
  return value ? 'on' : 'off';
}

/** The fate of one PDF layer preference write. */
export type PdfLayersWriteResult =
  | { kind: 'confirmed'; checked: boolean }
  | { kind: 'failed'; reasonKey: string; reason: string };

const defaultPdfSleep = (ms: number) => new Promise<void>(resolve => { setTimeout(resolve, ms); });

/**
 * Write the PDF layer preference and confirm it through a host read-back.
 *
 * `cad_set_setting` only queues the write; the owner thread applies it on a
 * later tick. The result is `confirmed` only when a fresh `cad_settings` read
 * reports the written boolean; a refusal, a failed read or a snapshot that
 * never shows the value is `failed` with a catalog reason, so the checkbox
 * never claims a persistence the host did not confirm.
 */
export async function writePdfLayersPreference(
  invoke: Invoke,
  checked: boolean,
  { attempts = 12, delayMs = 100, sleep = defaultPdfSleep }: SettleOptions = {},
): Promise<PdfLayersWriteResult> {
  const written = await writeSetting(invoke, PDF_LAYERS_SETTING, checked);
  if (written.kind !== 'accepted') {
    return { kind: 'failed', reasonKey: 'pdf_options.error.not_saved', reason: written.code };
  }
  let last: boolean | null = null;
  for (let round = 0; round < Math.max(1, attempts); round += 1) {
    if (round > 0) await sleep(delayMs);
    const read = await readSettings(invoke);
    if (read.kind === 'failed') {
      return { kind: 'failed', reasonKey: 'pdf_options.error.not_saved', reason: read.error };
    }
    if (read.kind === 'waiting') continue;
    const value = pdfIncludeLayersSetting(read.settings);
    last = value;
    if (value === checked) return { kind: 'confirmed', checked: value };
  }
  if (last === null) {
    return {
      kind: 'failed',
      reasonKey: 'pdf_options.error.not_reported',
      reason: '',
    };
  }
  return {
    kind: 'failed',
    reasonKey: 'pdf_options.error.not_saved',
    reason: 'settings.stale_snapshot',
  };
}
