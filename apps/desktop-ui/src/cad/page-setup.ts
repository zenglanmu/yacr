// Page Setup dialog model (pure data, no React/DOM).
//
// AutoCAD's bare PAGESETUP opens the Page Setup manager; the typed form
// `PAGESETUP <layout> <paper> <width> <height> [<num>:<den>] [0|90|180|270]`
// writes one authored page setup to the layout's PLOTSETTINGS row. This module
// reads the status layout/paper projection and builds that command; the host
// remains the authority for layout existence, paper validation and rollback.
import type { CadActiveSpace, CadLayoutPaperStatus, CadLayoutTab } from './drawing-status.ts';
import type { CadStatus } from './cad-status-shape.ts';

export interface PageSetupDraft {
  readonly paperName: string;
  readonly width: string;
  readonly height: string;
  readonly scale: string;
  readonly rotation: string;
}

export const PAGE_SETUP_ROTATIONS: readonly string[] = Object.freeze(['0', '90', '180', '270']);

const NUMBER = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/;
const CONTROL = /[\u0000-\u001f\u007f]/;

/** Whether typed text is the bare `PAGESETUP` dialog selector. */
export function isPageSetupDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'PAGESETUP';
}

/** The paper-layout rows from the status projection. */
export function pageSetupLayouts(
  status: Partial<CadStatus> | null | undefined,
): readonly CadLayoutTab[] {
  return Array.isArray(status?.layouts) ? status.layouts : [];
}

/** The layout selected when the dialog opens: the active paper layout, else the first. */
export function initialPageSetupLayout(
  status: Partial<CadStatus> | null | undefined,
): string | null {
  const layouts = pageSetupLayouts(status);
  const active: CadActiveSpace | undefined = status?.activeSpace;
  if (active?.kind === 'paper') {
    const found = layouts.find(layout => layout.id === active.id);
    if (found) return found.name;
  }
  return layouts[0]?.name ?? null;
}

/** Format a stored number without scientific notation or trailing `.0`. */
export function formatPageSetupNumber(value: number): string {
  if (!Number.isFinite(value)) return '';
  const text = String(value);
  return text === '-0' ? '0' : text;
}

/** The editable draft for one stored page setup. */
export function pageSetupDraft(paper: CadLayoutPaperStatus): PageSetupDraft {
  return {
    paperName: paper.name,
    width: formatPageSetupNumber(paper.width),
    height: formatPageSetupNumber(paper.height),
    scale: `${formatPageSetupNumber(paper.scaleNumerator)}:${formatPageSetupNumber(paper.scaleDenominator)}`,
    rotation: String(paper.rotation),
  };
}

/** Local validation key for one editable page-setup field, or `null`. */
export function pageSetupFieldErrorKey(field: keyof PageSetupDraft, raw: unknown): string | null {
  const text = String(raw ?? '').trim();
  if (field === 'paperName') {
    if (text.length === 0 || CONTROL.test(text) || text.includes('"') || /\s/.test(text)) {
      return 'page_setup.error.paper_name';
    }
    return null;
  }
  if (field === 'width' || field === 'height') {
    if (!NUMBER.test(text)) return 'page_setup.error.size';
    const number = Number(text);
    return Number.isFinite(number) && number > 0 ? null : 'page_setup.error.size';
  }
  if (field === 'scale') {
    const parts = text.split(':');
    if (parts.length !== 2 || !parts.every(part => NUMBER.test(part.trim()))) {
      return 'page_setup.error.scale';
    }
    const [numerator, denominator] = parts.map(part => Number(part.trim()));
    return Number.isFinite(numerator) && numerator > 0 && Number.isFinite(denominator) && denominator > 0
      ? null
      : 'page_setup.error.scale';
  }
  if (field === 'rotation') return PAGE_SETUP_ROTATIONS.includes(text) ? null : 'page_setup.error.rotation';
  return 'page_setup.error.size';
}

/** The layout name must be one token for the PAGESETUP argument parser. */
export function pageSetupLayoutErrorKey(rawLayout: unknown): string | null {
  const layout = String(rawLayout ?? '').trim();
  if (layout.length === 0 || CONTROL.test(layout) || layout.includes('"') || /\s/.test(layout)) {
    return 'page_setup.error.layout_name';
  }
  return null;
}

/** Whether a valid draft differs from the stored page setup. */
export function pageSetupChanged(paper: CadLayoutPaperStatus, draft: PageSetupDraft): boolean | null {
  for (const field of ['paperName', 'width', 'height', 'scale', 'rotation'] as const) {
    if (pageSetupFieldErrorKey(field, draft[field]) !== null) return null;
  }
  const [numerator, denominator] = draft.scale.split(':').map(part => Number(part.trim()));
  return draft.paperName.trim() !== paper.name.trim()
    || Number(draft.width.trim()) !== paper.width
    || Number(draft.height.trim()) !== paper.height
    || numerator !== paper.scaleNumerator
    || denominator !== paper.scaleDenominator
    || Number(draft.rotation) !== paper.rotation;
}

/** The full `PAGESETUP ...` command for one valid draft, or `null`. */
export function pageSetupCommand(
  rawLayout: unknown,
  draft: PageSetupDraft,
): string | null {
  if (pageSetupLayoutErrorKey(rawLayout) !== null) return null;
  for (const field of ['paperName', 'width', 'height', 'scale', 'rotation'] as const) {
    if (pageSetupFieldErrorKey(field, draft[field]) !== null) return null;
  }
  const layout = String(rawLayout).trim();
  const paper = draft.paperName.trim();
  const width = draft.width.trim();
  const height = draft.height.trim();
  const [numerator, denominator] = draft.scale.split(':').map(part => part.trim());
  const rotation = draft.rotation.trim();
  return `PAGESETUP ${layout} ${paper} ${width} ${height} ${numerator}:${denominator} ${rotation}`;
}
