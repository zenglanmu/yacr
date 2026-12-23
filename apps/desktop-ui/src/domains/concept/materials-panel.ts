// Pure helpers and chrome-local preview state for the Materials tray panel.
//
// The document rows stay authoritative through `cad_materials`; this module only
// derives the visible palette (source filter, merged de-duplication, name order),
// the real `MATERIAL ... NEW|COPY` builders for the toolbar, and the CSS face
// colours for the preview cube. The thumbnail preview mode is chrome-local
// state remembered through `material-preview-storage.ts` (localStorage in this
// browser profile, never the document or a host write); nothing here writes
// the document.
import { materialEditCommands } from './materials.ts';
import type { DocumentMaterial, MaterialDraft } from './materials.ts';
import {
  MATERIAL_THUMBNAIL_DEFAULT_MODE,
  MATERIAL_THUMBNAIL_MODES,
  clearMaterialPreviewStorage,
  loadMaterialThumbnailMode,
  saveMaterialThumbnailMode,
} from './material-preview-storage.ts';
import type { MaterialThumbnailMode } from './material-preview-storage.ts';
import {
  builtinMaterialRows,
  duplicateMaterialName,
  materialCopyCommand,
  materialNewCommand,
  parseHexColor,
  sortMaterialRowsByName,
} from '../../cad/materials-browser.ts';

export { MATERIAL_THUMBNAIL_MODES };
export type { MaterialThumbnailMode };

/** The three real list sources the Select tab dropdown offers. */
export type MaterialPaletteSource = 'document' | 'builtin' | 'all';

export const MATERIAL_PALETTE_SOURCES: readonly MaterialPaletteSource[] = Object.freeze([
  'document',
  'builtin',
  'all',
]);

/** Where one visible tile's values came from. */
export type MaterialPanelOrigin = 'document' | 'builtin';

/** One visible material tile: document values win over a same-name built-in. */
export interface MaterialPanelEntry {
  readonly name: string;
  readonly color: string;
  readonly transparency: number;
  readonly texture: string | null;
  readonly origin: MaterialPanelOrigin;
}

/** The i18n key of one source dropdown option. */
export function materialSourceLabelKey(source: MaterialPaletteSource): string {
  return `concept.materials.panel.source.${source}`;
}

function nameKey(name: string): string {
  return name.trim().toLowerCase();
}

/**
 * The visible palette for one source.
 *
 * `document` is the host read sorted by name; `builtin` is the frozen palette in
 * its own order; `all` keeps the sorted document rows first and appends only the
 * built-in names the document does not already define. The comparison is
 * case-insensitive so a document row named `red` does not show a second `Red`
 * tile beside it.
 */
export function materialPanelEntries(
  documentMaterials: readonly DocumentMaterial[],
  source: MaterialPaletteSource,
): readonly MaterialPanelEntry[] {
  const documentRows: readonly MaterialPanelEntry[] = sortMaterialRowsByName(documentMaterials, 'asc')
    .map(material => ({
      name: material.name,
      color: material.color,
      transparency: material.transparency,
      texture: material.texture,
      origin: 'document' as const,
    }));
  const builtinRows: readonly MaterialPanelEntry[] = builtinMaterialRows().map(material => ({
    name: material.name,
    color: material.color,
    transparency: material.transparency,
    texture: null,
    origin: 'builtin' as const,
  }));
  if (source === 'document') return documentRows;
  if (source === 'builtin') return builtinRows;
  const seen = new Set(documentRows.map(entry => nameKey(entry.name)));
  return [
    ...documentRows,
    ...builtinRows.filter(entry => !seen.has(nameKey(entry.name))),
  ];
}

/**
 * Whether one material name matches the local search query.
 *
 * The query is trimmed and compared case-insensitively against the real
 * material name; a blank query matches every name. Colour, transparency and
 * texture keys are never searched.
 */
export function materialNameMatches(name: string, query: string): boolean {
  const needle = query.trim().toLowerCase();
  return needle === '' || name.toLowerCase().includes(needle);
}

