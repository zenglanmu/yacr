// Page-setup name binding projection (pure data, no React/DOM).
//
// `cad_page_setups` carries the layout→named-setup bindings and the captured
// device/style names beside the library rows. This module normalises those
// optional fields, builds the official `*Layout (Name)*` label, finds the
// current layout's binding and builds the `PAGESETUP APPLY` / `PAGESETUP MODIFY`
// commands. Older hosts that omit `bindings` fall back to no binding: the label
// stays `*Layout*` and `Current page setup:` shows `<None>`.
import {
  PAGE_SETUPS_COMMAND,
  PAGESETUP_COMMAND,
  pageSetupFieldErrorKey,
  pageSetupLibraryNameToken,
  parsePageSetupLibrary,
} from './page-setup.ts';
import type {
  Invoke,
  PageSetupDraft,
  PageSetupLibrary,
  PageSetupManagerDetailRow,
  PageSetupManagerItem,
} from './page-setup.ts';
import type { CadStatus } from './cad-status-shape.ts';

/** One layout→named-page-setup binding stored on the layout's plot row. */
export interface PageSetupBinding {
  readonly layout: string;
  readonly pageSetup: string;
}

/** The captured read-only device/style names of one named page-setup row. */
export interface PageSetupNamedPlotNames {
  readonly name: string;
  readonly deviceName: string | null;
  readonly plotStyleSheet: string | null;
}

/** One `cad_page_setups` answer projected for the Manager. */
export interface PageSetupBindingState {
  readonly library: PageSetupLibrary;
  readonly bindings: readonly PageSetupBinding[];
  readonly namedPlotNames: readonly PageSetupNamedPlotNames[];
}

function cleanName(value: unknown): string | null {
  if (typeof value !== 'string') return null;
  const text = value.trim();
  return text.length > 0 ? text : null;
}

/**
 * Normalise the optional `bindings` array. A missing (older host) or malformed
 * field is an empty list, never an invented binding; duplicate layouts are
 * dropped rather than guessed.
 */
export function parsePageSetupBindings(answer: unknown): readonly PageSetupBinding[] {
  const source = answer as { bindings?: unknown } | null | undefined;
  if (source === null || source === undefined || !Array.isArray(source.bindings)) return [];
  const bindings: PageSetupBinding[] = [];
  const seen = new Set<string>();
  for (const raw of source.bindings) {
    const row = raw as { layout?: unknown; pageSetup?: unknown } | null | undefined;
    const layout = cleanName(row?.layout);
    const pageSetup = cleanName(row?.pageSetup);
    if (layout === null || pageSetup === null) continue;
    const key = layout.toLowerCase();
    if (seen.has(key)) continue;
    seen.add(key);
    bindings.push({ layout, pageSetup });
  }
  return bindings;
}

/**
 * Normalise the optional `deviceName`/`plotStyleSheet` fields of the rows the
 * library parser kept. Only rows that survived `parsePageSetupLibrary` are
 * reported, so a malformed row can never leak a name into the details.
 */
export function parsePageSetupNamedPlotNames(
  answer: unknown,
  library: PageSetupLibrary,
): readonly PageSetupNamedPlotNames[] {
  const source = answer as { setups?: unknown } | null | undefined;
  if (source === null || source === undefined || !Array.isArray(source.setups)) return [];
  const known = new Set(library.setups.map(entry => entry.name));
  const names: PageSetupNamedPlotNames[] = [];
  for (const raw of source.setups) {
    const row = raw as {
      name?: unknown;
      deviceName?: unknown;
      plotStyleSheet?: unknown;
    } | null | undefined;
    const name = cleanName(row?.name);
    if (name === null || !known.has(name)) continue;
    names.push({
      name,
      deviceName: cleanName(row?.deviceName),
      plotStyleSheet: cleanName(row?.plotStyleSheet),
    });
  }
  return names;
}

/** Normalise one `cad_page_setups` answer into the Manager's binding state. */
export function parsePageSetupBindingState(answer: unknown): PageSetupBindingState {
  const library = parsePageSetupLibrary(answer);
  return {
    library,
    bindings: parsePageSetupBindings(answer),
    namedPlotNames: parsePageSetupNamedPlotNames(answer, library),
  };
}

/** Read `cad_page_setups` with its optional binding/plot-name fields. */
export async function readPageSetupBindingState(invoke: Invoke): Promise<PageSetupBindingState> {
  return parsePageSetupBindingState(await invoke(PAGE_SETUPS_COMMAND));
}

/** The named page setup a layout is bound to, exact first then case-insensitively. */
export function pageSetupBindingForLayout(
  bindings: readonly PageSetupBinding[],
  layoutName: unknown,
): string | null {
  const wanted = cleanName(layoutName);
  if (wanted === null) return null;
  const exact = bindings.find(binding => binding.layout === wanted);
  if (exact) return exact.pageSetup;
  const matches = bindings.filter(binding => binding.layout.toLowerCase() === wanted.toLowerCase());
  return matches.length === 1 ? matches[0].pageSetup : null;
}

