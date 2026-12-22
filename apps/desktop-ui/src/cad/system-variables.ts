// System Variables dialog model (pure data, no React/DOM).
//
// AutoCAD's SYSVDLG opens the System Variables dialog. This build projects the
// closed `MODELLED_SYSTEM_VARIABLES` set from `cad_status.systemVariables[]`
// (live value + kind, or an explicit absent reason) and edits it through the
// existing `SYSVDLG <name> <value>` command. Watching toggles the session-only
// `SYSVARMONITOR ADD|REMOVE <name>` set. Drawing-saved variables persist with
// the drawing (`.ymodel` document header `variables`); the registry-reference
// and not-saved variables stay session-scoped. Variables outside the modelled
// set, `.svf` files and file save/restore dialogs are not invented here.
import type { CadStatus, CadSystemVariableStatus } from './cad-status.ts';

export const SYSVAR_CONTROL = /[\u0000-\u001f\u007f]/;

/** Where this build actually stores a modelled system variable. */
export type SystemVariableSavedIn = 'drawing' | 'session';

/** AutoCAD 2024's `Saved in` reference column. */
export type SystemVariableReferenceSavedIn =
  | 'drawing'
  | 'registry'
  | 'not-saved'
  | 'user-settings';

/**
 * Read-only reference metadata for one modelled variable.
 *
 * This is authoring metadata only: it never feeds host validation or a write.
 * `savedIn` is where *this build* stores the live value: `'drawing'` means the
 * value is saved with the drawing in the `.ymodel` document header `variables`
 * block, and `'session'` means it is session-only. `referenceSavedIn` and
 * `initial` are the AutoCAD 2024 manual reference column (null when the manual
 * value could not be confirmed in this build, never a fabricated one).
 */
export interface SystemVariableMetadata {
  readonly name: string;
  readonly initial: string | null;
  readonly savedIn: SystemVariableSavedIn;
  readonly referenceSavedIn: SystemVariableReferenceSavedIn | null;
  /** AutoCAD 2024 variable name when it differs from this build's modelled token. */
  readonly referenceName?: string;
  /** Host alias target when this row is an alias of another modelled variable. */
  readonly aliasOf?: string;
  /** Whether the host refuses every write to this variable (read-only query). */
  readonly readOnly?: boolean;
  readonly descriptionKey: string;
}

/**
 * Reference metadata for the closed 53-variable modelled set, in the host's
 * `MODELLED_SYSTEM_VARIABLES` report order (`crates/cad-app/src/app_extended_sysvar.rs`).
 * Uncertain manual values are never invented: the two null-capable fields stay
 * null and the UI shows an em dash.
 */