/**
 * The tiles the Select grid paints for one query.
 *
 * A blank query returns the same entries in the same order. Otherwise only the
 * rows whose real name contains the trimmed, case-insensitive query remain.
 * The filter only changes what the tile grid draws: the selected entry, the
 * Edit draft and every command keep reading the full entry list.
 */
export function filteredMaterialEntries(
  entries: readonly MaterialPanelEntry[],
  query: string,
): readonly MaterialPanelEntry[] {
  const needle = query.trim().toLowerCase();
  if (needle === '') return entries;
  return entries.filter(entry => entry.name.toLowerCase().includes(needle));
}

/** The thumbnail grid's default column count (5 in `concept-materials.css`). */
export const MATERIAL_GRID_COLUMNS = 5;

/** The keys the material tile grid handles itself (Enter/Space stay native). */
export type MaterialGridKey = 'ArrowLeft' | 'ArrowRight' | 'ArrowUp' | 'ArrowDown' | 'Home' | 'End';

/** Whether `key` is one the material tile grid moves focus for. */
export function isMaterialGridKey(key: string): key is MaterialGridKey {
  return key === 'ArrowLeft' || key === 'ArrowRight' || key === 'ArrowUp' || key === 'ArrowDown'
    || key === 'Home' || key === 'End';
}

