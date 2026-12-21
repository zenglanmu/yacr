// The classic external-references panel (`CLASSICXREF`).
//
// Every row is the host's `cad_status.references` entry projected by
// `referenceRows`: name, stored/resolved path, closed status, stable reason code
// and the overlay/depth metadata. Nothing is resolved, retried or located here.
//
// The panel is non-modal: no backdrop and no focus trap. It takes the keyboard on
// open, focuses a row on demand, closes on Escape and restores the previous
// focus. Detach, Reload and Unload are the real per-row actions shared with the
// References panel: confirm, then submit `-XREF DETACH "<name>"`,
// `-XREF RELOAD "<name>"` or `-XREF UNLOAD "<name>"` through the one command
// funnel; success comes only from the host's refreshed rows (Detach drops the
// row, Reload keeps it with status `loaded`, Unload keeps it with status
// `unloaded`), failures show the host's own words. Attach and bind stay
// disabled with their stable refusal codes because they still have no host
// write, and change path stays disabled because the panel does not wire it.
import React, { useCallback, useRef, useState } from 'react';
import { Icon } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { CLASSIC_XREF_DISABLED_ACTIONS, referenceRows } from '../references/references.ts';
import type { ReferenceRow } from '../references/references.ts';
import { XrefDetachDialog } from '../references/XrefDetachDialog.tsx';
import { useXrefDetach } from '../references/use-xref-detach.ts';
import { xrefDetachRefusalKey } from '../references/xref-detach.ts';
import { XrefUnloadDialog } from '../references/XrefUnloadDialog.tsx';
import { useXrefUnload } from '../references/use-xref-unload.ts';
import { xrefUnloadRefusalKey } from '../references/xref-unload.ts';
import { XrefReloadDialog } from '../references/XrefReloadDialog.tsx';
import { useXrefReload } from '../references/use-xref-reload.ts';
import { xrefReloadRefusalKey } from '../references/xref-reload.ts';
import { useSurfacePanelFocus } from './surface-focus.ts';

interface ClassicXrefPanelProps {
  readonly onClose: () => void;
}

/** One reference row with a real focus action and no invented file action. */
function ClassicRow({
  row,
  focused,
  detachRefusalKey,
  reloadRefusalKey,
  unloadRefusalKey,
  onFocus,
  onDetach,
  onReload,
  onUnload,
}: {
  readonly row: ReferenceRow;
  readonly focused: boolean;
  readonly detachRefusalKey: string | null;
  readonly reloadRefusalKey: string | null;
  readonly unloadRefusalKey: string | null;
  readonly onFocus: () => void;
  readonly onDetach: () => void;
  readonly onReload: () => void;
  readonly onUnload: () => void;
}) {
  const { t } = useI18n();
  const rowRef = useRef<HTMLLIElement | null>(null);
  const detachTitle = detachRefusalKey === null
    ? t('references.action.detach_name', { name: row.name })
    : t(detachRefusalKey, { name: row.name });
  const reloadTitle = reloadRefusalKey === null
    ? t('references.action.reload_name', { name: row.name })
    : t(reloadRefusalKey, { name: row.name });
  const unloadTitle = unloadRefusalKey === null
    ? t('references.action.unload_name', { name: row.name })
    : t(unloadRefusalKey, { name: row.name });
  return (
    <li
      ref={rowRef}
      tabIndex={-1}
      className={[`references__row`, `is-${row.tone}`, focused ? 'is-focused' : ''].filter(Boolean).join(' ')}
      data-status={row.status}
      aria-current={focused ? 'true' : undefined}
    >
      <div className="references__head">
        <span className="references__name" title={row.name}>{row.name}</span>
        <span className={`references__badge is-${row.tone}`}>{t(row.statusKey)}</span>
        <button
          type="button"
          className="quick-view__badge is-muted"
          disabled={detachRefusalKey !== null}
          title={detachTitle}
          aria-label={t('references.action.detach_name', { name: row.name })}
          onClick={() => { onFocus(); onDetach(); }}
        >
          {t('references.action.detach')}
        </button>
        <button
          type="button"
          className="quick-view__badge is-muted"
          disabled={reloadRefusalKey !== null}
          title={reloadTitle}
          aria-label={t('references.action.reload_name', { name: row.name })}
          onClick={() => { onFocus(); onReload(); }}
        >
          {t('references.action.reload')}
        </button>
        <button
          type="button"
          className="quick-view__badge is-muted"
          disabled={unloadRefusalKey !== null}
          title={unloadTitle}
          aria-label={t('references.action.unload_name', { name: row.name })}
          onClick={() => { onFocus(); onUnload(); }}
        >
          {t('references.action.unload')}
        </button>
        <button
          type="button"
          className="quick-view__badge is-muted"
          onClick={() => { onFocus(); rowRef.current?.focus({ preventScroll: true }); }}
        >
          {t('classicxref.focus')}
        </button>
      </div>
      <div className="references__field">
        <span className="references__label">{t('references.label.path')}</span>
        <code className="references__path" title={row.path}>{row.path}</code>
      </div>
      {row.resolvedPath === null ? null : (
        <div className="references__field">
          <span className="references__label">{t('references.label.resolved')}</span>
          <code className="references__path" title={row.resolvedPath}>{row.resolvedPath}</code>
        </div>
      )}
      {row.reasonCode === null ? null : (
        <div className="references__field">
          <span className="references__label">{t('references.label.reason')}</span>
          <code className="references__reason">{row.reasonCode}</code>
        </div>
      )}
      {row.hintKey === null ? null : <p className="references__hint">{t(row.hintKey)}</p>}
      <p className="references__meta">
        <span>{t(row.overlay ? 'references.attachment.overlay' : 'references.attachment.attached')}</span>
        <span>{t('references.depth', { depth: row.depth })}</span>
        <span>{focused ? t('classicxref.focused') : ''}</span>
      </p>
    </li>
  );
}

