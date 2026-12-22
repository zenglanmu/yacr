// Materials Browser / Materials Editor shared model (document material subset).
//
// The authority for document materials is the host's `cad_materials` read; the
// built-in palette is the frozen constant from `domains/concept/materials.ts`.
// This module holds the pure parts: the All/Applied/Selected/Unused filter, the
// conservative Selected-object matching, the typed `MATERIAL ... NEW|COPY`
// builders and the `cad_textures` read. No component, no React and no IPC write
// lives here.
import type { CadStatus } from './cad-status.ts';
import type { Invoke } from '../host/invoke.ts';
import { BUILTIN_MATERIALS } from '../domains/concept/materials.ts';
import type { DocumentMaterial, MaterialDraft } from '../domains/concept/materials.ts';

/** The four official Document Materials filters (the P0 subset). */
export type MaterialBrowserFilter = 'all' | 'applied' | 'selected' | 'unused';

/** The built-in palette row shape (the "library subset" of this build). */
export interface BuiltinMaterialRow {
  readonly name: string;
  readonly color: string;
  readonly transparency: number;
}

/** The built-in palette as rows with a concrete transparency. */
export function builtinMaterialRows(): readonly BuiltinMaterialRow[] {
  return BUILTIN_MATERIALS.map(material => ({
    name: material.name,
    color: material.color,
    transparency: material.transparency ?? 0,
  }));
}

/**
 * The only grouping the built-in palette data actually carries: transparency.
 * Every opaque entry is `opaque`; an entry with a non-zero transparency is
 * `transparent` (`Glass` is the one such palette entry today). This is derived
 * from the frozen palette rows, never a hand-written category list.
 */
export type BuiltinMaterialCategoryId = 'opaque' | 'transparent';

/** `'all'` plus the derived built-in categories. */
export type BuiltinCategoryFilter = 'all' | BuiltinMaterialCategoryId;

export interface BuiltinMaterialCategory {
  readonly id: BuiltinMaterialCategoryId;
  /** The i18n key of the category name. */
  readonly labelKey: string;
  readonly rows: readonly BuiltinMaterialRow[];
}

/** The derived category of one built-in palette row. */
export function builtinMaterialCategoryId(
  material: Pick<BuiltinMaterialRow, 'transparency'>,
): BuiltinMaterialCategoryId {
  return material.transparency > 0 ? 'transparent' : 'opaque';
}

/** The built-in palette's real categories, in a stable display order. */
export function builtinMaterialCategories(
  rows: readonly BuiltinMaterialRow[] = builtinMaterialRows(),
): readonly BuiltinMaterialCategory[] {
  const order: readonly BuiltinMaterialCategoryId[] = ['opaque', 'transparent'];
  return order.map(id => ({
    id,
    labelKey: `materials.browser.category.${id}`,
    rows: rows.filter(row => builtinMaterialCategoryId(row) === id),
  }));
}

/** Filter the built-in palette by one derived category (`'all'` keeps all). */
export function filterBuiltinMaterialRows(
  rows: readonly BuiltinMaterialRow[],
  category: BuiltinCategoryFilter,
): readonly BuiltinMaterialRow[] {
  if (category === 'all') return rows;
  return rows.filter(row => builtinMaterialCategoryId(row) === category);
}

/** The name sort direction of the document material list. */
export type MaterialSortDirection = 'asc' | 'desc';

/** Case-insensitive name order; equal names keep their source order. */
export function sortMaterialRowsByName<T extends { readonly name: string }>(
  rows: readonly T[],
  direction: MaterialSortDirection,
): readonly T[] {
  const sign = direction === 'desc' ? -1 : 1;
  return rows
    .map((row, index) => ({ row, index }))
    .sort((left, right) => {
      const a = left.row.name.toLowerCase();
      const b = right.row.name.toLowerCase();
      if (a < b) return -sign;
      if (a > b) return sign;
      return left.index - right.index;
    })
    .map(item => item.row);
}

/** The document material's derived type: flat colour or a document texture. */
export function documentMaterialTypeKey(
  material: Pick<DocumentMaterial, 'texture'>,
): string {
  return material.texture === null ? 'materials.browser.type.flat' : 'materials.browser.type.textured';
}

/** One CSS-ready sphere fill derived from the real sRGB colour + transparency. */
export interface MaterialSphereStyle {
  readonly backgroundImage: string;
  readonly backgroundColor: string;
  readonly opacity: number;
}

