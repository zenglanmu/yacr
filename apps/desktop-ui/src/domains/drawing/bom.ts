// The drawing BOM write lines used by the panel and its tests.
export function bomSetQuantityCommand(item: number, quantity: string | number): string | null {
  if (!Number.isSafeInteger(item) || item <= 0) return null;
  const parsed = typeof quantity === 'number' ? quantity : Number(quantity);
  if (!Number.isSafeInteger(parsed) || parsed < 0) return null;
  return `BOMSET ${item} QTY ${parsed}`;
}

export function bomDeleteCommand(item: number): string | null {
  return Number.isSafeInteger(item) && item > 0 ? `BOMDELETE ${item}` : null;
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

export function bomSetValueCommand(item: number, key: string, value: string): string | null {
  if (!Number.isSafeInteger(item) || item <= 0) return null;
  if (!/^[A-Z][A-Z0-9_]{0,15}$/.test(key)) return null;
  const text = value.trim();
  if (text === '' || text.length > 128 || /[\u0000-\u001f]/.test(text)) return null;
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