export function ClassicXrefPanel({ onClose }: ClassicXrefPanelProps) {
  const { t } = useI18n();
  const shell = useShell();
  const detach = useXrefDetach();
  const reload = useXrefReload();
  const unload = useXrefUnload();
  const actionBusy = detach.busy || reload.busy || unload.busy;
  // Escape while the confirmation is open closes only the confirmation; the
  // panel's own Escape handling resumes once the dialog is gone.
  const panelClose = useCallback(() => {
    if (detach.target !== null) detach.closeDetach();
    else if (reload.target !== null) reload.closeReload();
    else if (unload.target !== null) unload.closeUnload();
    else onClose();
  }, [
    detach.target, detach.closeDetach, reload.target, reload.closeReload,
    unload.target, unload.closeUnload, onClose,
  ]);
  const { panelRef } = useSurfacePanelFocus(panelClose);
  const [focusedKey, setFocusedKey] = useState<string | null>(null);
  const rows = referenceRows(shell.status);
  return (
    <aside
      ref={panelRef}
      tabIndex={-1}
      className="quick-view classic-xref"
      role="dialog"
      aria-label={t('classicxref.title')}
    >
      <header className="quick-view__head">
        <span className="quick-view__title">
          <Icon name="reference" size={14} />
          {t('classicxref.title')}
        </span>
        <IconButton icon="close" size="xs" label={t('resources.close')} onClick={onClose} />
      </header>
      <p className="quick-view__subtitle">{t('classicxref.subtitle')}</p>
      {rows.length === 0 ? (
        <p className="quick-view__empty">{t('resources.references.none')}</p>
      ) : (
        <div className="quick-view__grid">
          <ul className="references__list">
            {rows.map((row, index) => {
              const key = `${row.name}:${row.path}:${index}`;
              return (
                <ClassicRow
                  key={key}
                  row={row}
                  focused={focusedKey === key}
                  detachRefusalKey={xrefDetachRefusalKey(row, {
                    documentOpen: shell.documentOpen,
                    busy: actionBusy,
                  })}
                  reloadRefusalKey={xrefReloadRefusalKey(row, {
                    documentOpen: shell.documentOpen,
                    busy: actionBusy,
                  })}
                  unloadRefusalKey={xrefUnloadRefusalKey(row, {
                    documentOpen: shell.documentOpen,
                    busy: actionBusy,
                  })}
                  onFocus={() => setFocusedKey(key)}
                  onDetach={() => detach.requestDetach(row)}
                  onReload={() => reload.requestReload(row)}
                  onUnload={() => unload.requestUnload(row)}
                />
              );
            })}
          </ul>
        </div>
      )}
      <footer className="quick-view__foot">
        <p className="references__hint">{t('classicxref.refusal.note')}</p>
        <div className="references__meta">
          {CLASSIC_XREF_DISABLED_ACTIONS.map(action => (
            <button key={action.id} type="button" disabled title={t(action.refusalKey)}>
              {t(action.labelKey)}
            </button>
          ))}
          {CLASSIC_XREF_DISABLED_ACTIONS.map(action => (
            <code key={action.code} className="references__reason">{action.code}</code>
          ))}
        </div>
      </footer>
      {detach.target !== null && detach.phase !== 'idle' ? (
        <XrefDetachDialog
          name={detach.target.name}
          phase={detach.phase}
          failure={detach.failure}
          command={detach.command}
          pending={shell.pending}
          onConfirm={detach.confirmDetach}
          onClose={detach.closeDetach}
        />
      ) : null}
      {reload.target !== null && reload.phase !== 'idle' ? (
        <XrefReloadDialog
          name={reload.target.name}
          phase={reload.phase}
          failure={reload.failure}
          command={reload.command}
          pending={shell.pending}
          onConfirm={reload.confirmReload}
          onClose={reload.closeReload}
        />
      ) : null}
      {unload.target !== null && unload.phase !== 'idle' ? (
        <XrefUnloadDialog
          name={unload.target.name}
          phase={unload.phase}
          failure={unload.failure}
          command={unload.command}
          pending={shell.pending}
          onConfirm={unload.confirmUnload}
          onClose={unload.closeUnload}
        />
      ) : null}
    </aside>
  );
}
