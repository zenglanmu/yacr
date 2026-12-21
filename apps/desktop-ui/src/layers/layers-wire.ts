// The layers palette's wire contract: IPC types and the status code.
//
// Wire shape (Rust side, frozen):
//
//   cad_layers                -> { layers: [{ name, visible, databaseVisible,
//                                          overridden, current, used,
//                                          color: { aci: number|null,
//                                                   rgb: "#rrggbb" },
//                                          linetype, lineweight, transparency,
//                                          locked, frozen, off, plottable,
//                                          xrefDependent, viewportOverridden }],
//                                  active: string | null, overridden: number }
//
// `xrefDependent` and `viewportOverridden` are additive row facts for the
// predefined Xref / All non-Xref Layers / Viewport Overrides filters. An older
// host omits them, which reads as "not reported" (`false`); nothing is inferred.
//   cad_set_layer_visible  { name, visible } -> { accepted: true }   (queued)
//   cad_restore_layers                  -> { accepted: true }         (queued)
//   cad_set_active_layer   { name }     -> { accepted: true }         (queued)
//   cad_create_layer       { name }     -> { accepted: true }         (queued)
//   cad_rename_layer       { layer, name } -> { accepted: true }      (queued)
//   cad_delete_layer       { layer }    -> { accepted: true }         (queued)
//   cad_set_layer_property { layer, key, value } -> { accepted: true } (queued)
//
// The last four are **real layer-table writes** (one revision bump each, not
// undoable), unlike the two overrides and the active-layer pick. Their refusals
// are the database's own stable reasons (`layer.name_empty`,
// `layer.name_illegal_char`, `layer.duplicate_name`, `layer.default_undeletable`,
// `layer.in_use`, `layer.property.unsupported`, `layer.property.value`,
// `layer.linetype_missing`, plus the host's `layer.unknown` /
// `layer.ambiguous_name` name resolution) and none of them is repaired or
// swallowed here.
//
// The attribute fields on a row are **display/edit inputs, not behaviour**:
// `off` and `frozen` hide the layer through the existing `visible` path (a frozen
// or off layer reads `databaseVisible: false`), while `locked`, `plottable`, the
// colour, the linetype, the lineweight and the transparency are stored only — a
// layer colour does **not** recolour `ByLayer` entities (import flattening). The
// values are the host's own canonical write grammar: `lineweight` is `ByLayer` /
// `Default` / a 1/100 mm integer string, `transparency` is a percent-transparent
// string (`"0"` = opaque), and both can be sent straight back to
// `cad_set_layer_property`.

/**
 * Tauri IPC arguments, the subset of `@tauri-apps/api`'s `InvokeArgs` this
 * module sends. Declared here so the typed `invoke` stays assignable.
 */
export type InvokeArgs = Record<string, unknown> | Uint8Array | number[] | ArrayBuffer;

/** The typed IPC call this module needs (`invoke` satisfies it). */
export type Invoke = (command: string, args?: InvokeArgs) => Promise<unknown>;

/** One layer's stored colour: the ACI identity (or `null`) plus `#rrggbb`. */
export interface LayerColor {
  /** The source ACI index, `null` for a true colour or when the host sent none. */
  readonly aci: number | null;
  /**
   * The resolved `#rrggbb` value, lowercase.
   *
   * An **empty string** means the host did not report a usable colour (a host
   * that answered an unexpected shape); it never means "black". A consumer falls
   * back to [`layerTone`] in that case instead of painting an invented colour.
   */
  readonly rgb: string;
}

/** One layer as the host's answer describes it (the only row shape ever shown). */
export interface LayerRow {
  /** The layer name: non-empty, unique within one answer. */
  readonly name: string;
  /** **Effective** visibility (database flag plus a temporary override). */
  readonly visible: boolean;
  /** The drawing's own visibility flag, before any override. */
  readonly databaseVisible: boolean;
  /** Whether a session-only temporary override is in force. */
  readonly overridden: boolean;
  /** Whether this is the layer new entities are drawn on. */
  readonly current: boolean;
  /** Whether any entity row in the drawing currently carries this layer. */
  readonly used?: boolean;
  /** The stored colour (an edit input; it does **not** recolour entities). */
  readonly color: LayerColor;
  /** The stored linetype **name** (`''` when the host reported none). */
  readonly linetype: string;
  /** The stored lineweight in the write grammar's vocabulary: `ByLayer`,
   * `Default` or a **1/100 mm** integer string (`'35'` = 0.35 mm). */
  readonly lineweight: string;
  /** Stored opacity as **percent transparent** (`'0'` = opaque), or
   * `'opacity:<raw>'` when the stored value is outside `0..=1`. */
  readonly transparency: string;
  /** Layer is locked (stored only: no behaviour yet). */
  readonly locked: boolean;
  /** Layer is frozen (hides the layer through the `visible` path). */
  readonly frozen: boolean;
  /** Layer is off (hides the layer through the `visible` path). */
  readonly off: boolean;
  /** Whether the layer plots (stored only: plotting is not implemented). */
  readonly plottable: boolean;
  /**
   * Whether the stored layer-table row carries the xref-dependent flag (it came
   * from an external reference). Additive; missing on an older host reads
   * `false`.
   */
  readonly xrefDependent?: boolean;
  /**
   * Whether at least one paper viewport of any layout stores this layer as
   * frozen in its own viewport override map. Additive; missing on an older host
   * reads `false`. This is not the session temporary visibility `overridden`.
   * The Layer Properties Manager row menu's VP Freeze / VP Thaw / Remove
   * Viewport Overrides actions (`VPLAYER`) confirm their writes by re-reading
   * this fact together with the unchanged global visibility/freeze flags.
   */
  readonly viewportOverridden?: boolean;
}

/** One normalised `cad_layers` answer. */
export interface LayersAnswer {
  readonly layers: LayerRow[];
  /** The current layer's name, or `null` when the host named none. */
  readonly active: string | null;
  /** How many rows carry a temporary override. */
  readonly overridden: number;
}

/** The palette's state word. */
export type LayersPhase = 'idle' | 'loading' | 'ready' | 'empty' | 'waiting' | 'error';

/** A failure the palette reports in the host's own words. */
export interface LayersError {
  /** `read`: a first read failed; `mutation`: an admitted write was refused. */
  readonly kind: 'read' | 'mutation';
  /** The host's raw reason, never empty. */
  readonly reason: string;
}

/** The palette's whole state, as published to `useSyncExternalStore`. */
export interface LayersState {
  phase: LayersPhase;
  layers: LayerRow[];
  active: string | null;
  overridden: number;
  busy: boolean;
  error: LayersError | null;
}

/** The outcome of one mutation request. */
export type LayerAck =
  | { readonly kind: 'ok' }
  | { readonly kind: 'error'; readonly reason: string }
  | { readonly kind: 'invalid' }
  | { readonly kind: 'busy' };

/** The outcome of one `cad_layers` read. */
export type LayersReadResult = ({ readonly kind: 'ok' } & LayersAnswer) | { readonly kind: 'error'; readonly reason: string };

/**
 * The host's "no session yet" code. Not an error state: the panel says so in the
 * host's own words (`host.poll_not_ready`) instead of claiming an empty drawing.
 */
export const WAITING_CODE = 'cad_waiting';
