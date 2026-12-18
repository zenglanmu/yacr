// Page Setup dialog model (pure data, no React/DOM).
//
// AutoCAD's bare PAGESETUP opens the Page Setup Manager; the typed form
// `PAGESETUP <layout> <paper> <width> <height> [<num>:<den>] [0|90|180|270]`
// writes one authored page setup to the layout's PLOTSETTINGS row. This module
// reads the status layout/paper projection and builds that command, plus the
// Manager's list/detail/button projection; the host remains the authority for
// layout existence, paper validation and rollback.
import type { CadActiveSpace, CadLayoutPaperStatus, CadLayoutTab } from './drawing-status.ts';
import type { CadStatus } from './cad-status-shape.ts';
import { layoutSpaceCommand } from '../layout/layout-tabs.ts';

export interface PageSetupDraft {
  readonly paperName: string;
  readonly width: string;
  readonly height: string;
  readonly scale: string;
  readonly rotation: string;
}

export const PAGE_SETUP_ROTATIONS: readonly string[] = Object.freeze(['0', '90', '180', '270']);

/** One `Base setup` entry of the New Page Setup dialog (AutoCAD 2024 order). */
export interface NewPageSetupBaseOption {
  readonly id: 'none' | 'default_output_device' | 'previous_plot';
  readonly labelKey: string;
}

/** The official 2024 `Base setup` list: `<None>` first, which is the default. */
export const NEW_PAGE_SETUP_BASE_OPTIONS: readonly NewPageSetupBaseOption[] = Object.freeze([
  { id: 'none', labelKey: 'new_page_setup.option.none' },
  { id: 'default_output_device', labelKey: 'new_page_setup.option.default_output_device' },
  { id: 'previous_plot', labelKey: 'new_page_setup.option.previous_plot' },
]);

export const NEW_PAGE_SETUP_DEFAULT_BASE = 'none';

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

/** One row of the Page Setup Manager's `Page setups` list. */
export interface PageSetupManagerRow {
  /** The wire layout id (also the `SPACE #<id>` target). */
  readonly id: number;
  readonly name: string;
  /** The official `*Layout1*` label for a layout-owned (unnamed) setup. */
  readonly label: string;
  /** Whether this row is the drawing's active paper layout. */
  readonly current: boolean;
  readonly supported: boolean;
  readonly paper: CadLayoutPaperStatus | null;
}

/** One row of the `Selected page setup details` group. */
export interface PageSetupManagerDetailRow {
  readonly id: string;
  readonly labelKey: string;
  /** Real projected text, or `null` when this build does not model the field. */
  readonly value: string | null;
  /** Catalog key for the disabled placeholder when `value` is `null`. */
  readonly valueKey: string | null;
  /** `true` for an unmodelled field (disabled placeholder + pending). */
  readonly pending: boolean;
}

/** One Manager button's admission; a pending button names why it cannot run. */
export interface PageSetupManagerButton {
  readonly enabled: boolean;
  readonly command: string | null;
  readonly pendingKey: string | null;
}

export interface PageSetupManagerModel {
  readonly currentLayout: {
    readonly kind: 'model' | 'paper' | 'none';
    readonly name: string | null;
  };
  /** Named page setups are not modelled, so the current setup is always `<None>`. */
  readonly currentPageSetupName: string | null;
  readonly rows: readonly PageSetupManagerRow[];
  readonly selected: PageSetupManagerRow | null;
  readonly details: readonly PageSetupManagerDetailRow[];
  readonly buttons: {
    readonly setCurrent: PageSetupManagerButton;
    readonly create: PageSetupManagerButton;
    readonly modify: PageSetupManagerButton;
    readonly importSetup: PageSetupManagerButton;
    readonly close: PageSetupManagerButton;
    readonly help: PageSetupManagerButton;
  };
  readonly displayWhenCreatingNewLayout: {
    readonly enabled: false;
    readonly pendingKey: string;
  };
}

/** One button of the New Page Setup dialog; a pending button names why it cannot run. */
export interface NewPageSetupButton {
  readonly enabled: boolean;
  readonly pendingKey: string | null;
}