export const SYSTEM_VARIABLE_METADATA: readonly SystemVariableMetadata[] = [
  {
    name: 'PDMODE',
    initial: '0',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.pdmode',
  },
  {
    name: 'PDSIZE',
    initial: '0.0000',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.pdsize',
  },
  {
    name: 'SNAPUNIT',
    initial: '0.5000,0.5000 (imperial) or 10.0000,10.0000 (metric)',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.snapunit',
  },
  {
    name: 'LTSCALE',
    initial: '1.0000',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.ltscale',
  },
  {
    name: 'CANNOSCALE',
    initial: '1:1',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.cannoscale',
  },
  {
    name: 'MAXACTVP',
    initial: '64',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.maxactvp',
  },
  {
    name: 'GRID',
    initial: '1 (GRIDMODE)',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    referenceName: 'GRIDMODE',
    descriptionKey: 'system_variables.desc.grid',
  },
  {
    name: 'SNAP',
    initial: '0 (SNAPMODE)',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    referenceName: 'SNAPMODE',
    descriptionKey: 'system_variables.desc.snap',
  },
  {
    name: 'ORTHO',
    initial: '0 (ORTHOMODE)',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    referenceName: 'ORTHOMODE',
    descriptionKey: 'system_variables.desc.ortho',
  },
  {
    name: 'TEXTSIZE',
    initial: '0.2000 (imperial) or 2.5000 (metric)',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.textsize',
  },
  {
    name: 'WIPEOUTFRAME',
    initial: '1',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.wipeoutframe',
  },
  {
    name: 'CVPORT',
    initial: '2',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.cvport',
  },
  {
    name: 'INSBASE',
    initial: '0.0000,0.0000,0.0000',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.insbase',
  },
  {
    name: 'LIMMIN',
    initial: '0.0000,0.0000',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.limmin',
  },
  {
    name: 'LIMMAX',
    initial: '12.0000,9.0000 (imperial) or 420.0000,297.0000 (metric)',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.limmax',
  },
  {
    name: 'ELEV',
    initial: '0.0000 (ELEVATION)',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    referenceName: 'ELEVATION',
    descriptionKey: 'system_variables.desc.elev',
  },
  {
    name: 'FSMODE',
    initial: 'OFF',
    savedIn: 'session',
    referenceSavedIn: null,
    descriptionKey: 'system_variables.desc.fsmode',
  },
  {
    name: 'EXPLMODE',
    initial: '1',
    savedIn: 'session',
    referenceSavedIn: 'not-saved',
    descriptionKey: 'system_variables.desc.explmode',
  },
  {
    name: 'EXPMODE',
    initial: '1 (EXPLMODE)',
    savedIn: 'session',
    referenceSavedIn: null,
    referenceName: 'EXPLMODE',
    aliasOf: 'EXPLMODE',
    descriptionKey: 'system_variables.desc.expmode',
  },
  {
    name: 'CECOLOR',
    initial: 'BYLAYER',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.cecolor',
  },
  {
    name: 'CELTYPE',
    initial: 'BYLAYER',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.celtype',
  },
  {
    name: 'CELWEIGHT',
    initial: '-1',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.celweight',
  },
  {
    name: 'CETRANSPARENCY',
    initial: '-1 (ByLayer)',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.cetransparency',
  },
  {
    name: 'TEXTSTYLE',
    initial: 'Standard',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.textstyle',
  },
  {
    name: 'OSMODE',
    initial: '4133',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.osmode',
  },
  {
    name: 'QPMODE',
    initial: '-1',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.qpmode',
  },
  {
    name: 'QPLOCATION',
    initial: '0',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.qplocation',
  },
  // Selection cycling: registry-scoped session state. `0` off, `1` badge +
  // fixed candidate list box, `2` opens the floating candidate dialog instead
  // of the list box (both drawn from the real candidate rows), negative = off
  // but the setting is stored (Ctrl+W).
  {
    name: 'SELECTIONCYCLING',
    initial: '0',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.selectioncycling',
  },
  // `PICKADD`: controls whether ordinary clicks add to or replace the selection
  // set. Initial 2 (add mode); 0/3 replace, 1/2 add, Shift inverts. The manual
  // reference column is `User-settings`; this build keeps it in the session
  // (never written into the drawing).
  {
    name: 'PICKADD',
    initial: '2',
    savedIn: 'session',
    referenceSavedIn: 'user-settings',
    descriptionKey: 'system_variables.desc.pickadd',
  },
  // The polar-tracking tokens: registry-scoped session state, never saved with
  // the drawing.
  {
    name: 'AUTOSNAP',
    initial: '63',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.autosnap',
  },
  {
    name: 'POLARANG',
    initial: '90',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.polarang',
  },
  {
    name: 'POLARADDANG',
    initial: '"" (no additional angles)',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.polaraddang',
  },
  {
    name: 'POLARMODE',
    initial: '0',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.polarmode',
  },
  {
    name: 'POLARDIST',
    initial: '0.0000 (use the snap spacing)',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.polardist',
  },
  {
    name: 'SNAPTYPE',
    initial: '0',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.snaptype',
  },
  // The seven dynamic-input preference tokens: registry-scoped in the
  // reference; persisted in this build's preference file as the
  // `interaction.dyn*` leaves and mirrored into the session for SETVAR/SYSVDLG.
  {
    name: 'DYNPIVIS',
    initial: '1',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.dynpivis',
  },
  {
    name: 'DYNPICOORDS',
    initial: '0',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.dynpicoords',
  },
  {
    name: 'DYNPIFORMAT',
    initial: '0',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.dynpiformat',
  },
  {
    name: 'DYNDIGRIP',
    initial: '31',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.dyndigrip',
  },
  {
    name: 'DYNDIVIS',
    initial: '1',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.dyndivis',
  },
  {
    name: 'DYNTOOLTIPS',
    initial: '1',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.dyntooltips',
  },
  {
    name: 'DYNINFOTIPS',
    initial: '1',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.dyninfotips',
  },
  // `HPASSOC`: registry-scoped hatch associativity (`1` default). Persisted in
  // this build's preference file as the root `hatchAssoc` leaf and mirrored
  // into the session for `SETVAR`/`SYSVDLG` and the HATCH creation path.
  {
    name: 'HPASSOC',
    initial: '1',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.hpassoc',
  },
  // `VPLAYEROVERRIDESMODE`: registry-scoped display/plot gate (`1` default).
  // Persisted in this build's preference file as the root
  // `vplayerOverridesMode` leaf and mirrored into the session for
  // `SETVAR`/`SYSVDLG` and the display/plot build.
  {
    name: 'VPLAYEROVERRIDESMODE',
    initial: '1',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.vplayeroverridesmode',
  },
  // `VPLAYEROVERRIDES`: read-only `0`/`1` live query of the current paper
  // layout's current viewport. Not saved in the drawing.
  {
    name: 'VPLAYEROVERRIDES',
    initial: '0',
    savedIn: 'session',
    referenceSavedIn: null,
    readOnly: true,
    descriptionKey: 'system_variables.desc.vplayeroverrides',
  },
  // `ZOOMWHEEL`: registry-scoped mouse-wheel zoom direction (`0` default).
  // Persisted in this build's preference file as the root `zoomWheel` leaf and
  // mirrored into the session for `SETVAR`/`SYSVDLG` and the wheel-zoom path.
  {
    name: 'ZOOMWHEEL',
    initial: '0',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.zoomwheel',
  },
  // `LAYEREVAL`: new-layer evaluation mode (0 off, 1 new xref layers only,
  // 2 all new layers). Saved with the drawing; notification behaviour is not
  // active yet.
  {
    name: 'LAYEREVAL',
    initial: '0',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.layereval',
  },
  // `LAYERNOTIFY`: event bitcode (1 plot alert, 2 open, 4 attach/reload xrefs,
  // 8 restore layer state, 16 save, 32 insert). Saved with the drawing;
  // notifications are not active yet.
  {
    name: 'LAYERNOTIFY',
    initial: '0',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.layernotify',
  },
  // `VISRETAIN`: retain overrides to xref layer properties on reload (default
  // 1). Saved with the drawing; the xref reload path does not consume it yet.
  {
    name: 'VISRETAIN',
    initial: '1',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.visretain',
  },
  // `XREFOVERRIDE`: treat xref object properties as ByLayer (default 0).
  // Saved with the drawing; display behaviour is not active yet.
  {
    name: 'XREFOVERRIDE',
    initial: '0',
    savedIn: 'drawing',
    referenceSavedIn: 'drawing',
    descriptionKey: 'system_variables.desc.xrefoverride',
  },
  // `LAYEREVALCTL`: new-layer evaluation master switch (default 1). User
  // setting persisted with the session; no notification filter consumes it.
  {
    name: 'LAYEREVALCTL',
    initial: '1',
    savedIn: 'session',
    referenceSavedIn: 'user-settings',
    descriptionKey: 'system_variables.desc.layerevalctl',
  },
  // `SHOWLAYERUSAGE`: indicate layers in use (default 0). Registry-scoped user
  // setting; the Layers palette's empty-layer mark consumes it.
  {
    name: 'SHOWLAYERUSAGE',
    initial: '0',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.showlayerusage',
  },
  // `VISRETAINMODE`: registry-scoped xref layer property reload bitcode
  // (default 0, 0..=2047). Persisted in this build's preference file as the
  // root `visRetainMode` leaf and mirrored into the session for
  // `SETVAR`/`SYSVDLG` and the xref attach/reload merge.
  {
    name: 'VISRETAINMODE',
    initial: '0',
    savedIn: 'session',
    referenceSavedIn: 'registry',
    descriptionKey: 'system_variables.desc.visretainmode',
  },
];

