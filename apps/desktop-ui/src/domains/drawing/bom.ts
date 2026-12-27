// The drawing BOM write lines used by the panel and its tests. Every builder
// here is only a UI entry point for an existing typed host command; local
// checks mirror the typed argument grammar and never invent document state.
export function bomSetQuantityCommand(item: number, quantity: string | number): string | null {
  if (!Number.isSafeInteger(item) || item <= 0) return null;
  const parsed = typeof quantity === 'number' ? quantity : Number(quantity);
  if (!Number.isSafeInteger(parsed) || parsed < 0) return null;
  return `BOMSET ${item} QTY ${parsed}`;
}

export function bomDeleteCommand(item: number): string | null {
  return Number.isSafeInteger(item) && item > 0 ? `BOMDELETE ${item}` : null;
}

/** Clear the active sheet's whole BOM table (destructive). */
export function bomClearCommand(): 'BOMCLEAR' {
  return 'BOMCLEAR';
}

/** Renumber the active sheet's BOM items sequentially in row order. */
export function bomRenumberCommand(): 'BOMRENUMBER' {
  return 'BOMRENUMBER';
}

/** At most 128 UTF-8 bytes, as `DrawingBomTable::validate` enforces. */
function partToken(part: string): string | null {
  const name = part.trim();
  if (name === '') return null;
  if (new TextEncoder().encode(name).length > 128) return null;
  if (/[\u0000-\u001f]/.test(name)) return null;
  // The command grammar has no escape for a quote, so a name that needs one is
  // not representable as one token.
  if (name.includes('"')) return null;
  return /\s/.test(name) ? `"${name}"` : name;
}

function bomQuantity(qty: string | number): number | null {
  const parsed = typeof qty === 'number' ? qty : Number(qty);
  return Number.isSafeInteger(parsed) && parsed >= 0 ? parsed : null;
}

/** Append one row with the next free item (`BOMINSERT <part> [<qty>]`). */
export function bomInsertCommand(part: string, qty?: string | number): string | null {
  const token = partToken(part);
  if (token === null) return null;
  if (qty === undefined || qty === '') return `BOMINSERT ${token}`;
  const quantity = bomQuantity(qty);
  return quantity === null ? null : `BOMINSERT ${token} ${quantity}`;
}

/** Duplicate one row (`BOMCOPY <item> [<qty>]`). */
export function bomCopyCommand(item: number, qty?: string | number): string | null {
  if (!Number.isSafeInteger(item) || item <= 0) return null;
  if (qty === undefined || qty === '') return `BOMCOPY ${item}`;
  const quantity = bomQuantity(qty);
  return quantity === null ? null : `BOMCOPY ${item} ${quantity}`;
}

/** Move one row one position earlier (`BOMMOVEUP <item>`). */
export function bomMoveUpCommand(item: number): string | null {
  return Number.isSafeInteger(item) && item > 0 ? `BOMMOVEUP ${item}` : null;
}

/** Move one row one position later (`BOMMOVEDOWN <item>`). */
export function bomMoveDownCommand(item: number): string | null {
  return Number.isSafeInteger(item) && item > 0 ? `BOMMOVEDOWN ${item}` : null;
}

/** Stable reorder by part name (`PART`) or quantity (`QTY`). */
export function bomSortCommand(field: 'PART' | 'QTY' | string): string | null {
  return field === 'PART' || field === 'QTY' ? `BOMSORT ${field}` : null;
}

export type BomColumn = 'ITEM' | 'PART' | 'QTY';

const COLUMNS: readonly BomColumn[] = ['ITEM', 'PART', 'QTY'];

function isColumn(value: string): value is BomColumn {
  return (COLUMNS as readonly string[]).includes(value);
}

function isFiniteWithin(value: number, min: number, max: number): boolean {
  return Number.isFinite(value) && value >= min && value <= max;
}

export function bomTemplateHeaderCommand(slot: string, text: string): string | null {
  if (!isColumn(slot)) return null;
  const header = text.trim();
  if (header === '' || header.length > 24 || /[\u0000-\u001f]/.test(header)) return null;
  return `BOMTEMPLATE HEADER ${slot} ${header}`;
}

export function bomTemplateWidthCommand(slot: string, width: string | number): string | null {
  if (!isColumn(slot)) return null;
  const parsed = typeof width === 'number' ? width : Number(width);
  return isFiniteWithin(parsed, 8, 200) ? `BOMTEMPLATE WIDTH ${slot} ${parsed}` : null;
}

