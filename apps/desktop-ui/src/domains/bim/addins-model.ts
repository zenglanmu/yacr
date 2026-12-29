// The BIM Add-ins tray's pure model.
//
// The panel lists the shell's own plugin registry snapshot: decoder plugins
// (`plugins`) first and bundled UI plugins (`uiPlugins`) after them, each group
// in the order the host answered. Nothing is sorted, de-duplicated or invented;
// an empty display name falls back to the id, while a blank version stays blank
// so the view can decide not to render it.
//
// Pure data + functions only (no React, no I/O), so the test suite can pin the
// merge order, the fallback and the state classification without a renderer.
import type {
  PluginRow,
  PluginRowStatus,
  PluginSource,
  PluginStatusFrame,
} from '../../plugins/types.ts';

/** The two registry groups the add-ins panel shows, decoders first. */
export type AddinKind = 'decoder' | 'ui';

/** The stable kind tokens, in display order. */
export const ADDIN_KINDS: readonly AddinKind[] = Object.freeze(['decoder', 'ui']);

/** One row of the add-ins panel, derived from one host plugin row. */
export interface AddinRow {
  /** Stable list key: `decoder:<id>` or `ui:<id>`. */
  readonly key: string;
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly kind: AddinKind;
  readonly enabled: boolean;
  readonly sessionActive: boolean;
  readonly status: PluginRowStatus;
  readonly source: PluginSource;
  readonly installedAt?: string;
}

/** The host's row mapped to one panel row; no field is coerced. */
function addinRowOf(plugin: PluginRow, kind: AddinKind): AddinRow {
  const row: {
    key: string;
    id: string;
    name: string;
    version: string;
    kind: AddinKind;
    enabled: boolean;
    sessionActive: boolean;
    status: PluginRowStatus;
    source: PluginSource;
    installedAt?: string;
  } = {
    key: `${kind}:${plugin.id}`,
    id: plugin.id,
    name: plugin.name === '' ? plugin.id : plugin.name,
    version: plugin.version,
    kind,
    enabled: plugin.enabled,
    sessionActive: plugin.sessionActive,
    status: plugin.status,
    source: plugin.source,
  };
  if (plugin.installedAt !== undefined) row.installedAt = plugin.installedAt;
  return row;
}

/**
 * The panel rows for one registry frame.
 *
 * Decoders keep `frame.plugins` order, UI plugins keep `frame.uiPlugins`
 * order and follow every decoder. A missing `uiPlugins` (older hosts) is the
 * same as an empty UI list; a `supported: false` frame is classified by
 * `addinListPhase`, never mistaken for an empty list.
 */
export function addinRows(frame: PluginStatusFrame): readonly AddinRow[] {
  const decoders = frame.plugins.map(plugin => addinRowOf(plugin, 'decoder'));
  const ui = (frame.uiPlugins ?? []).map(plugin => addinRowOf(plugin, 'ui'));
  return [...decoders, ...ui];
}

/** The display state of a registry frame: unsupported, empty or ready. */
export type AddinListPhase = 'unsupported' | 'empty' | 'ready';

/**
 * Which body the panel shows for a supportedness-checked frame.
 *
 * `supported: false` is an explicit "cannot read" state (with the host's own
 * carrier and diagnostics), distinct from a supported registry with zero rows.
 */
export function addinListPhase(frame: PluginStatusFrame): AddinListPhase {
  if (!frame.supported) return 'unsupported';
  return addinRows(frame).length === 0 ? 'empty' : 'ready';
}

/** The i18n key for one row's load state; only `ok` counts as loaded. */
export function addinStatusLabelKey(row: { readonly status: PluginRowStatus }): string {
  return row.status === 'ok' ? 'bim.addins.status.ok' : 'bim.addins.status.failed';
}

/** The i18n key for one row's kind. */
export function addinKindLabelKey(kind: AddinKind): string {
  return kind === 'decoder' ? 'bim.addins.kind.decoder' : 'bim.addins.kind.ui';
}

/** Counts derived from the same rows (pure, no host state). */
export interface AddinSummary {
  readonly total: number;
  readonly loaded: number;
  readonly unavailable: number;
  readonly decoders: number;
  readonly ui: number;
}

/** Count rows by state and group; `unavailable` counts every non-`ok` status. */
export function addinSummary(frame: PluginStatusFrame): AddinSummary {
  const rows = addinRows(frame);
  let loaded = 0;
  let unavailable = 0;
  let decoders = 0;
  let ui = 0;
  for (const row of rows) {
    if (row.status === 'ok') loaded += 1;
    else unavailable += 1;
    if (row.kind === 'decoder') decoders += 1;
    else ui += 1;
  }
  return { total: rows.length, loaded, unavailable, decoders, ui };
}