/** Case-insensitive metadata lookup; `null` for a variable outside the table. */
export function systemVariableMetadata(name: unknown): SystemVariableMetadata | null {
  const key = String(name ?? '').trim().toUpperCase();
  if (key.length === 0) return null;
  return SYSTEM_VARIABLE_METADATA.find(metadata => metadata.name === key) ?? null;
}

/** i18n key of this build's `Saved In` label for the host storage class. */
export function systemVariableSavedInKey(savedIn: SystemVariableSavedIn): string {
  return `system_variables.saved_in.${savedIn}`;
}

/** i18n key of the AutoCAD 2024 reference `Saved In` label. */
export function systemVariableReferenceSavedInKey(
  savedIn: SystemVariableReferenceSavedIn,
): string {
  return `system_variables.reference.${savedIn.replace(/-/g, '_')}`;
}

/** Text resolver for the localized metadata strings (the i18n `t` function). */
export type SystemVariableTextResolver = (
  key: string,
  params?: Readonly<Record<string, unknown>>,
) => string;

/**
 * Localized `Saved In` display for one variable: where the current value is
 * stored (with the drawing or for the current session).
 */
export function systemVariableSavedInLabel(
  metadata: Pick<SystemVariableMetadata, 'savedIn' | 'referenceSavedIn'>,
  translate: SystemVariableTextResolver,
): string {
  return translate(systemVariableSavedInKey(metadata.savedIn));
}