function mixChannel(channel: number, target: number, amount: number): number {
  return Math.round(channel + (target - channel) * amount);
}

function rgbString(channels: readonly number[]): string {
  return `rgb(${channels[0]}, ${channels[1]}, ${channels[2]})`;
}

/**
 * A CSS radial-gradient sphere for a material's real colour and transparency.
 *
 * The highlight and shade stops are derived from the stored sRGB bytes; no
 * bitmap, external image or invented texture is involved. Transparency maps to
 * the sphere's alpha, and an unreadable colour falls back to the neutral editor
 * default instead of drawing an arbitrary colour.
 */
export function materialSphereStyle(color: unknown, transparency: unknown): MaterialSphereStyle {
  const parsed = parseHexColor(color);
  const channels = parsed === null ? [236, 240, 241] : [parsed.r, parsed.g, parsed.b];
  const light = channels.map(channel => mixChannel(channel, 255, 0.62));
  const deep = channels.map(channel => mixChannel(channel, 0, 0.42));
  const alpha = typeof transparency === 'number' && Number.isFinite(transparency)
    ? Math.min(1, Math.max(0, 1 - transparency))
    : 1;
  return {
    backgroundImage: `radial-gradient(circle at 32% 27%, ${rgbString(light)} 0%, ${rgbString(channels)} 46%, ${rgbString(deep)} 100%)`,
    backgroundColor: rgbString(channels),
    opacity: alpha,
  };
}

/**
 * What `cad_status.selection` lets the Selected filter prove.
 *
 * The selection block carries property rows, not a list of entity ids: a single
 * selected whole object reports `id` (and `sub_element` for a mesh face, or
 * `instance` for a block member). Anything else is not enough evidence to match
 * a material row, so the filter is disabled with a named reason instead of
 * guessing.
 */
export interface MaterialsSelectionContext {
  readonly entityId: number | null;
  readonly face: string | null;
  /** An i18n key explaining why Selected cannot be evaluated, or `null`. */
  readonly unavailableKey: string | null;
}

interface SelectionRowLike {
  readonly key?: unknown;
  readonly value?: unknown;
}

function selectionRow(rows: readonly SelectionRowLike[], key: string): SelectionRowLike | null {
  return rows.find(row => row && row.key === key) ?? null;
}

/** Resolve the Selected filter context from the live status. */
export function materialsSelectionContext(
  status: Partial<CadStatus> | null | undefined,
): MaterialsSelectionContext {
  const selection = status?.selection;
  const unavailable = (key: string): MaterialsSelectionContext => ({
    entityId: null,
    face: null,
    unavailableKey: key,
  });
  if (!selection || selection.empty === true || selection.count === 0) {
    return unavailable('materials.filter.selected_none');
  }
  if (selection.count !== 1) return unavailable('materials.filter.selected_multi');
  const rows = Array.isArray(selection.rows) ? selection.rows as readonly SelectionRowLike[] : [];
  const idRow = selectionRow(rows, 'id');
  const rawId = idRow !== null && idRow.value !== null && idRow.value !== undefined
    ? Number(idRow.value)
    : Number.NaN;
  if (!Number.isSafeInteger(rawId) || rawId < 0) return unavailable('materials.filter.selected_unknown');
  // A block member is not a paintable top-level object (PAINT refuses it), so it
  // cannot match a document material row's entity id.
  if (selectionRow(rows, 'instance') !== null) return unavailable('materials.filter.selected_unknown');
  const subRow = selectionRow(rows, 'sub_element');
  const face = subRow !== null && typeof subRow.value === 'string' && subRow.value !== ''
    ? subRow.value
    : null;
  return { entityId: rawId, face, unavailableKey: null };
}

/**
 * Filter document materials by the active Browser filter.
 *
 * Applied = at least one entity or face paint; Unused = neither. Selected uses
 * the conservative single-object context above: a face selection uses the
 * material painted on that exact face, and when that face has no face paint it
 * falls back to the object's whole-entity paint (paints on other faces of the
 * same object do not apply). A whole-entity selection matches materials painted
 * on the entity or on any of its faces.
 */