/**
 * The New Page Setup projection (AutoCAD 2024 fields).
 *
 * The host has no named page-setup model and no page-setup storage: the name
 * field and the `Base setup` list are disabled pending controls, `OK` and
 * `Help` are disabled with their pending reason, and only `Cancel` closes.
 */
export interface NewPageSetupModel {
  readonly titleKey: string;
  readonly nameLabelKey: string;
  readonly namePlaceholderKey: string;
  readonly nameEnabled: false;
  readonly namePendingKey: string;
  readonly baseLabelKey: string;
  readonly baseOptions: readonly NewPageSetupBaseOption[];
  readonly baseSelected: string;
  readonly baseEnabled: false;
  readonly basePendingKey: string;
  readonly pendingNoticeKey: string;
  readonly buttons: {
    readonly ok: NewPageSetupButton;
    readonly cancel: NewPageSetupButton;
    readonly help: NewPageSetupButton;
  };
}

/** The full New Page Setup projection: official fields, all pending/disabled. */
export function newPageSetupModel(): NewPageSetupModel {
  return {
    titleKey: 'new_page_setup.title',
    nameLabelKey: 'new_page_setup.name',
    namePlaceholderKey: 'new_page_setup.name_placeholder',
    nameEnabled: false,
    namePendingKey: 'new_page_setup.pending.name',
    baseLabelKey: 'new_page_setup.base_setup',
    baseOptions: NEW_PAGE_SETUP_BASE_OPTIONS,
    baseSelected: NEW_PAGE_SETUP_DEFAULT_BASE,
    baseEnabled: false,
    basePendingKey: 'new_page_setup.pending.base_setup',
    pendingNoticeKey: 'new_page_setup.pending.notice',
    buttons: {
      ok: { enabled: false, pendingKey: 'new_page_setup.pending.ok' },
      cancel: { enabled: true, pendingKey: null },
      help: { enabled: false, pendingKey: 'new_page_setup.pending.help' },
    },
  };
}

function activePaperLayoutId(status: Partial<CadStatus> | null | undefined): number | null {
  const active = status?.activeSpace;
  return active?.kind === 'paper' ? active.id : null;
}

/** The real `Current layout:` line: a paper layout, `Model`, or no document. */
export function pageSetupManagerCurrentLayout(
  status: Partial<CadStatus> | null | undefined,
): PageSetupManagerModel['currentLayout'] {
  if (!status?.documentLabel) return { kind: 'none', name: null };
  const active = status.activeSpace;
  if (active?.kind === 'model') return { kind: 'model', name: null };
  if (active?.kind === 'paper') {
    const found = pageSetupLayouts(status).find(layout => layout.id === active.id);
    return { kind: 'paper', name: found?.name ?? null };
  }
  return { kind: 'none', name: null };
}

/**
 * The `Page setups` rows projected from real paper layouts.
 *
 * Model space has no page setup and is deliberately not listed; the current
 * layout line still names `Model` when model space is active.
 */
export function pageSetupManagerRows(
  status: Partial<CadStatus> | null | undefined,
): readonly PageSetupManagerRow[] {
  const activeId = activePaperLayoutId(status);
  return pageSetupLayouts(status).map(layout => ({
    id: layout.id,
    name: layout.name,
    label: `*${layout.name}*`,
    current: layout.id === activeId,
    supported: layout.supported,
    paper: layout.paper ?? null,
  }));
}

/** The Manager row selected when it opens: active paper layout, else the first. */
export function initialPageSetupManagerSelection(
  status: Partial<CadStatus> | null | undefined,
): number | null {
  const rows = pageSetupManagerRows(status);
  const active = rows.find(row => row.current);
  if (active) return active.id;
  return rows[0]?.id ?? null;
}

/**
 * The `Set Current` line for one row: the same `SPACE #<id>` the layout tab
 * dispatches. Only a non-current, supported paper layout is admissible.
 */
export function pageSetupSetCurrentCommand(
  row: PageSetupManagerRow | null | undefined,
): string | null {
  if (!row || row.current || !row.supported) return null;
  return layoutSpaceCommand(row.id);
}

