// The single-value status chips: snap label, status-bar tray, text screen.
import type { CadStatus } from './cad-status.ts';

// The snap engine's stable machine keys (`cad_measure::SnapKind::as_str`) and
// their catalog labels. A key outside this set is rendered as nothing rather
// than a guessed label.
const SNAP_KIND_LABELS: Readonly<Record<string, { readonly labelKey: string }>> = {
  endpoint: { labelKey: 'snap.kind.endpoint' },
  midpoint: { labelKey: 'snap.kind.midpoint' },
  center: { labelKey: 'snap.kind.center' },
  quadrant: { labelKey: 'snap.kind.quadrant' },
  perpendicular: { labelKey: 'snap.kind.perpendicular' },
  intersection: { labelKey: 'snap.kind.intersection' },
};

/**
 * The catalog label key for the current object-snap candidate kind, or `null`.
 *
 * The server's `snapKind` is the single source of truth (ADR 0014 A.7): it is
 * the current best candidate's machine kind while a point prompt is active, and
 * `null` otherwise. An absent/`null`/unknown kind yields `null`, so the caller
 * renders nothing extra instead of a placeholder chip or a guessed label.
 */
export function snapKindLabelKey(status: Partial<CadStatus> | null | undefined): string | null {
  const kind = status?.snapKind;
  if (typeof kind !== 'string') return null;
  return SNAP_KIND_LABELS[kind]?.labelKey ?? null;
}

/** The single router command that toggles the session status-bar tray. */
export const TRAY_SETTINGS_COMMAND = 'TRAYSETTINGS';

/**
 * Whether the status-bar tray is shown (`cad_status.traySettings`).
 *
 * The host session token is the single source of truth (`TRAYSETTINGS`); an
 * older host that omits the field keeps the historical behaviour (tray shown),
 * and an explicit `false` hides it. The Tray Settings surface reads the same
 * function, so the checkbox and the bar cannot disagree.
 */
export function traySettingsOn(status: Partial<CadStatus> | null | undefined): boolean {
  return status?.traySettings !== false;
}

/**
 * Whether the text screen is open (`cad_status.textScreen`, `TEXTSCR`).
 *
 * The host session flag is the single source of truth; an absent field (older
 * host) is closed. The text-screen surface only exists while this is `true`.
 */
export function textScreenOpen(status: Partial<CadStatus> | null | undefined): boolean {
  return status?.textScreen === true;
}
