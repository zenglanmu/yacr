// file-size-exempt: single function exceeds the limit; splitting requires refactoring its body
// Page Setup dialog model (pure data, no React/DOM).
//
// The bare PAGESETUP opens the Page Setup Manager; `PAGESETUP <layout> <paper>
// <width> <height> [<num>:<den>] [0|90|180|270]` writes one authored page setup
// to the layout's PLOTSETTINGS row. Two stores are projected side by side: the
// per-layout PLOTSETTINGS record (paper/scale/rotation/provenance) and the
// drawing's named page-setup library (`cad_page_setups`), whose `PAGESETUP
// SAVE|RENAME|DELETE` writers this module also builds. The host owns layout
// existence, paper validation, the library cap and rollback. The Manager lists
// both layouts (`*Layout1*`) and named setups; `Import...` is the real
// `PSETUPIN LIST|FROM` flow, and `New...` opens the New Page Setup dialog
// (name + `Start with`) whose Page Setup step writes the chosen values and
// captures them with `PAGESETUP SAVE <name> <layout>`.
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

const NUMBER = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/;
const CONTROL = /[\u0000-\u001f\u007f]/;

/**
 * One `PAGESETUP` name token: the name itself when it is one token, quoted when
 * it contains spaces, `null` when it cannot be represented.
 *
 * The host grammar accepts a double-quoted name (the same convention its other
 * name arguments use), so a printed paper name such as
 * `ISO A4 (210.00 x 297.00 MM)` — which a drawing's `PLOTSETTINGS` really
 * stores — can be written back instead of being refused for its spaces. A `"`
 * inside the name stays unrepresentable and is refused.
 */
export function quotePageSetupName(raw: unknown): string | null {
  const text = String(raw ?? '').trim();
  if (text.length === 0 || CONTROL.test(text) || text.includes('"')) return null;
  return /\s/.test(text) ? `"${text}"` : text;
}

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
    return quotePageSetupName(text) === null ? 'page_setup.error.paper_name' : null;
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

/** The layout name must be representable as one PAGESETUP name token. */
export function pageSetupLayoutErrorKey(rawLayout: unknown): string | null {
  return quotePageSetupName(rawLayout) === null ? 'page_setup.error.layout_name' : null;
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
  const layout = quotePageSetupName(rawLayout);
  const paper = quotePageSetupName(draft.paperName);
  if (layout === null || paper === null) return null;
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
  /**
   * The row's display label: the official `*Layout1*` form.
   *
   * The drawing does not store which named page setup a layout was applied
   * from, so the parenthesised `(Named Setup)` suffix is not invented; the
   * asterisks alone identify the entry as a layout's page setup.
   */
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
  /** Real projected text, or `null` when the cell uses a localized placeholder. */
  readonly value: string | null;
  /** Catalog key of the official placeholder when the real field is absent. */
  readonly valueKey: string | null;
}

/** One Manager button's admission; a pending button names why it cannot run. */
export interface PageSetupManagerButton {
  readonly enabled: boolean;
  readonly command: string | null;
  readonly pendingKey: string | null;
}

/**
 * One entry of the Manager's `Page setups` list: a layout's stored page setup
 * (official `*Layout1*` label) or a named page setup from the drawing's
 * library.
 */
export interface PageSetupManagerItem {
  /** Stable selection key: `layout:<id>` or `named:<name>`. */
  readonly key: string;
  readonly kind: 'layout' | 'named';
  readonly name: string;
  readonly label: string;
  readonly layoutId: number | null;
  readonly current: boolean;
  readonly supported: boolean;
  readonly paper: CadLayoutPaperStatus | null;
  readonly entry: PageSetupLibraryEntry | null;
}

export interface PageSetupManagerModel {
  readonly currentLayout: {
    readonly kind: 'model' | 'paper' | 'none';
    readonly name: string | null;
  };
  /** Applied setup name, or `null` (the layout stores values, never a name). */
  readonly currentPageSetup: string | null;
  readonly rows: readonly PageSetupManagerRow[];
  readonly items: readonly PageSetupManagerItem[];
  readonly selectedItem: PageSetupManagerItem | null;
  readonly selected: PageSetupManagerRow | null;
  /** The layout `New...` captures (the current paper layout when there is one). */
  readonly captureLayout: string | null;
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
  /**
   * The drawing's **named page setups** (`cad_page_setups`).
   *
   * `available` is false while the read has not answered (or the carrier has no
   * lane): every library action is then disabled with `pendingKey`, never
   * enabled against an empty list that could read as "this drawing has none".
   */
  readonly named: {
    readonly available: boolean;
    readonly pendingKey: string | null;
    readonly rows: readonly PageSetupLibraryRow[];
    readonly selected: PageSetupLibraryRow | null;
    readonly emptyKey: string;
    readonly buttons: {
      readonly rename: PageSetupManagerButton;
      readonly delete: PageSetupManagerButton;
    };
  };
}