const PENDING_DETAIL_KEY = 'page_setup_manager.pending.not_modeled';

function pendingDetail(id: string, labelKey: string): PageSetupManagerDetailRow {
  return {
    id,
    labelKey,
    value: null,
    valueKey: PENDING_DETAIL_KEY,
    pending: true,
  };
}

/**
 * The `Selected page setup details` rows: real paper name/width/height/scale/
 * rotation plus disabled pending placeholders for the unmodelled plot fields.
 */
export function pageSetupManagerDetails(
  row: PageSetupManagerRow | null | undefined,
): readonly PageSetupManagerDetailRow[] {
  const details: PageSetupManagerDetailRow[] = [
    pendingDetail('device_name', 'page_setup_manager.detail.device_name'),
    pendingDetail('plotter', 'page_setup_manager.detail.plotter'),
    pendingDetail('plot_style_table', 'page_setup_manager.detail.plot_style_table'),
  ];
  const paper = row?.paper ?? null;
  if (paper) {
    const scale = `${formatPageSetupNumber(paper.scaleNumerator)}:${formatPageSetupNumber(paper.scaleDenominator)}`;
    details.push(
      {
        id: 'paper_name',
        labelKey: 'page_setup_manager.detail.paper_name',
        value: paper.name,
        valueKey: null,
        pending: false,
      },
      {
        id: 'width',
        labelKey: 'page_setup_manager.detail.width',
        value: `${formatPageSetupNumber(paper.width)} mm`,
        valueKey: null,
        pending: false,
      },
      {
        id: 'height',
        labelKey: 'page_setup_manager.detail.height',
        value: `${formatPageSetupNumber(paper.height)} mm`,
        valueKey: null,
        pending: false,
      },
      {
        id: 'scale',
        labelKey: 'page_setup_manager.detail.scale',
        value: scale,
        valueKey: null,
        pending: false,
      },
      {
        id: 'rotation',
        labelKey: 'page_setup_manager.detail.rotation',
        value: `${formatPageSetupNumber(paper.rotation)}°`,
        valueKey: null,
        pending: false,
      },
    );
  }
  details.push(
    pendingDetail('plot_area', 'page_setup_manager.detail.plot_area'),
    pendingDetail('where', 'page_setup_manager.detail.where'),
    pendingDetail('description', 'page_setup_manager.detail.description'),
  );
  return details;
}

/** The full Manager projection for one drawing status and selected row id. */
export function pageSetupManagerModel(
  status: Partial<CadStatus> | null | undefined,
  selectedId: number | null = null,
): PageSetupManagerModel {
  const rows = pageSetupManagerRows(status);
  const fallbackId = initialPageSetupManagerSelection(status);
  const chosenId = selectedId !== null && rows.some(row => row.id === selectedId)
    ? selectedId
    : fallbackId;
  const selected = rows.find(row => row.id === chosenId) ?? null;
  const setCurrentCommand = pageSetupSetCurrentCommand(selected);
  return {
    currentLayout: pageSetupManagerCurrentLayout(status),
    currentPageSetupName: null,
    rows,
    selected,
    details: pageSetupManagerDetails(selected),
    buttons: {
      setCurrent: {
        enabled: selected !== null && setCurrentCommand !== null,
        command: setCurrentCommand,
        pendingKey: null,
      },
      create: {
        enabled: true,
        command: null,
        pendingKey: null,
      },
      modify: {
        enabled: selected !== null && selected.supported,
        command: null,
        pendingKey: null,
      },
      importSetup: {
        enabled: false,
        command: null,
        pendingKey: 'page_setup_manager.pending.import',
      },
      close: {
        enabled: true,
        command: null,
        pendingKey: null,
      },
      help: {
        enabled: false,
        command: null,
        pendingKey: 'page_setup_manager.pending.help',
      },
    },
    displayWhenCreatingNewLayout: {
      enabled: false,
      pendingKey: 'page_setup_manager.pending.display_new_layout',
    },
  };
}