function metadataSearchText(name: unknown, translate?: SystemVariableTextResolver): string[] {
  const metadata = systemVariableMetadata(name);
  if (metadata === null) return [];
  const parts: string[] = [
    metadata.initial ?? '',
    metadata.savedIn,
    metadata.aliasOf ?? '',
    metadata.referenceName ?? '',
  ];
  if (metadata.referenceSavedIn !== null) parts.push(metadata.referenceSavedIn);
  if (translate !== undefined) {
    parts.push(translate(metadata.descriptionKey));
    parts.push(translate(systemVariableSavedInKey(metadata.savedIn)));
    if (metadata.referenceSavedIn !== null) {
      parts.push(translate(systemVariableReferenceSavedInKey(metadata.referenceSavedIn)));
    }
  }
  return parts;
}

/** Whether typed text is the bare `SYSVDLG` dialog selector. */
export function isSystemVariablesDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'SYSVDLG';
}

/** Whether typed text is the bare `SYSVARMONITOR` monitor-dialog selector. */
export function isSystemVariableMonitorDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'SYSVARMONITOR';
}

/** The modelled system-variable rows, tolerating an older host's omission. */
export function systemVariableRows(
  status: Partial<CadStatus> | null | undefined,
): readonly CadSystemVariableStatus[] {
  return Array.isArray(status?.systemVariables) ? status.systemVariables : [];
}

/** The watched rows only (the monitor's default scope). */
export function watchedSystemVariableRows(
  rows: readonly CadSystemVariableStatus[],
): readonly CadSystemVariableStatus[] {
  return rows.filter(row => row.watched);
}

/**
 * Case-insensitive local filter over name, kind, value, absent reason and the
 * reference metadata (initial value, saved-in class, alias/reference name and,
 * when a resolver is supplied, the localized description and labels).
 */
export function filterSystemVariables(
  rows: readonly CadSystemVariableStatus[],
  query: unknown,
  translate?: SystemVariableTextResolver,
): readonly CadSystemVariableStatus[] {
  const needle = String(query ?? '').trim().toLowerCase();
  if (needle.length === 0) return rows;
  return rows.filter(row => [
    row.name, row.kind ?? '', row.value ?? '', row.absent ?? '',
    ...metadataSearchText(row.name, translate),
  ].some(text => text.toLowerCase().includes(needle)));
}

/** Local validation key for an edited value, or `null` when usable. */
export function systemVariableValueErrorKey(rawValue: unknown): string | null {
  const value = String(rawValue ?? '').trim();
  if (value.length === 0) return 'system_variables.error.value_required';
  if (SYSVAR_CONTROL.test(value)) return 'system_variables.error.value_invalid';
  return null;
}

/** `SYSVDLG <name> <value>`, or `null` when the local shape is invalid. */
export function systemVariableSetCommand(rawName: unknown, rawValue: unknown): string | null {
  const name = String(rawName ?? '').trim().toUpperCase();
  if (name.length === 0) return null;
  if (systemVariableValueErrorKey(rawValue) !== null) return null;
  return `SYSVDLG ${name} ${String(rawValue ?? '').trim()}`;
}

/** `SYSVARMONITOR ADD|REMOVE <name>` for the row's opposite watch state. */
export function systemVariableWatchCommand(rawName: unknown, watched: boolean): string | null {
  const name = String(rawName ?? '').trim().toUpperCase();
  if (name.length === 0) return null;
  return `SYSVARMONITOR ${watched ? 'REMOVE' : 'ADD'} ${name}`;
}
