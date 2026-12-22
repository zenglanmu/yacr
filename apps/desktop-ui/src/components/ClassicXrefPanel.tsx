// The classic external-references panel (`CLASSICXREF`).
//
// Every row is the host's `cad_status.references` entry projected by
// `referenceRows`: name, stored/resolved path, closed status, stable reason code
// and the overlay/depth metadata. Nothing is resolved, retried or located here.
//
// The panel is non-modal: no backdrop and no focus trap. It takes the keyboard on
// open, focuses a row on demand, closes on Escape and restores the previous
// focus. Detach, Reload, Unload and Change Path are the real per-row actions
// shared with the References panel: confirm, then submit `-XREF DETACH
// "<name>"`, `-XREF RELOAD "<name>"`, `-XREF UNLOAD "<name>"` or `-XREF PATH
// "<name>" "<newpath>"` through the one command funnel; success comes only from
// the host's refreshed rows (Detach drops the row, Reload keeps it with status
// `loaded`, Unload keeps it with status `unloaded`, Change Path keeps it with
// status `loaded` and the new raw path), failures show the host's own words.
// Attach opens the shared dialog and submits `-XREF ATTACH "<name>" "<path>"
// ...`; success closes and resets it once the host accepted the command and a
// fresh loaded row exists, and failures keep the typed inputs and show the
// host's own words. Bind/Insert is a real row action too: it confirms,
// submits `-XREF BIND "<name>"` or `-XREF INSERT "<name>"` for the selected
// Bind Type, and succeeds when the host accepted the command and the target
// row is gone from the fresh rows; other refusals are the host's own words.
// Every listed action is live; there is no disabled placeholder list.
import React, { useCallback, useRef, useState } from 'react';
import { Icon } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { referenceRows } from '../references/references.ts';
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
import { XrefChangePathDialog } from '../references/XrefChangePathDialog.tsx';
import { useXrefChangePath } from '../references/use-xref-change-path.ts';
import { xrefChangePathRefusalKey } from '../references/xref-change-path.ts';
import { XrefAttachDialog } from '../references/XrefAttachDialog.tsx';
import { useXrefAttach } from '../references/use-xref-attach.ts';
import { xrefAttachRefusalKey } from '../references/xref-attach.ts';
import { XrefBindDialog } from '../references/XrefBindDialog.tsx';
import { useXrefBind } from '../references/use-xref-bind.ts';
import { xrefBindRefusalKey } from '../references/xref-bind.ts';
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
  changePathRefusalKey,
  bindRefusalKey,
  onFocus,
  onDetach,
  onReload,
  onUnload,
  onChangePath,
  onBind,
}: {
  readonly row: ReferenceRow;
  readonly focused: boolean;
  readonly detachRefusalKey: string | null;
  readonly reloadRefusalKey: string | null;
  readonly unloadRefusalKey: string | null;
  readonly changePathRefusalKey: string | null;
  readonly bindRefusalKey: string | null;
  readonly onFocus: () => void;
  readonly onDetach: () => void;
  readonly onReload: () => void;
  readonly onUnload: () => void;
  readonly onChangePath: () => void;
  readonly onBind: () => void;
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
  const changePathTitle = changePathRefusalKey === null
    ? t('references.action.change_path_name', { name: row.name })
    : t(changePathRefusalKey, { name: row.name });
  const bindTitle = bindRefusalKey === null
    ? t('references.action.bind_name', { name: row.name })
    : t(bindRefusalKey, { name: row.name });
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
          disabled={changePathRefusalKey !== null}
          title={changePathTitle}
          aria-label={t('references.action.change_path_name', { name: row.name })}
          onClick={() => { onFocus(); onChangePath(); }}
        >
          {t('references.action.change_path')}
        </button>
        <button
          type="button"
          className="quick-view__badge is-muted"
          disabled={bindRefusalKey !== null}
          title={bindTitle}
          aria-label={t('references.action.bind_name', { name: row.name })}
          onClick={() => { onFocus(); onBind(); }}
        >
          {t('references.action.bind')}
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
  const changePath = useXrefChangePath();
  const attach = useXrefAttach();
  const bind = useXrefBind();
  const actionBusy = attach.busy || detach.busy || reload.busy || unload.busy
    || changePath.busy || bind.busy;
  const attachRefusalKey = xrefAttachRefusalKey({
    documentOpen: shell.documentOpen,
    busy: actionBusy,
  });
  // Escape while a dialog is open closes only that dialog; the panel's own
  // Escape handling resumes once the dialog is gone.
  const panelClose = useCallback(() => {
    if (attach.phase !== 'idle') attach.closeAttach();
    else if (detach.target !== null) detach.closeDetach();
    else if (reload.target !== null) reload.closeReload();
    else if (unload.target !== null) unload.closeUnload();
    else if (changePath.target !== null) changePath.closeChangePath();
    else if (bind.target !== null) bind.closeBind();
    else onClose();
  }, [
    attach.phase, attach.closeAttach,
    detach.target, detach.closeDetach, reload.target, reload.closeReload,
    unload.target, unload.closeUnload, changePath.target, changePath.closeChangePath,
    bind.target, bind.closeBind, onClose,
  ]);
  const { panelRef } = useSurfacePanelFocus(panelClose);
  const [focusedKey, setFocusedKey] = useState<string | null>(null);
  const rows = referenceRows(shell.status);
  const changePathTarget = changePath.target;
  const changePathRow = changePathTarget === null
    ? null
    : rows.find(row => row.name === changePathTarget.name) ?? changePathTarget;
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
                  changePathRefusalKey={xrefChangePathRefusalKey(row, {
                    documentOpen: shell.documentOpen,
                    busy: actionBusy,
                  })}
                  bindRefusalKey={xrefBindRefusalKey(row, {
                    documentOpen: shell.documentOpen,
                    busy: actionBusy,
                  })}
                  onFocus={() => setFocusedKey(key)}
                  onDetach={() => detach.requestDetach(row)}
                  onReload={() => reload.requestReload(row)}
                  onUnload={() => unload.requestUnload(row)}
                  onChangePath={() => changePath.requestChangePath(row)}
                  onBind={() => bind.requestBind(row)}
                />
              );
            })}
          </ul>
        </div>
      )}
      <footer className="quick-view__foot">
        <p className="references__hint">{t('classicxref.refusal.note')}</p>
        <div className="references__meta">
          <button
            type="button"
            disabled={attachRefusalKey !== null}
            title={attachRefusalKey === null
              ? t('references.action.attach')
              : t(attachRefusalKey)}
            onClick={attach.requestAttach}
          >
            {t('references.action.attach')}
          </button>
        </div>
      </footer>
      {attach.phase !== 'idle' ? (
        <XrefAttachDialog
          phase={attach.phase}
          failure={attach.failure}
          pending={shell.pending}
          name={attach.name}
          path={attach.path}
          pathType={attach.pathType}
          overlay={attach.overlay}
          scaleX={attach.scaleX}
          scaleY={attach.scaleY}
          scaleZ={attach.scaleZ}
          uniformScale={attach.uniformScale}
          rotation={attach.rotation}
          insertX={attach.insertX}
          insertY={attach.insertY}
          insertZ={attach.insertZ}
          onNameChange={attach.setName}
          onPathChange={attach.setPath}
          onPathTypeChange={attach.setPathType}
          onOverlayChange={attach.setOverlay}
          onScaleXChange={attach.setScaleX}
          onScaleYChange={attach.setScaleY}
          onScaleZChange={attach.setScaleZ}
          onUniformScaleChange={attach.setUniformScale}
          onRotationChange={attach.setRotation}
          onInsertXChange={attach.setInsertX}
          onInsertYChange={attach.setInsertY}
          onInsertZChange={attach.setInsertZ}
          onConfirm={attach.confirmAttach}
          onClose={attach.closeAttach}
        />
      ) : null}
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
      {changePath.target !== null && changePath.phase !== 'idle' ? (
        <XrefChangePathDialog
          name={changePath.target.name}
          currentPath={changePathRow?.path ?? changePath.target.path}
          currentResolvedPath={changePathRow?.resolvedPath ?? null}
          newPath={changePath.newPath}
          pathRefusalKey={changePath.pathRefusalKey}
          phase={changePath.phase}
          failure={changePath.failure}
          command={changePath.command}
          pending={shell.pending}
          onNewPathChange={changePath.setNewPath}
          onConfirm={changePath.confirmChangePath}
          onClose={changePath.closeChangePath}
        />
      ) : null}
      {bind.target !== null && bind.phase !== 'idle' ? (
        <XrefBindDialog
          name={bind.target.name}
          bindType={bind.bindType}
          phase={bind.phase}
          failure={bind.failure}
          command={bind.command}
          pending={shell.pending}
          onTypeChange={bind.setBindType}
          onConfirm={bind.confirmBind}
          onClose={bind.closeBind}
        />
      ) : null}
    </aside>
  );
}