/** The page setup values a new named setup starts from. */
export type NewPageSetupBase =
  | { readonly kind: 'none' }
  | { readonly kind: 'layout'; readonly layoutName: string }
  | { readonly kind: 'named'; readonly entryName: string };

/** One row of the New Page Setup dialog's `Start with` list. */
export interface NewPageSetupStartOption {
  readonly id: string;
  readonly labelKey: string | null;
  readonly label: string | null;
  readonly base: NewPageSetupBase | null;
  /** Non-null when the row has no model here and stays disabled. */
  readonly pendingKey: string | null;
}

export interface NewPageSetupModel {
  readonly titleKey: string;
  readonly nameLabelKey: string;
  readonly baseLabelKey: string;
  readonly options: readonly NewPageSetupStartOption[];
  readonly defaultBaseId: string;
  readonly defaultName: string;
  readonly nameInvalidKey: string;
  readonly nameExistsKey: string;
  readonly helpPendingKey: string;
}

/** First unused `SetupN` name (case-insensitive) offered to a new page setup. */
export function defaultNewPageSetupName(library: PageSetupLibrary | null | undefined): string {
  const taken = new Set((library?.setups ?? []).map(entry => entry.name.toLowerCase()));
  for (let index = 1; index <= 9999; index += 1) {
    const candidate = `Setup${index}`;
    if (!taken.has(candidate.toLowerCase())) return candidate;
  }
  return 'Setup1';
}

function startOption(
  id: string, base: NewPageSetupBase | null, pendingKey: string | null,
  labelKey: string | null = null, label: string | null = null,
): NewPageSetupStartOption {
  return { id, labelKey, label, base, pendingKey };
}

/**
 * The real `Start with` rows: `<None>`, the two unmodelled output-device
 * templates (disabled), the target layout's page setup and named setups.
 */
export function newPageSetupOptions(
  status: Partial<CadStatus> | null | undefined,
  library: PageSetupLibrary | null | undefined,
  targetLayoutName: string | null = null,
): readonly NewPageSetupStartOption[] {
  const layouts = pageSetupLayouts(status);
  const active = status?.activeSpace;
  const activeName = active?.kind === 'paper'
    ? layouts.find(layout => layout.id === active.id)?.name ?? null
    : null;
  const layoutName = targetLayoutName ?? activeName ?? layouts[0]?.name ?? null;
  const layout = layoutName === null ? null : layouts.find(row => row.name === layoutName) ?? null;
  const options: NewPageSetupStartOption[] = [
    startOption('none', { kind: 'none' }, null, 'new_page_setup.option.none'),
    startOption('default_output_device', null, 'new_page_setup.unavailable',
      'new_page_setup.option.default_output_device'),
    startOption('previous_plot', null, 'new_page_setup.unavailable',
      'new_page_setup.option.previous_plot'),
  ];
  if (layout !== null) {
    options.push(startOption('layout', { kind: 'layout', layoutName: layout.name }, null,
      null, `*${layout.name}*`));
  }
  for (const entry of library?.setups ?? []) {
    options.push(startOption(`named:${entry.name}`,
      { kind: 'named', entryName: entry.name }, null, null, entry.name));
  }
  return options;
}

/** The New Page Setup dialog model for one drawing and its named library. */
export function newPageSetupModel(
  status: Partial<CadStatus> | null | undefined, library: PageSetupLibrary | null | undefined,
  targetLayoutName: string | null = null,
): NewPageSetupModel {
  const options = newPageSetupOptions(status, library, targetLayoutName);
  return {
    titleKey: 'new_page_setup.title',
    nameLabelKey: 'new_page_setup.name',
    baseLabelKey: 'new_page_setup.base_setup',
    options,
    defaultBaseId: options.some(option => option.id === 'layout') ? 'layout' : 'none',
    defaultName: defaultNewPageSetupName(library),
    nameInvalidKey: 'new_page_setup.name_invalid',
    nameExistsKey: 'new_page_setup.name_exists',
    helpPendingKey: 'new_page_setup.pending.help',
  };
}