export function filterDocumentMaterials(
  materials: readonly DocumentMaterial[],
  filter: MaterialBrowserFilter,
  selection: MaterialsSelectionContext,
): readonly DocumentMaterial[] {
  if (filter === 'all') return materials;
  if (filter === 'applied') {
    return materials.filter(material => material.entities.length > 0 || material.faces.length > 0);
  }
  if (filter === 'unused') {
    return materials.filter(material => material.entities.length === 0 && material.faces.length === 0);
  }
  if (selection.unavailableKey !== null || selection.entityId === null) return [];
  const entity = selection.entityId;
  if (selection.face !== null) {
    const face = selection.face;
    const onFace = materials.filter(material =>
      material.faces.some(faceRow => faceRow.entity === entity && faceRow.face === face));
    if (onFace.length > 0) return onFace;
    // No face paint on the selected face: the entity's own paint is what the
    // face renders; a paint stored on a different face is unrelated to it.
    return materials.filter(material => material.entities.includes(entity));
  }
  return materials.filter(material =>
    material.entities.includes(entity) || material.faces.some(faceRow => faceRow.entity === entity));
}

/**
 * Case-insensitive search over any material row list. The name is always
 * searched; an optional `keywords` callback adds the row's other real text
 * (derived type / category labels) so the search covers names and categories.
 */
export function searchMaterialRows<T extends { readonly name: string }>(
  rows: readonly T[],
  query: unknown,
  keywords?: (row: T) => readonly string[],
): readonly T[] {
  const needle = typeof query === 'string' ? query.trim().toLowerCase() : '';
  if (needle === '') return rows;
  return rows.filter(row => {
    if (row.name.toLowerCase().includes(needle)) return true;
    if (keywords === undefined) return false;
    return keywords(row).some(term => term.toLowerCase().includes(needle));
  });
}

const CONTROL = /[\u0000-\u001f\u007f]/;
/** Longest accepted material name, mirroring `MAX_MATERIAL_NAME_CHARS`. */
export const MAX_MATERIAL_NAME_CHARS = 64;

/**
 * One quoted material token for the typed grammar, or `null` when the name
 * cannot be spelled there (empty, double quote, control character or too long).
 * Mirrors the host grammar's name rule; the host stays the final authority.
 */
export function materialToken(rawName: unknown): string | null {
  const name = typeof rawName === 'string' ? rawName.trim() : '';
  if (name === '' || name.includes('"') || CONTROL.test(name)) return null;
  if ([...name].length > MAX_MATERIAL_NAME_CHARS) return null;
  return `"${name}"`;
}

/**
 * The local validation key for a material name, or `null` when the typed
 * grammar can carry it. `existingNames` are the document names the new name
 * must not duplicate; `keepName` is the row being edited (never conflicts with
 * itself).
 */
export function materialNameErrorKey(
  rawName: unknown,
  existingNames: readonly string[] = [],
  keepName: string | null = null,
): string | null {
  const name = typeof rawName === 'string' ? rawName.trim() : '';
  if (name === '') return 'materials.error.name_required';
  if (name.includes('"')) return 'materials.error.name_quote';
  if (CONTROL.test(name)) return 'materials.error.name_invalid';
  if ([...name].length > MAX_MATERIAL_NAME_CHARS) return 'materials.error.name_too_long';
  const key = name.toLowerCase();
  if (existingNames.some(existing =>
    existing.trim().toLowerCase() === key && existing !== keepName)) {
    return 'materials.error.name_duplicate';
  }
  return null;
}

/** Parse `#rrggbb` into channel bytes plus the lower-case hex form. */
export function parseHexColor(
  value: unknown,
): { readonly r: number; readonly g: number; readonly b: number; readonly hex: string } | null {
  if (typeof value !== 'string' || !/^#[0-9a-fA-F]{6}$/.test(value)) return null;
  const hex = value.toLowerCase();
  return {
    r: Number.parseInt(hex.slice(1, 3), 16),
    g: Number.parseInt(hex.slice(3, 5), 16),
    b: Number.parseInt(hex.slice(5, 7), 16),
    hex,
  };
}

/** Whether a transparency number is finite and inside `0..=1`. */
export function validTransparency(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value) && value >= 0 && value <= 1;
}

/**
 * `MATERIAL "<name>" NEW <r> <g> <b> [<transparency>]`, or `null` when the
 * draft cannot be spelled. The optional transparency is omitted when 0 (the
 * host default), so a plain opaque material stays one short line.
 */
export function materialNewCommand(
  draft: Pick<MaterialDraft, 'name' | 'color' | 'transparency'>,
): string | null {
  const token = materialToken(draft.name);
  const color = parseHexColor(draft.color);
  if (token === null || color === null || !validTransparency(draft.transparency)) return null;
  const suffix = draft.transparency === 0 ? '' : ` ${draft.transparency}`;
  return `MATERIAL ${token} NEW ${color.r} ${color.g} ${color.b}${suffix}`;
}

