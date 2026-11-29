// The localised import-progress view and the one cancel request.
import type { Translator } from '../i18n.ts';
import { openProgressView } from './open-progress.ts';
import type { CadImportProgress, CadOpenProgress, ImportProgressView } from './open-progress.ts';
import type { Invoke } from './cad-status-types.ts';
import type { CadStatus } from './cad-status-shape.ts';

/** The catalog label for a locale-independent import phase key. */
function importPhaseLabel(t: Translator, phase: string | null): string {
  switch (phase) {
    case 'reading': return t('import.phase.reading');
    case 'parsing': return t('import.phase.parsing');
    case 'tables': return t('import.phase.tables');
    case 'entities': return t('import.phase.entities');
    case 'resolving': return t('import.phase.resolving');
    case 'finishing': return t('import.phase.finishing');
    default: return t('import.phase.unknown');
  }
}

/** A localised view of real import progress for the chrome. */
/**
 * A localised view of real import progress for the chrome.
 *
 * `ratio` is `null` when the importer never exposed a total (indeterminate), so
 * the bar animates instead of pretending a percentage; a determinate `ratio` is
 * the real `done / total`, clamped and never extrapolated to 100% before the
 * document is actually published. Returns `null` when there is no live import.
 */
export function importProgressView(
  progress: CadImportProgress | null | undefined,
  t: Translator,
  openProgress?: CadOpenProgress | null,
): ImportProgressView | null {
  // The open pipeline covers the post-import vendor/representation stages; the
  // import block alone ends at publish and would hide the bar while the vendor
  // pass is still running (ADR 0030 D9).
  if (openProgress) return openProgressView(openProgress, t);
  if (!progress) return null;
  const determinate = progress.entitiesTotal !== null;
  const ratio = determinate
    ? (progress.entitiesTotal > 0 ? Math.min(1, progress.entitiesDone / progress.entitiesTotal) : 1)
    : null;
  const count = determinate
    ? t('import.progress.count', { done: progress.entitiesDone, total: progress.entitiesTotal })
    : t('import.progress.indeterminate', { done: progress.entitiesDone });
  const detail = progress.bytes === null
    ? count
    : `${count}${t('import.detail.separator')}${t('import.progress.bytes', { bytes: progress.bytes })}`;
  return {
    phase: importPhaseLabel(t, progress.phase),
    count,
    detail,
    ratio,
    determinate,
    cancellable: progress.cancellable,
  };
}

/** What `CANCEL` did: queue admission, an explicit refusal, or nothing to cancel. */
export type ImportCancelResult =
  | { readonly kind: 'accepted' }
  | { readonly kind: 'unavailable' }
  | { readonly kind: 'failed'; readonly error: string };

/**
 * Ask the host to cancel the in-flight open (`CANCEL`).
 *
 * Only offered while the host reports the import is still cancellable; refusal
 * (already terminal or probe mode) is explicit, never a silent success. A
 * `{kind:'accepted'}` result is queue admission, not a completed cancel — the
 * real outcome surfaces through the next `cad_status`.
 */
export async function requestImportCancel(
  invoke: Invoke,
  status: Partial<CadStatus> | null | undefined,
): Promise<ImportCancelResult> {
  if (!status?.importProgress?.cancellable) return { kind: 'unavailable' };
  try {
    const response = await invoke('cad_command', { command: 'CANCEL' });
    if (!response || (response as { accepted?: unknown }).accepted !== true) throw Error('CAD_COMMAND_NOT_ACCEPTED');
    return { kind: 'accepted' };
  } catch (error) { return { kind: 'failed', error: String(error) }; }
}