export function bomTemplateHeightCommand(height: string | number): string | null {
  const parsed = typeof height === 'number' ? height : Number(height);
  return isFiniteWithin(parsed, 1.5, 12) ? `BOMTEMPLATE HEIGHT ${parsed}` : null;
}

export function bomTemplateResetCommand(): string {
  return 'BOMTEMPLATE RESET';
}

/**
 * `BOMSET <item> <KEY> <value>` for one document-defined extra column; a
 * blank value sends the two-token `BOMSET <item> <KEY>` clear form (the host
 * trims the value and removes the override). The key shape matches the host's
 * `BomColumn::validate`; item and key are still checked for the clear form.
 */
export function bomSetValueCommand(item: number, key: string, value: string): string | null {
  if (!Number.isSafeInteger(item) || item <= 0) return null;
  if (!/^[A-Z][A-Z0-9_]{0,15}$/.test(key)) return null;
  const text = value.trim();
  if (text === '') return `BOMSET ${item} ${key}`;
  if (text.length > 128 || /[\u0000-\u001f]/.test(text)) return null;
  return `BOMSET ${item} ${key} ${text}`;
}

export function bomColumnAddCommand(key: string, header: string): string | null {
  const column = key.trim().toUpperCase();
  if (!/^[A-Z][A-Z0-9_]{0,15}$/.test(column)) return null;
  if (column === 'ITEM' || column === 'PART' || column === 'QTY') return null;
  const label = header.trim();
  if (label.length > 24 || /[\u0000-\u001f]/.test(label)) return null;
  return `BOMCOLUMN ADD ${column}${label === '' ? '' : ` ${label}`}`;
}

export function bomColumnDeleteCommand(key: string): string | null {
  const column = key.trim().toUpperCase();
  return /^[A-Z][A-Z0-9_]{0,15}$/.test(column) ? `BOMCOLUMN DELETE ${column}` : null;
}

/**
 * `BOMEXPORT <path.csv>`: export the active sheet's stored BOM to a CSV file.
 * The whole trimmed tail is the destination path (it may contain spaces and
 * keeps its typed case); a runtime without a filesystem and every semantic
 * refusal stay the host's (`unsupported-runtime: bom-export`, `bomexport.*`).
 */
export function bomExportCommand(path: string): string | null {
  const destination = path.trim();
  if (destination === '') return null;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(destination)) return null;
  return destination.toLowerCase().endsWith('.csv') ? `BOMEXPORT ${destination}` : null;
}

function derivedKey(key: string): string | null {
  const column = key.trim().toUpperCase();
  if (!/^[A-Z][A-Z0-9_]{0,15}$/.test(column)) return null;
  return column === 'ITEM' || column === 'PART' || column === 'QTY' ? null : column;
}

/**
 * `BOMDERIVED ADD <KEY> <HEADER> <SOURCE>`: define a read-only derived column
 * (`QTY x <SOURCE>` extra column). The host still checks that SOURCE names a
 * defined extra column, that KEY is free and the four-column cap.
 */
export function bomDerivedAddCommand(key: string, header: string, source: string): string | null {
  const column = derivedKey(key);
  const from = derivedKey(source);
  if (column === null || from === null) return null;
  const label = header.trim();
  if (label === '' || label.length > 24 || /[\u0000-\u001f\u007f-\u009f]/.test(label)) return null;
  return `BOMDERIVED ADD ${column} ${label} ${from}`;
}

/** `BOMDERIVED DELETE <KEY>`: remove one derived-column definition. */
export function bomDerivedDeleteCommand(key: string): string | null {
  const column = key.trim().toUpperCase();
  return /^[A-Z][A-Z0-9_]{0,15}$/.test(column) ? `BOMDERIVED DELETE ${column}` : null;
}

/** The cross-sheet aggregate command (writes on the active sheet). */
export function bomRollupCommand(): string {
  return 'BOMROLLUP';
}

function templateName(name: string): string | null {
  const token = name.trim();
  return /^[A-Za-z0-9_.-]{1,32}$/.test(token) ? token : null;
}

export function bomTemplateSaveCommand(name: string): string | null {
  const token = templateName(name);
  return token === null ? null : `BOMTEMPLATESAVE ${token}`;
}

export function bomTemplateApplyCommand(name: string): string | null {
  const token = templateName(name);
  return token === null ? null : `BOMTEMPLATEAPPLY ${token}`;
}

export function bomTemplateDeleteCommand(name: string): string | null {
  const token = templateName(name);
  return token === null ? null : `BOMTEMPLATEDELETE ${token}`;
}
