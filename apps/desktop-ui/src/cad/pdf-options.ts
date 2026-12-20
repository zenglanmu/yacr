// PDF Options dialog model (pure data, no React/DOM).
//
// The Plot dialog's `PDF Options...` entry reports the nine options a PDF
// target exposes in the reference dialog. This build's PLOT always writes one
// vector file (.svg or .pdf) chosen in the platform save dialog; the PDF writer
// emits paths only — no font or image resource, no optional-content layers, no
// hyperlinks and no bookmarks — and paints paths in document order, so an
// overlapping line overwrites the one beneath it. Every row is read-only: a
// fixed truth, not applicable, or a pending reason. Nothing here writes a
// setting or changes the PDF writer.
//
// Context: the entry is only useful while Plot to file is in effect (this build
// always plots to file; the save dialog's extension decides SVG versus PDF).
// The dialog itself states that its rows describe the .pdf target only.

/** How one PDF Options row reports itself. */
export type PdfOptionState = 'fixed' | 'not_applicable' | 'pending';

/** One read-only PDF Options row. */
export interface PdfOptionRow {
  readonly id: string;
  readonly labelKey: string;
  readonly state: PdfOptionState;
  /** Fixed checkbox value (`true`/`false`), or `null` when not a fixed boolean. */
  readonly checked: boolean | null;
  /** Catalog key of a fixed non-checkbox value (e.g. Merge = Overwrite), else `null`. */
  readonly valueKey: string | null;
  /** Why the row is read-only: the fixed truth or the pending/not-applicable reason. */
  readonly reasonKey: string;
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
      },
      {
        id: 'raster_image_quality',
        labelKey: 'pdf_options.option.raster_image_quality',
        state: 'pending',
        checked: null,
        valueKey: null,
        reasonKey: 'pdf_options.reason.raster_image_quality_pending',
      },
      {
        id: 'merge_control',
        labelKey: 'pdf_options.option.merge_control',
        state: 'fixed',
        checked: null,
        valueKey: 'pdf_options.value.lines_overwrite',
        reasonKey: 'pdf_options.reason.merge_overwrite',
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
        state: 'pending',
        checked: null,
        valueKey: null,
        reasonKey: 'pdf_options.reason.layers_pending',
      },
      {
        id: 'include_hyperlinks',
        labelKey: 'pdf_options.option.include_hyperlinks',
        state: 'pending',
        checked: null,
        valueKey: null,
        reasonKey: 'pdf_options.reason.hyperlinks_pending',
      },
      {
        id: 'create_bookmarks',
        labelKey: 'pdf_options.option.create_bookmarks',
        state: 'pending',
        checked: null,
        valueKey: null,
        reasonKey: 'pdf_options.reason.bookmarks_pending',
      },
      {
        id: 'capture_fonts',
        labelKey: 'pdf_options.option.capture_fonts',
        state: 'not_applicable',
        checked: null,
        valueKey: null,
        reasonKey: 'pdf_options.reason.capture_fonts_na',
      },
      {
        id: 'convert_all_text_to_geometry',
        labelKey: 'pdf_options.option.convert_all_text_to_geometry',
        state: 'fixed',
        checked: true,
        valueKey: null,
        reasonKey: 'pdf_options.reason.text_to_geometry',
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
});

/** The complete read-only dialog model. */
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
 * the only other requirement; the dialog writes nothing itself.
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
