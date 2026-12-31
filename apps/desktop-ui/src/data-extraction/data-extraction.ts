// Data Extraction dialog model (pure data, no React/DOM).
//
// `DATAEXTRACTION <path.csv>` is the one real surface: the host exports the
// open document's top-level INSERT wide table (fixed `EntityId`/`Block`/`Layer`
// columns plus one column per attribute tag) to a CSV file through its atomic
// file channel. The bare `DATAEXTRACTION` word opens this minimal dialog; the
// host's typed path form stays the authority for the write and every semantic
// refusal.
//
// Pending (always shown as disabled/notes, never faked): DXE/BLK/DFX template
// files, the extraction wizard, non-block object extraction and an in-drawing
// extraction table. Only the CSV export is real.

/** The canonical selector. */
export const DATA_EXTRACTION_SELECTOR = 'DATAEXTRACTION';

/** The fixed CSV columns before the dynamic attribute-tag columns. */
export const DATA_EXTRACTION_FIXED_COLUMNS = Object.freeze(['EntityId', 'Block', 'Layer'] as const);

/** Whether typed text is the bare dialog selector. */
export function isDataExtractionDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === DATA_EXTRACTION_SELECTOR;
}

/**
 * The destination path inside the `DATAEXTRACTION` grammar, or `null`.
 *
 * Quote-aware: a single fully double-quoted token is unquoted, an unquoted path
 * may contain spaces, and a bare quote inside an unquoted path is refused. The
 * basename must end in `.csv` (case-insensitive) with a non-empty stem, and
 * control characters are refused. This mirrors the host's
 * `parse_data_extraction_argument`; every filesystem refusal stays the host's.
 */
export function dataExtractionPath(path: string): string | null {
  const trimmed = path.trim();
  if (trimmed === '') return null;
  let value: string;
  if (trimmed.startsWith('"')) {
    if (trimmed.length < 2 || !trimmed.endsWith('"')) return null;
    value = trimmed.slice(1, -1);
    if (value === '' || value.includes('"')) return null;
  } else {
    if (trimmed.includes('"')) return null;
    value = trimmed;
  }
  if (/[\u0000-\u001f\u007f-\u009f]/.test(value)) return null;
  const base = value.split(/[\\/]/).pop() ?? '';
  if (base.length <= 4) return null;
  return base.toLowerCase().endsWith('.csv') ? value : null;
}

/** Whether a typed argument is a valid `DATAEXTRACTION` destination path. */
export function isDataExtractionPathArgument(argument: string): boolean {
  return dataExtractionPath(argument) !== null;
}

export function dataExtractionPathValid(path: string): boolean {
  return dataExtractionPath(path) !== null;
}

/**
 * The typed `DATAEXTRACTION <path.csv>` line, or `null` outside the grammar.
 *
 * The returned tail carries the user's spelling (the command-text table keeps
 * the `DATAEXTRACTION` path tail), so a case-sensitive filesystem path is not
 * upper-cased on the way to the host.
 */
export function dataExtractionCommand(path: string): string | null {
  const value = dataExtractionPath(path);
  if (value === null) return null;
  // The host trims the typed argument before parsing and unquotes one fully
  // double-quoted token. A destination whose own name starts or ends with a
  // space keeps its quotes, or the host would trim the name and write a
  // different file than the one the user typed.
  const tail = value === value.trim() ? value : `"${value}"`;
  return `${DATA_EXTRACTION_SELECTOR} ${tail}`;
}

/**
 * Whether the dialog's Export action may dispatch one line.
 *
 * A drawing must be open, the host must admit `DATAEXTRACTION` and the path
 * must be inside the grammar. Every semantic refusal (no filesystem, unwritable
 * destination) stays the host's.
 */
export function dataExtractionReady(input: {
  readonly path: string;
  readonly documentOpen: boolean;
  readonly commandAdmitted: boolean;
}): boolean {
  return input.documentOpen
    && input.commandAdmitted
    && dataExtractionCommand(input.path) !== null;
}