/** How many columns a computed `grid-template-columns` value really draws. */
export function materialGridColumnCount(template: string | null | undefined): number {
  if (typeof template !== 'string') return 0;
  const trimmed = template.trim();
  if (trimmed === '' || trimmed === 'none') return 0;
  const repeat = /^repeat\(\s*(\d+)\s*,/.exec(trimmed);
  if (repeat !== null) {
    const count = Number(repeat[1]);
    return Number.isSafeInteger(count) && count > 0 ? count : 0;
  }
  const tracks = trimmed.split(/\s+/).filter(track => track.length > 0);
  return tracks.length;
}

/**
 * The tile index to focus for one key press, or `-1` when the grid is empty.
 *
 * `from` is the focused tile index; an out-of-range value starts from the
 * first tile. Movement is geometric in the real column count: Left/Right stay
 * inside the current row, Up/Down stay inside the grid, and a move off an edge
 * clamps to the current tile instead of wrapping (a partial last row never
 * targets a tile that does not exist). Home/End jump to the first/last tile.
 * `columns` falls back to [`MATERIAL_GRID_COLUMNS`] when it is not positive.
 */
export function materialGridFocus(
  from: number,
  key: MaterialGridKey,
  count: number,
  columns: number = MATERIAL_GRID_COLUMNS,
): number {
  const total = Number.isSafeInteger(count) && count > 0 ? count : 0;
  if (total === 0) return -1;
  const width = Number.isSafeInteger(columns) && columns > 0 ? columns : MATERIAL_GRID_COLUMNS;
  const start = Number.isSafeInteger(from) && from >= 0 && from < total ? from : 0;
  if (key === 'Home') return 0;
  if (key === 'End') return total - 1;
  const column = start % width;
  if (key === 'ArrowLeft') return column > 0 ? start - 1 : start;
  if (key === 'ArrowRight') return column < width - 1 && start + 1 < total ? start + 1 : start;
  if (key === 'ArrowUp') return start - width >= 0 ? start - width : start;
  return start + width < total ? start + width : start;
}

/** The default colour of a material the toolbar's New action creates. */
export const NEW_MATERIAL_COLOR = '#d9d9d9';
export const NEW_MATERIAL_BASE_NAME = 'Material';

/** `<base>`, `<base> 2`, `<base> 3`, ... avoiding every existing name. */
export function uniqueNewMaterialName(
  existingNames: readonly string[],
  base: string = NEW_MATERIAL_BASE_NAME,
): string {
  const clean = [...base].slice(0, 64).join('') || NEW_MATERIAL_BASE_NAME;
  const taken = new Set(existingNames.map(nameKey));
  if (!taken.has(nameKey(clean))) return clean;
  let index = 2;
  while (taken.has(nameKey(`${clean} ${index}`))) index += 1;
  return `${clean} ${index}`;
}

/** The real `MATERIAL "<unique>" NEW ...` line for the toolbar's add action. */
export function materialPanelNewCommand(existingNames: readonly string[]): string | null {
  return materialNewCommand({
    name: uniqueNewMaterialName(existingNames),
    color: NEW_MATERIAL_COLOR,
    transparency: 0,
  });
}

/** The real `MATERIAL "<source>" COPY "<unique>"` line for the Copy action. */
export function materialPanelCopyCommand(
  source: string | null,
  existingNames: readonly string[],
): string | null {
  if (typeof source !== 'string' || source.trim() === '') return null;
  return materialCopyCommand(source, duplicateMaterialName(source, existingNames));
}

/** The CSS face colours of one preview cube, derived from the stored sRGB bytes. */
export interface MaterialCubeFaces {
  readonly top: string;
  readonly left: string;
  readonly right: string;
  /** Transparency clamped to 0..1, then `1 - transparency`. */
  readonly opacity: number;
  /** True when the row has a real canonical texture key; no bitmap is invented. */
  readonly textured: boolean;
}

function mixChannel(channel: number, target: number, amount: number): number {
  return Math.round(channel + (target - channel) * amount);
}

function hexOf(channels: readonly number[]): string {
  return `#${channels.map(channel => channel.toString(16).padStart(2, '0')).join('')}`;
}

/**
 * The three cube faces for a material's real colour.
 *
 * The top face is lightened toward white, the left face keeps the stored tone,
 * and the right face is darkened: all three are pure functions of the sRGB
 * bytes, so the preview never shows a colour the row does not carry. An
 * unreadable colour falls back to the neutral UI default rather than guessing.
 * Transparency is clamped to 0..1 for drawing; stored document rows are
 * already validated by the `cad_materials` reader.
 */
export function materialCubeFaces(
  material: Pick<MaterialPanelEntry, 'color' | 'transparency' | 'texture'>,
): MaterialCubeFaces {
  const parsed = parseHexColor(material.color);
  const channels = parsed === null
    ? [232, 232, 232]
    : [parsed.r, parsed.g, parsed.b];
  const transparency = typeof material.transparency === 'number'
    && Number.isFinite(material.transparency)
    ? Math.min(1, Math.max(0, material.transparency))
    : 0;
  return {
    top: hexOf(channels.map(channel => mixChannel(channel, 255, 0.38))),
    left: hexOf(channels.map(channel => mixChannel(channel, 0, 0.10))),
    right: hexOf(channels.map(channel => mixChannel(channel, 0, 0.34))),
    opacity: 1 - transparency,
    textured: material.texture !== null,
  };
}

/**
 * Whether a draft has the canonical texture key form the `MATERIAL ... TEXTURE`
 * command accepts. The document texture library owns the actual key list; this
 * only rejects values the command grammar could never accept.
 */
export function materialTextureKeyValid(value: string | null): boolean {
  return value !== null && /^[0-9a-f]{32}\.(png|jpg)$/.test(value);
}

/** The opacity percent the Edit tab shows; 100 is opaque, 0 is transparent. */
export function materialOpacityPercent(transparency: number): number {
  const clamped = Number.isFinite(transparency)
    ? Math.min(1, Math.max(0, transparency))
    : 0;
  return Math.round((1 - clamped) * 100);
}

/** A 0..1 transparency for an Edit-tab opacity percent, rounded to two decimals. */
export function materialTransparencyFromOpacity(percent: number): number {
  const clamped = Number.isFinite(percent)
    ? Math.min(100, Math.max(0, percent))
    : 100;
  return Math.round(100 - clamped) / 100;
}

/** True only when the draft is valid and really differs from the current row. */
export function materialEditHasChanges(
  current: MaterialDraft,
  draft: MaterialDraft,
): boolean {
  const commands = materialEditCommands(current, draft);
  return commands !== null && commands.length > 0;
}

/**
 * The official Edit-tab fields that have no document value behind them. They
 * render as disabled controls, never as fabricated sliders or numbers.
 */
export type MaterialUnavailableField =
  | 'image_size'
  | 'colorize'
  | 'reset_color'
  | 'section_fill'
  | 'metalness'
  | 'roughness'
  | 'invert'
  | 'normal'
  | 'ambient_occlusion';

export const MATERIAL_UNAVAILABLE_FIELDS: readonly MaterialUnavailableField[] = Object.freeze([
  'image_size',
  'colorize',
  'reset_color',
  'section_fill',
  'metalness',
  'roughness',
  'invert',
  'normal',
  'ambient_occlusion',
]);

/** The i18n key of one official-but-unavailable Edit field label. */
export function materialUnavailableLabelKey(field: MaterialUnavailableField): string {
  return `concept.materials.edit_unavailable.${field}`;
}

/** The shape a tile actually draws in the given mode. */
export function materialThumbnailShape(
  mode: MaterialThumbnailMode,
  material: Pick<MaterialPanelEntry, 'texture'>,
): 'cube' | 'flat' {
  if (mode === 'cube') return 'cube';
  if (mode === 'flat') return 'flat';
  // Auto uses the cube only when the row really has a texture; a flat colour
  // stays a flat tile instead of pretending to be a textured cube.
  return material.texture === null ? 'flat' : 'cube';
}

/** The i18n key of one thumbnail preview mode. */
export function materialThumbnailModeLabelKey(mode: MaterialThumbnailMode): string {
  return `concept.materials.panel.mode.${mode}`;
}

// Chrome-local preview state. The chosen mode is remembered per browser profile
// through `material-preview-storage.ts` (localStorage), never written to the
// document or a host table. Storage that is unavailable or throws degrades to
// in-memory state silently; there is no cross-tab synchronization.
let thumbnailMode: MaterialThumbnailMode | null = null;
const modeListeners = new Set<() => void>();

function ensureThumbnailModeLoaded(): MaterialThumbnailMode {
  if (thumbnailMode === null) thumbnailMode = loadMaterialThumbnailMode();
  return thumbnailMode;
}

export function materialThumbnailModeSnapshot(): MaterialThumbnailMode {
  return ensureThumbnailModeLoaded();
}

export function setMaterialThumbnailMode(next: MaterialThumbnailMode): void {
  const current = ensureThumbnailModeLoaded();
  if (!MATERIAL_THUMBNAIL_MODES.includes(next) || next === current) return;
  thumbnailMode = next;
  saveMaterialThumbnailMode(next);
  for (const listener of [...modeListeners]) listener();
}

export function subscribeMaterialThumbnailMode(listener: () => void): () => void {
  ensureThumbnailModeLoaded();
  modeListeners.add(listener);
  return () => { modeListeners.delete(listener); };
}

/**
 * Reset the remembered mode to the default Cube and forget the stored choice,
 * so a reload starts at Cube too.
 */
export function resetMaterialThumbnailMode(): void {
  const current = ensureThumbnailModeLoaded();
  clearMaterialPreviewStorage();
  if (current === MATERIAL_THUMBNAIL_DEFAULT_MODE) return;
  thumbnailMode = MATERIAL_THUMBNAIL_DEFAULT_MODE;
  for (const listener of [...modeListeners]) listener();
}

/**
 * Test hook: re-read the stored choice as a fresh launch would and notify only
 * when the value really changed.
 */
export function reloadMaterialThumbnailModeFromStorage(): MaterialThumbnailMode {
  const previous = ensureThumbnailModeLoaded();
  const next = loadMaterialThumbnailMode();
  if (next !== previous) {
    thumbnailMode = next;
    for (const listener of [...modeListeners]) listener();
  }
  return next;
}
