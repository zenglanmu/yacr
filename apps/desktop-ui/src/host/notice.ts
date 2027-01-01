// One-shot host notices, and the known status tokens they translate.
//
// The renderer lane reports a failed accelerated copy by putting a stable token
// at the start of the ordinary `cad_status.error` string:
//
//   gpu.pulled.insufficient-vram: required=2699194780 available=...
//
// That string can arrive on the **first** `status-changed`, after a gap
// recovery, and again on every snapshot while the fallback lasts. Turning each
// snapshot into a modal would make the warning impossible to dismiss, so this
// module owns a latch:
//
// * the token's first appearance (`false -> true`) opens the notice once;
// * the latch stays set while the token persists, so a dismissal is respected;
// * the token disappearing clears the latch and closes a notice still on screen
//   (its explanation is no longer true), and a later fallback arms it again.
//
// It is React-free on purpose: `HostNoticeHost` subscribes with
// `useSyncExternalStore`, and the node tests import the store directly. No
// storage is involved, so a restart is a fresh latch.
import type { Translator } from '../i18n.ts';

/** The stable prefix the renderer puts on `cad_status.error` for this fallback. */
export const GPU_FALLBACK_TOKEN = 'gpu.pulled.insufficient-vram';

/**
 * The chrome's own status-bar tokens for `COPYHIST` (set through the transient
 * `error` slot, the same one-line channel every chrome notice uses).
 *
 * They reuse the existing catalog strings `command.history.copied` and
 * `command.history_empty`: a copy that happened is a success line, an empty
 * history is an informational line, and a failed write stays an error sentence
 * from the caller (never one of these tokens).
 */
export const COPY_HISTORY_COPIED_TOKEN = 'copyhist.copied';
export const COPY_HISTORY_EMPTY_TOKEN = 'copyhist.empty';

/** The catalog key of the short banner label for a known token. */
const GPU_FALLBACK_SHORT_KEY = 'gpu.pulled.insufficient_vram.short';

/**
 * Stable host tokens the banner can translate instead of showing verbatim.
 *
 * A carrier publishes these as bare catalog keys when it has no catalog of its
 * own (Android's SAF write path does), so the chrome is the only place that can
 * turn them into a sentence. Tokens without an entry are shown as sent.
 */
const BANNER_TOKEN_KEYS: ReadonlyArray<readonly [string, string]> = [
  [GPU_FALLBACK_TOKEN, GPU_FALLBACK_SHORT_KEY],
  // Android cannot keep a previous copy when it overwrites a SAF document.
  ['save.no_backup', 'save.no_backup'],
  // Background MAKE2D settlement: a finished job is a success notice; a stale
  // or cancelled job is informational and still has to explain itself.
  ['make2d.done', 'make2d.done'],
  ['make2d.done_insert_skipped', 'make2d.done_insert_skipped'],
  ['make2d.stale', 'make2d.stale'],
  ['make2d.cancelled', 'make2d.cancelled'],
  // Background POINTCLOUDATTACH settlement: done is a success line; stale and
  // cancelled are informational and leave the drawing untouched.
  ['pointcloudattach.done', 'pointcloudattach.done'],
  ['pointcloudattach.stale', 'pointcloudattach.stale'],
  ['pointcloudattach.cancelled', 'pointcloudattach.cancelled'],
  // Background recovery: one low-key success line per document, not per tick.
  ['recovery.saved', 'recovery.saved'],
  // COPYHIST's status-bar outcome: the catalog already words "Copied" and
  // "No commands yet", so the tokens only select the tone.
  [COPY_HISTORY_COPIED_TOKEN, 'command.history.copied'],
  [COPY_HISTORY_EMPTY_TOKEN, 'command.history_empty'],
];

/** How the status bar should present one host status line. */
export type BannerTone = 'error' | 'success' | 'notice';

/**
 * The banner tone for one `cad_status.error` value.
 *
 * The wire has one free-text channel, so its closed set of informational keys is
 * classified here: a completed background job must not be painted as a failure.
 * Every unknown string is an error, exactly as before.
 */
export function bannerTone(error: string): BannerTone {
  if (error.startsWith('make2d.done')) return 'success';
  if (error.startsWith('pointcloudattach.done')) return 'success';
  if (error.startsWith('recovery.saved')) return 'success';
  if (error.startsWith(COPY_HISTORY_COPIED_TOKEN)) return 'success';
  if (error.startsWith(COPY_HISTORY_EMPTY_TOKEN)) return 'notice';
  if (error.startsWith('make2d.stale') || error.startsWith('make2d.cancelled')) return 'notice';
  if (error.startsWith('pointcloudattach.stale') || error.startsWith('pointcloudattach.cancelled')) {
    return 'notice';
  }
  return 'error';
}

/** Whether `error` is the renderer's pulled-copy fallback report. */
export function isGpuFallbackError(error: string | null | undefined): boolean {
  return typeof error === 'string' && error.startsWith(GPU_FALLBACK_TOKEN);
}

/**
 * The banner's one line: a translated label for a known token, otherwise the
 * host's sentence verbatim. The raw technical string (byte counts and all) stays
 * available as the banner's `title`; only the visible line is translated.
 */
export function statusBannerText(error: string, t: Translator): string {
  for (const [token, key] of BANNER_TOKEN_KEYS) {
    if (!error.startsWith(token)) continue;
    const label = t(key);
    // A missing catalog entry resolves to the key itself; the raw host sentence
    // is more honest than showing an identifier in the banner.
    if (label !== key) return label;
  }
  return error;
}

let tokenPresent = false;
let visible = false;
const listeners = new Set<() => void>();

function emit(): void {
  for (const listener of [...listeners]) listener();
}

/** Subscribe to visibility changes (the `useSyncExternalStore` contract). */
export function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

/** Whether the modal is currently on screen. */
export function isVisible(): boolean {
  return visible;
}

/** Open the notice. Idempotent; it never stacks a second copy. */
export function showGpuFallbackNotice(): void {
  if (visible) return;
  visible = true;
  emit();
}

/** Dismiss the notice. It stays closed until the token clears and returns. */
export function dismiss(): void {
  if (!visible) return;
  visible = false;
  emit();
}

/**
 * Feed one `cad_status.error` value through the one-shot latch.
 *
 * Called for every status snapshot (not for cursor/FPS frames), so a token that
 * is already present on the first status or after a re-subscribe is noticed even
 * when no `error-raised` event precedes it.
 */
export function observeStatusError(error: string | null | undefined): void {
  if (isGpuFallbackError(error)) {
    if (tokenPresent) return;
    tokenPresent = true;
    showGpuFallbackNotice();
    return;
  }
  if (!tokenPresent && !visible) return;
  tokenPresent = false;
  if (!visible) return;
  visible = false;
  emit();
}

/** Test seam: forget the latch and close the modal. */
export function resetGpuFallbackNoticeForTests(): void {
  tokenPresent = false;
  if (!visible) return;
  visible = false;
  emit();
}