/**
 * `MATERIAL "<source>" COPY "<target>"`, or `null` when either name cannot be
 * spelled. The source-first order mirrors `RENAME <old> <new>`; the host
 * accepts a document row or a built-in palette entry as the source.
 */
export function materialCopyCommand(source: unknown, target: unknown): string | null {
  const sourceToken = materialToken(source);
  const targetToken = materialToken(target);
  if (sourceToken === null || targetToken === null) return null;
  return `MATERIAL ${sourceToken} COPY ${targetToken}`;
}

function clampMaterialName(base: string, suffix: string): string {
  const room = Math.max(0, MAX_MATERIAL_NAME_CHARS - [...suffix].length);
  return `${[...base].slice(0, room).join('')}${suffix}`;
}

/**
 * A unique default name for Duplicate: `<source> Copy`, then ` Copy 2`, ...,
 * clamped to the host name limit and never colliding (case-insensitively) with
 * an existing document material.
 */
export function duplicateMaterialName(source: unknown, existingNames: readonly string[]): string {
  const raw = typeof source === 'string' ? source.trim() : '';
  const clean = [...raw.replace(/["\u0000-\u001f\u007f]/g, '')].slice(0, MAX_MATERIAL_NAME_CHARS).join('');
  const base = clean === '' ? 'Material' : clean;
  const taken = new Set(existingNames.map(name => name.trim().toLowerCase()));
  let candidate = clampMaterialName(base, ' Copy');
  let index = 2;
  while (taken.has(candidate.toLowerCase())) {
    candidate = clampMaterialName(base, ` Copy ${index}`);
    index += 1;
  }
  return candidate;
}

/** Whether a fresh `cad_materials` row carries exactly the draft values. */
export function materialMatchesDraft(
  row: DocumentMaterial,
  draft: Pick<MaterialDraft, 'name' | 'color' | 'transparency' | 'texture'>,
): boolean {
  if (row.name !== draft.name.trim()) return false;
  const color = parseHexColor(draft.color);
  if (color === null || row.color.toLowerCase() !== color.hex) return false;
  if (!validTransparency(draft.transparency)) return false;
  if (Math.abs(row.transparency - draft.transparency) > 1e-9) return false;
  const texture = draft.texture === undefined || draft.texture === '' ? null : draft.texture;
  return row.texture === texture;
}

/** The `cad_textures` read command. */
export const TEXTURES_COMMAND = 'cad_textures';

const TEXTURE_KEY = /^[0-9a-f]{32}\.(png|jpg)$/;

/** One document texture row. */
export interface DocumentTexture {
  readonly key: string;
  /** Stored byte length (from the host; never decoded here). */
  readonly bytes: number;
}

/** One normalised `cad_textures` answer. */
export interface TexturesAnswer {
  readonly textures: readonly DocumentTexture[];
  readonly total: number;
  readonly truncated: boolean;
}

function recordOf(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

/** Normalise one `cad_textures` answer; a malformed row is dropped. */
export function parseTexturesAnswer(answer: unknown): TexturesAnswer {
  const source = recordOf(answer);
  const rawRows: unknown[] = Array.isArray(source?.textures) ? source.textures : [];
  const textures: DocumentTexture[] = [];
  const seen = new Set<string>();
  for (const raw of rawRows) {
    const fields = recordOf(raw);
    if (!fields) continue;
    const key = typeof fields.key === 'string' && TEXTURE_KEY.test(fields.key) ? fields.key : null;
    const bytes = typeof fields.bytes === 'number' && Number.isSafeInteger(fields.bytes)
      && fields.bytes >= 0
      ? fields.bytes
      : null;
    if (key === null || bytes === null || seen.has(key)) continue;
    seen.add(key);
    textures.push({ key, bytes });
  }
  const reported = source?.total;
  return {
    textures,
    total: typeof reported === 'number' && Number.isSafeInteger(reported) && reported >= 0
      ? reported
      : textures.length,
    truncated: source?.truncated === true,
  };
}

/** The document texture-library read. */
export async function readTextures(invoke: Invoke): Promise<TexturesAnswer> {
  return parseTexturesAnswer(await invoke(TEXTURES_COMMAND));
}