/**
 * The values a new named setup starts with: a named base copies that entry;
 * `<None>` and the layout row copy the target layout's stored page setup.
 */
export function newPageSetupInitialDraft(
  status: Partial<CadStatus> | null | undefined,
  library: PageSetupLibrary | null | undefined,
  base: NewPageSetupBase,
  targetLayoutName: string | null,
): PageSetupDraft | null {
  if (base.kind === 'named') {
    const entry = pageSetupLibraryEntry(library, base.entryName);
    return entry === null ? null : pageSetupLibraryDraft(entry);
  }
  const layoutName = base.kind === 'layout' ? base.layoutName : targetLayoutName;
  const layout = pageSetupLayouts(status).find(row => row.name === layoutName) ?? null;
  const paper = layout?.paper ?? null;
  return paper === null ? null : pageSetupDraft(paper);
}

function activePaperLayoutId(status: Partial<CadStatus> | null | undefined): number | null {
  const active = status?.activeSpace;
  return active?.kind === 'paper' ? active.id : null;
}

/** The real `Current layout:` line: a paper layout, `Model`, or no document. */
export function pageSetupManagerCurrentLayout(
  status: Partial<CadStatus> | null | undefined,
): PageSetupManagerModel['currentLayout'] {
  if (!status?.documentLabel || status?.loading === true) return { kind: 'none', name: null };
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
  if (!status?.documentLabel || status?.loading === true) return [];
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

/**
 * The `Current page setup:` name: always `null`, because a layout's stored page
 * setup carries values and provenance but never the named setup it came from.
 * The Manager renders `<None>` instead of guessing an entry.
 */
export function pageSetupManagerCurrentSetup(
  _status: Partial<CadStatus> | null | undefined,
): PageSetupManagerModel['currentPageSetup'] {
  return null;
}

/** The Manager's `Plot size` text: the stored paper name and its dimensions. */
export function pageSetupPlotSize(paper: CadLayoutPaperStatus): string {
  return `${paper.name} (${formatPageSetupNumber(paper.width)} x ${formatPageSetupNumber(paper.height)} mm)`;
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

/** The `Plot size` text of one named library entry: its stored paper and unit. */
export function pageSetupEntryPlotSize(entry: PageSetupLibraryEntry): string {
  const unit = entry.paperUnits === 'px' ? 'px' : entry.paperUnits;
  return `${entry.paperName} (${formatPageSetupNumber(entry.width)} x ${formatPageSetupNumber(entry.height)} ${unit})`;
}

function detailRow(id: string, labelKey: string, value: string | null, valueKey: string | null): PageSetupManagerDetailRow {
  return { id, labelKey, value, valueKey };
}
function realDetail(id: string, labelKey: string, value: string): PageSetupManagerDetailRow {
  return detailRow(id, labelKey, value, null);
}
function placeholderDetail(id: string, labelKey: string, valueKey: string): PageSetupManagerDetailRow {
  return detailRow(id, labelKey, null, valueKey);
}
/**
 * The official `Selected page setup details` rows, in order: Device name,
 * Plotter, Plot size, Where and Description. Plot size is the real stored
 * paper; unmodelled output-device fields use the official placeholders.
 */
export function pageSetupManagerDetails(
  row: PageSetupManagerRow | null | undefined,
  entry: PageSetupLibraryEntry | null = null,
): readonly PageSetupManagerDetailRow[] {
  const paper = row?.paper ?? null;
  const device = paper?.plotDevice?.trim() ?? '';
  const plotSize = paper !== null
    ? pageSetupPlotSize(paper)
    : entry !== null
      ? pageSetupEntryPlotSize(entry)
      : null;
  return [
    device !== ''
      ? realDetail('device_name', 'page_setup_manager.detail.device_name', device)
      : placeholderDetail('device_name', 'page_setup_manager.detail.device_name', 'page_setup_manager.detail_value.none'),
    placeholderDetail('plotter', 'page_setup_manager.detail.plotter', 'page_setup_manager.detail_value.none'),
    plotSize !== null
      ? realDetail('paper_size', 'page_setup_manager.detail.paper_size', plotSize)
      : placeholderDetail('paper_size', 'page_setup_manager.detail.paper_size', 'page_setup_manager.detail_value.none'),
    placeholderDetail('where', 'page_setup_manager.detail.where', 'page_setup_manager.detail_value.not_applicable'),
    device === ''
      ? placeholderDetail('description', 'page_setup_manager.detail.description', 'page_setup_manager.detail_value.description_none')
      : realDetail('description', 'page_setup_manager.detail.description', ''),
  ];
}

/**
 * The single `Page setups` list: the drawing's paper layouts first, then the
 * drawing's named page setups (in the host's save order).
 */
export function pageSetupManagerItems(
  status: Partial<CadStatus> | null | undefined,
  library: PageSetupLibrary | null | undefined = null,
): readonly PageSetupManagerItem[] {
  const layouts: PageSetupManagerItem[] = pageSetupManagerRows(status).map(row => ({
    key: `layout:${row.id}`,
    kind: 'layout',
    name: row.name,
    label: row.label,
    layoutId: row.id,
    current: row.current,
    supported: row.supported,
    paper: row.paper,
    entry: null,
  }));
  // Named library entries live in a drawing; no drawing lists none.
  const namedLibrary = status?.documentLabel && status?.loading !== true ? library : null;
  const named: PageSetupManagerItem[] = pageSetupLibraryRows(namedLibrary).map(row => ({
    key: `named:${row.name}`,
    kind: 'named',
    name: row.name,
    label: row.name,
    layoutId: null,
    current: false,
    supported: true,
    paper: null,
    entry: row.entry,
  }));
  return [...layouts, ...named];
}

/**
 * The full Manager projection for one drawing status, selected layout row id and
 * the drawing's named page-setup library.
 *
 * `library` is the answer of [`readPageSetupLibrary`] (`null` while it has not
 * been read or the carrier refused it) and `selectedSetupName` the named entry
 * the user picked. The layout rows keep their own selection: a layout row is
 * "the page setup this layout stores", a named row is "a page setup the drawing
 * keeps in its library", and the Manager shows both because they are different
 * things.
 */
export function pageSetupManagerModel(
  status: Partial<CadStatus> | null | undefined,
  selectedId: number | null = null,
  library: PageSetupLibrary | null = null,
  selectedSetupName: string | null = null,
): PageSetupManagerModel {
  const rows = pageSetupManagerRows(status);
  const fallbackId = initialPageSetupManagerSelection(status);
  const chosenId = selectedId !== null && rows.some(row => row.id === selectedId)
    ? selectedId
    : fallbackId;
  const selected = rows.find(row => row.id === chosenId) ?? null;
  const hasDocument = Boolean(status?.documentLabel) && status?.loading !== true;
  const managerLibrary = hasDocument ? library : null;
  const namedRows = pageSetupLibraryRows(managerLibrary);
  const namedSelected = pageSetupLibraryEntry(managerLibrary, selectedSetupName);
  const namedRow = namedSelected === null
    ? null
    : namedRows.find(row => row.name === namedSelected.name) ?? null;
  const items = pageSetupManagerItems(status, managerLibrary);
  const namedItem = namedSelected === null
    ? null
    : items.find(item => item.kind === 'named' && item.name === namedSelected.name) ?? null;
  const layoutItem = selected === null
    ? null
    : items.find(item => item.kind === 'layout' && item.layoutId === selected.id) ?? null;
  const selectedItem = namedItem ?? layoutItem;
  const currentLayout = pageSetupManagerCurrentLayout(status);
  const captureLayout = currentLayout.kind === 'paper' && currentLayout.name !== null
    ? currentLayout.name
    : selected?.name ?? rows[0]?.name ?? null;
  const hasSupportedLayout = rows.some(row => row.supported);
  const createEnabled = hasDocument && hasSupportedLayout
    && captureLayout !== null && library !== null;
  const importEnabled = hasDocument && library !== null;
  const layoutSetCurrent = pageSetupSetCurrentCommand(selected);
  /** The real write that applies a named page setup to the current layout. */
  const namedApplyCommand = namedSelected !== null
    && currentLayout.kind === 'paper'
    && currentLayout.name !== null
    ? pageSetupCommand(currentLayout.name, pageSetupLibraryDraft(namedSelected))
    : null;
  const setCurrent = namedSelected !== null
    ? {
        enabled: namedApplyCommand !== null,
        command: namedApplyCommand,
        pendingKey: namedApplyCommand === null
          ? (currentLayout.kind === 'paper' && currentLayout.name !== null
              ? 'page_setup_manager.pending.set_current'
              : 'page_setup_manager.pending.set_current_no_layout')
          : null,
      }
    : {
        enabled: selected !== null && layoutSetCurrent !== null,
        command: layoutSetCurrent,
        pendingKey: selected === null
          ? 'page_setup_manager.pending.no_selection'
          : layoutSetCurrent !== null
            ? null
            : selected.current
              ? 'page_setup_manager.pending.set_current_current'
              : 'page_setup_manager.pending.set_current',
      };
  const modifyEnabled = selectedItem !== null
    && selectedItem.kind === 'layout'
    && selectedItem.supported;
  return {
    currentLayout,
    currentPageSetup: pageSetupManagerCurrentSetup(status),
    rows,
    items,
    selectedItem,
    selected,
    captureLayout,
    details: selectedItem !== null && selectedItem.kind === 'named'
      ? pageSetupManagerDetails(null, selectedItem.entry)
      : pageSetupManagerDetails(selected),
    buttons: {
      setCurrent,
      // `New...` opens the New Page Setup dialog, then the Page Setup step
      // writes the values and captures them with `PAGESETUP SAVE <name> <layout>`.
      create: {
        enabled: createEnabled,
        command: null,
        pendingKey: createEnabled
          ? null
          : hasDocument && library === null
            ? 'page_setup_manager.named.unavailable'
            : 'page_setup_manager.pending.new',
      },
      modify: {
        enabled: modifyEnabled,
        command: null,
        pendingKey: modifyEnabled
          ? null
          : selectedItem === null
            ? 'page_setup_manager.pending.no_selection'
            : selectedItem.kind === 'named'
              ? 'page_setup_manager.pending.modify_named'
              : 'page_setup_manager.pending.modify',
      },
      importSetup: {
        enabled: importEnabled,
        command: null,
        pendingKey: importEnabled
          ? null
          : (hasDocument ? 'page_setup_manager.named.unavailable' : 'page_setup_manager.pending.import'),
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
    named: {
      available: managerLibrary !== null,
      pendingKey: managerLibrary === null ? 'page_setup_manager.named.unavailable' : null,
      rows: namedRows,
      selected: namedRow,
      emptyKey: 'page_setup_manager.named.empty',
      buttons: {
        // Both actions need a selected library entry: renaming or deleting is
        // always about **one** named page setup, never about the whole library.
        rename: {
          enabled: namedRow !== null,
          command: null,
          pendingKey: null,
        },
        delete: {
          enabled: namedRow !== null,
          command: null,
          pendingKey: null,
        },
      },
    },
  };
}

// ---------------------------------------------------------------------------
// The drawing's **named page-setup library** (`cad_page_setups` +
// `PAGESETUP SAVE|RENAME|DELETE`): host-owned, bounded (cap 32), persisted in
// the drawing (`.ymodel` `document.json` → `variables.page_setups`). This
// module reads the structured host answer and builds one `PAGESETUP …` line
// per edit so every write keeps the host's own `pagesetup.*` / `layout.*`
// reasons. Applying an entry stays the ordinary `PAGESETUP <layout> …` write.
// ---------------------------------------------------------------------------

/** The request-carrying host read for the named page-setup library. */
export const PAGE_SETUPS_COMMAND = 'cad_page_setups';

/** The typed command selector the library writers use (same as the record write). */
export const PAGESETUP_COMMAND = 'PAGESETUP';

/**
 * Tauri IPC arguments, the subset of `@tauri-apps/api`'s `InvokeArgs` this
 * module sends. Declared here so the typed `invoke` stays assignable.
 */
export type InvokeArgs = Record<string, unknown> | Uint8Array | number[] | ArrayBuffer;

/** The typed IPC call this module needs (`invoke` satisfies it). */
export type Invoke = (command: string, args?: InvokeArgs) => Promise<unknown>;

/** One stored named page setup as the host's answer describes it. */
export interface PageSetupLibraryEntry {
  /** Stored name (trimmed by the host; unique case-insensitively). */
  readonly name: string;
  /** Paper-size name exactly as stored (a printed name may contain spaces). */
  readonly paperName: string;
  readonly width: number;
  readonly height: number;
  readonly marginLeft: number;
  readonly marginBottom: number;
  readonly marginRight: number;
  readonly marginTop: number;
  /** One of the four quarter turns. */
  readonly rotation: number;
  readonly scaleNumerator: number;
  readonly scaleDenominator: number;
  /** `layout` | `extents` | `limits` | `view` | `window` | `display`. */
  readonly plotType: string;
  /** `mm` | `in` | `px`. */
  readonly paperUnits: string;
}

/** One normalised `cad_page_setups` answer. */
export interface PageSetupLibrary {
  readonly setups: readonly PageSetupLibraryEntry[];
  /** The host's cap (32 for the bounded library). */
  readonly cap: number;
  /**
   * The last cross-drawing import/list state, when the host has run one. The
   * host omits it on a fresh session, so this is optional and absent from the
   * legacy answer shape.
   */
  readonly import?: PageSetupImportState;
}

/** The cross-drawing `PSETUPIN LIST|FROM` state the Manager polls. */
export interface PageSetupImportState {
  readonly active: boolean;
  readonly revision: number;
  readonly sourcePath: string | null;
  readonly setups: readonly PageSetupLibraryEntry[];
  readonly error: string | null;
  readonly imported: readonly string[];
  readonly redefined: readonly string[];
  readonly applied: boolean;
}

const PLOT_TYPE_TOKENS: readonly string[] = Object.freeze([
  'layout', 'extents', 'limits', 'view', 'window', 'display',
]);
const PAPER_UNIT_TOKENS: readonly string[] = Object.freeze(['mm', 'in', 'px']);
const FINITE_POSITIVE = (value: unknown): value is number =>
  typeof value === 'number' && Number.isFinite(value) && value > 0;
const FINITE_NON_NEGATIVE = (value: unknown): value is number =>
  typeof value === 'number' && Number.isFinite(value) && value >= 0;

/**
 * Normalise one `cad_page_setups` answer.
 *
 * A row outside the contract is dropped rather than repaired: a missing name, a
 * non-positive dimension or scale component, a negative margin, an unknown
 * rotation, plot-area or paper-unit token all mean the host answered something
 * this build cannot render, and inventing a value would claim data the drawing
 * does not have.
 */
function parsePageSetupRows(rows: unknown): PageSetupLibraryEntry[] {
  const input = Array.isArray(rows) ? rows : [];
  const seen = new Set<string>();
  const setups: PageSetupLibraryEntry[] = [];
  for (const raw of input) {
    const row = raw as Partial<PageSetupLibraryEntry> | null | undefined;
    if (typeof row?.name !== 'string') continue;
    const name = row.name.trim();
    if (!name || seen.has(name.toLowerCase())) continue;
    if (typeof row.paperName !== 'string' || row.paperName.trim() === '') continue;
    if (!FINITE_POSITIVE(row.width) || !FINITE_POSITIVE(row.height)) continue;
    if (!FINITE_POSITIVE(row.scaleNumerator) || !FINITE_POSITIVE(row.scaleDenominator)) continue;
    if (
      !FINITE_NON_NEGATIVE(row.marginLeft) || !FINITE_NON_NEGATIVE(row.marginBottom)
      || !FINITE_NON_NEGATIVE(row.marginRight) || !FINITE_NON_NEGATIVE(row.marginTop)
    ) continue;
    if (typeof row.rotation !== 'number' || !PAGE_SETUP_ROTATIONS.includes(String(row.rotation))) continue;
    if (typeof row.plotType !== 'string' || !PLOT_TYPE_TOKENS.includes(row.plotType)) continue;
    if (typeof row.paperUnits !== 'string' || !PAPER_UNIT_TOKENS.includes(row.paperUnits)) continue;
    seen.add(name.toLowerCase());
    setups.push({
      name,
      paperName: row.paperName,
      width: row.width,
      height: row.height,
      marginLeft: row.marginLeft,
      marginBottom: row.marginBottom,
      marginRight: row.marginRight,
      marginTop: row.marginTop,
      rotation: row.rotation,
      scaleNumerator: row.scaleNumerator,
      scaleDenominator: row.scaleDenominator,
      plotType: row.plotType,
      paperUnits: row.paperUnits,
    });
  }
  return setups;
}

/** Normalise one wire import row/list without repairing malformed fields. */
export function parsePageSetupImportState(answer: unknown): PageSetupImportState | null {
  const source = answer as { import?: unknown } | null | undefined;
  const raw = source?.import as Record<string, unknown> | null | undefined;
  if (raw === null || typeof raw !== 'object') return null;
  if (typeof raw.active !== 'boolean' || typeof raw.applied !== 'boolean') return null;
  if (typeof raw.revision !== 'number' || !Number.isSafeInteger(raw.revision) || raw.revision < 0) return null;
  const names = (value: unknown): string[] =>
    Array.isArray(value)
      ? value.filter((item): item is string => typeof item === 'string' && item.trim().length > 0)
      : [];
  return {
    active: raw.active,
    revision: raw.revision,
    sourcePath: typeof raw.sourcePath === 'string' && raw.sourcePath.trim().length > 0 ? raw.sourcePath : null,
    setups: parsePageSetupRows(raw.setups),
    error: typeof raw.error === 'string' && raw.error.trim().length > 0 ? raw.error : null,
    imported: names(raw.imported),
    redefined: names(raw.redefined),
    applied: raw.applied,
  };
}

export function parsePageSetupLibrary(answer: unknown): PageSetupLibrary {
  const source = answer as { setups?: unknown; cap?: unknown; import?: unknown } | null | undefined;
  const setups = parsePageSetupRows(source?.setups);
  const rawCap = source?.cap;
  const cap = typeof rawCap === 'number' && Number.isSafeInteger(rawCap) && rawCap >= 0 ? rawCap : 0;
  const importState = parsePageSetupImportState(answer);
  return importState === null ? { setups, cap } : { setups, cap, import: importState };
}

/** Read `cad_page_setups`; a refusal is thrown with the host's verbatim reason. */
export async function readPageSetupLibrary(invoke: Invoke): Promise<PageSetupLibrary> {
  return parsePageSetupLibrary(await invoke(PAGE_SETUPS_COMMAND));
}

/**
 * One name token in the `PAGESETUP` grammar: the name, quoted when it contains
 * spaces, `null` when it cannot be represented (empty, a control character or a
 * double quote). Same convention as [`quotePageSetupName`].
 */
export function pageSetupLibraryNameToken(raw: unknown): string | null {
  const text = String(raw ?? '').trim();
  if (text.length === 0 || CONTROL.test(text) || text.includes('"')) return null;
  return /\s/.test(text) ? `"${text}"` : text;
}

/** `PAGESETUP SAVE <name> <layout>`: capture one layout's page setup under `name`. */
export function pageSetupSaveCommand(name: unknown, layout: unknown): string | null {
  const setupName = pageSetupLibraryNameToken(name);
  const layoutToken = pageSetupLibraryNameToken(layout);
  if (setupName === null || layoutToken === null) return null;
  return `${PAGESETUP_COMMAND} SAVE ${setupName} ${layoutToken}`;
}

/** `PAGESETUP RENAME <old> <new>`: rename one library entry in place. */
export function pageSetupRenameCommand(oldName: unknown, newName: unknown): string | null {
  const from = pageSetupLibraryNameToken(oldName);
  const to = pageSetupLibraryNameToken(newName);
  if (from === null || to === null || from === to) return null;
  return `${PAGESETUP_COMMAND} RENAME ${from} ${to}`;
}

/** `PAGESETUP DELETE <name>`: remove one library entry. */
export function pageSetupDeleteCommand(name: unknown): string | null {
  const token = pageSetupLibraryNameToken(name);
  return token === null ? null : `${PAGESETUP_COMMAND} DELETE ${token}`;
}

/** The one selector shared by the same-drawing copy and cross-drawing import. */
export const PSETUPIN_COMMAND = 'PSETUPIN';

/** `PSETUPIN LIST <path>`: ask the host to read a source `.ymodel` library. */
export function pageSetupImportListCommand(path: unknown): string | null {
  const token = pageSetupLibraryNameToken(path);
  return token === null ? null : `${PSETUPIN_COMMAND} LIST ${token}`;
}

/** Quote a setup name that would otherwise read as the trailing keyword. */
function pageSetupImportNameToken(raw: unknown): string | null {
  const token = pageSetupLibraryNameToken(raw);
  if (token === null) return null;
  return token.toUpperCase() === 'REDEFINE' ? `"${token}"` : token;
}

/**
 * `PSETUPIN FROM <path> <name>... [REDEFINE]`: import named page setups from
 * another `.ymodel`. `null` when the path/name cannot be represented, so a
 * malformed line is refused locally instead of sent.
 */
export function pageSetupImportCommand(
  path: unknown,
  names: readonly string[],
  redefine: boolean,
): string | null {
  const pathToken = pageSetupLibraryNameToken(path);
  if (pathToken === null || names.length === 0) return null;
  const tokens: string[] = [];
  for (const name of names) {
    const token = pageSetupImportNameToken(name);
    if (token === null) return null;
    tokens.push(token);
  }
  return `${PSETUPIN_COMMAND} FROM ${pathToken} ${tokens.join(' ')}${redefine ? ' REDEFINE' : ''}`;
}

/**
 * The selected source names that already exist in the drawing's library,
 * compared with the host's ASCII case-insensitive collision rule.
 */
export function pageSetupImportConflicts(
  source: readonly PageSetupLibraryEntry[],
  library: PageSetupLibrary | null | undefined,
): readonly string[] {
  if (!library) return [];
  const existing = new Set(library.setups.map(entry => entry.name.toLowerCase()));
  return source.filter(entry => existing.has(entry.name.toLowerCase())).map(entry => entry.name);
}

/**
 * The editable draft for one library entry.
 *
 * Applying an entry is the ordinary `PAGESETUP <layout> <paper> …` write, so the
 * entry's stored values become the draft exactly as they were captured.
 */
export function pageSetupLibraryDraft(entry: PageSetupLibraryEntry): PageSetupDraft {
  return {
    paperName: entry.paperName,
    width: formatPageSetupNumber(entry.width),
    height: formatPageSetupNumber(entry.height),
    scale: `${formatPageSetupNumber(entry.scaleNumerator)}:${formatPageSetupNumber(entry.scaleDenominator)}`,
    rotation: String(entry.rotation),
  };
}

/** One library row as the Manager and the Plot dropdown label it. */
export interface PageSetupLibraryRow {
  readonly name: string;
  /** `ISO A4 … (210 x 297 mm) 1:1 0°` — every value the entry really stores. */
  readonly label: string;
  readonly entry: PageSetupLibraryEntry;
}

/** The `Page setups:`-style label of one library entry. */
export function pageSetupLibraryLabel(entry: PageSetupLibraryEntry): string {
  const scale = `${formatPageSetupNumber(entry.scaleNumerator)}:${formatPageSetupNumber(entry.scaleDenominator)}`;
  const unit = entry.paperUnits === 'px' ? 'px' : entry.paperUnits;
  return `${entry.paperName} (${formatPageSetupNumber(entry.width)} x ${formatPageSetupNumber(entry.height)} ${unit}) ${scale} ${formatPageSetupNumber(entry.rotation)}°`;
}

/** The library rows, in the host's save order. */
export function pageSetupLibraryRows(
  library: PageSetupLibrary | null | undefined,
): readonly PageSetupLibraryRow[] {
  if (!library) return [];
  return library.setups.map(entry => ({
    name: entry.name,
    label: pageSetupLibraryLabel(entry),
    entry,
  }));
}

/** Resolve one library entry by name: exact first, then case-insensitively. */
export function pageSetupLibraryEntry(
  library: PageSetupLibrary | null | undefined,
  name: unknown,
): PageSetupLibraryEntry | null {
  if (!library) return null;
  const wanted = String(name ?? '').trim();
  if (!wanted) return null;
  const exact = library.setups.find(entry => entry.name === wanted);
  if (exact) return exact;
  const matches = library.setups.filter(entry => entry.name.toLowerCase() === wanted.toLowerCase());
  return matches.length === 1 ? matches[0] : null;
}

/** The Plot dialog's `Page setup` option list: `<None>` plus every entry. */
export function pageSetupOptions(
  library: PageSetupLibrary | null | undefined,
): readonly { readonly value: string; readonly labelKey: string | null; readonly label: string | null }[] {
  const rows = pageSetupLibraryRows(library);
  return [
    { value: '', labelKey: 'plot_dialog.value.page_setup_none', label: null },
    ...rows.map(row => ({ value: row.name, labelKey: null, label: row.name })),
  ];
}