/**
 * The official layout-row label: `*Layout*` when unbound, and
 * `*Layout (Named Setup)*` when the layout is bound to a named page setup.
 */
export function pageSetupBindingLabel(
  layoutName: string,
  setupName: string | null | undefined,
): string {
  const name = typeof setupName === 'string' ? setupName.trim() : '';
  return name.length > 0 ? `*${layoutName} (${name})*` : `*${layoutName}*`;
}

/**
 * The `Current page setup:` name: the named setup bound to the active paper
 * layout, or `null` (`<None>`) when model space is active, no document is open,
 * the active layout is absent, or the host answered no binding.
 */
export function pageSetupBindingCurrentSetup(
  status: Partial<CadStatus> | null | undefined,
  bindings: readonly PageSetupBinding[],
): string | null {
  const active = status?.activeSpace;
  if (!status?.documentLabel || status?.loading === true || active?.kind !== 'paper') return null;
  const layouts = Array.isArray(status.layouts) ? status.layouts : [];
  const layout = layouts.find(row => row.id === active.id);
  if (!layout) return null;
  return pageSetupBindingForLayout(bindings, layout.name);
}

/**
 * Mark the Manager items with the drawing's bindings: layout labels get the
 * official `*Layout (Name)*` suffix and the named row bound to the current
 * layout is marked current.
 */
export function pageSetupBindingItems(
  items: readonly PageSetupManagerItem[],
  currentSetup: string | null,
  bindings: readonly PageSetupBinding[],
): readonly PageSetupManagerItem[] {
  const current = currentSetup?.toLowerCase() ?? null;
  return items.map(item => {
    if (item.kind === 'layout') {
      const bound = pageSetupBindingForLayout(bindings, item.name);
      return bound === null ? item : { ...item, label: pageSetupBindingLabel(item.name, bound) };
    }
    if (current !== null && item.name.toLowerCase() === current) {
      return { ...item, current: true };
    }
    return item;
  });
}

/** The captured plot names of one named library row, by name. */
export function pageSetupNamedPlotNames(
  names: readonly PageSetupNamedPlotNames[],
  name: unknown,
): PageSetupNamedPlotNames | null {
  const wanted = cleanName(name);
  if (wanted === null) return null;
  const exact = names.find(entry => entry.name === wanted);
  if (exact) return exact;
  const matches = names.filter(entry => entry.name.toLowerCase() === wanted.toLowerCase());
  return matches.length === 1 ? matches[0] : null;
}

/** Replace the details `Device name` placeholder with a captured real name. */
export function pageSetupDetailsWithNamedPlotNames(
  details: readonly PageSetupManagerDetailRow[],
  names: PageSetupNamedPlotNames | null,
): readonly PageSetupManagerDetailRow[] {
  if (names === null || names.deviceName === null) return details;
  const device = names.deviceName;
  return details.map(detail => detail.id === 'device_name'
    ? { ...detail, value: device, valueKey: null }
    : detail);
}

/** `PAGESETUP APPLY <name> <layout>`: apply a named setup and bind the layout. */
export function pageSetupApplyCommand(name: unknown, layout: unknown): string | null {
  const setupName = pageSetupLibraryNameToken(name);
  const layoutToken = pageSetupLibraryNameToken(layout);
  if (setupName === null || layoutToken === null) return null;
  return `${PAGESETUP_COMMAND} APPLY ${setupName} ${layoutToken}`;
}

/**
 * `PAGESETUP MODIFY <name> <paper> <width> <height> <num>:<den> <rotation>`:
 * update a named page setup row and propagate it to every bound layout.
 */
export function pageSetupModifyCommand(name: unknown, draft: PageSetupDraft): string | null {
  const setupName = pageSetupLibraryNameToken(name);
  if (setupName === null) return null;
  for (const field of ['paperName', 'width', 'height', 'scale', 'rotation'] as const) {
    if (pageSetupFieldErrorKey(field, draft[field]) !== null) return null;
  }
  const paper = pageSetupLibraryNameToken(draft.paperName);
  if (paper === null) return null;
  const width = draft.width.trim();
  const height = draft.height.trim();
  const [numerator, denominator] = draft.scale.split(':').map(part => part.trim());
  const rotation = draft.rotation.trim();
  return `${PAGESETUP_COMMAND} MODIFY ${setupName} ${paper} ${width} ${height} ${numerator}:${denominator} ${rotation}`;
}

/**
 * The `Set Current` command for a selected named entry: it applies the named
 * setup to the current paper layout (`PAGESETUP APPLY`), never a typed write.
 */
export function pageSetupNamedSetCurrentCommand(
  name: unknown,
  currentLayoutName: string | null,
): string | null {
  if (currentLayoutName === null) return null;
  return pageSetupApplyCommand(name, currentLayoutName);
}
