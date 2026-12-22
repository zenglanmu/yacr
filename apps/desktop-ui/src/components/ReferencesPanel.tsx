// References panel: the external references the host reports in
// `cad_status.references`. It is a floating palette window on the desktop and a
// bottom sheet on the compact layout (same component, same host rows). `RESOURCES`,
// `XREF` and `EXTERNALREFERENCES` open this one panel; `EXTERNALREFERENCESCLOSE`
// (and the panel's own close control) closes it. The classic panel reads the same
// `referenceRows` projection, so all entry points share one data source.
//
// Every row is the host's: name, attachment kind (the real `overlay` field),
// status, stored path, resolved path (only when it really resolved), optional
// host-reported size, stable reason code and depth. Detach, Reload, Unload and
// Change Path are live on eligible rows: each asks for confirmation, submits
// `-XREF DETACH "<name>"`, `-XREF RELOAD "<name>"`, `-XREF UNLOAD "<name>"` or
// `-XREF PATH "<name>" "<newpath>"` through the one command funnel, and reports
// the host's answer (Detach succeeds when the host's refreshed rows drop the
// name; Reload succeeds when this command was accepted and the refreshed row is
// present with status `loaded`; Unload succeeds when the host's refreshed row
// is still present with status `unloaded`; Change Path succeeds when this
// command was accepted and the refreshed row is still present with status
// `loaded` and the new raw path; refusals are shown in the host's own words).
// Attach opens a dialog and submits `-XREF ATTACH "<name>" "<path>" ...`; it
// succeeds only after the host accepted the command and a fresh row with the
// name is present with status `loaded`, and the dialog closes and resets then.
// Bind/Insert is offered on eligible loaded top-level rows: it confirms,
// submits `-XREF BIND "<name>"` or `-XREF INSERT "<name>"` for the selected
// Bind Type, and succeeds when the host accepted the command and the target
// row is gone from the fresh rows; all other refusals are shown in the host's
// own words. No action is faked.
import React from 'react';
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

/** The panel's `variant`: the desktop window, or the modal compact sheet. */
export type ReferencesPanelVariant = 'window' | 'floating';

export interface ReferencesPanelProps {
  readonly variant?: ReferencesPanelVariant;
}

function ReferenceCard({
  row,
  detachRefusalKey,
  onDetach,
  reloadRefusalKey,
  onReload,
  unloadRefusalKey,
  onUnload,
  changePathRefusalKey,
  onChangePath,
  bindRefusalKey,
  onBind,
}: {
  readonly row: ReferenceRow;
  readonly detachRefusalKey: string | null;
  readonly onDetach: () => void;
  readonly reloadRefusalKey: string | null;
  readonly onReload: () => void;
  readonly unloadRefusalKey: string | null;
  readonly onUnload: () => void;
  readonly changePathRefusalKey: string | null;
  readonly onChangePath: () => void;
  readonly bindRefusalKey: string | null;
  readonly onBind: () => void;
}) {
  const { t } = useI18n();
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
    <li className={`references__row is-${row.tone}`} data-status={row.status} data-kind={row.kind}>
      <div className="references__head">
        <span className="references__name" title={row.name}>{row.name}</span>
        <span
          className={`references__badge is-${row.tone}`}
          title={t('references.label.status')}
        >
          {t(row.statusKey)}
        </span>
        <button
          type="button"
          className="references__row-action"
          disabled={detachRefusalKey !== null}
          title={detachTitle}
          aria-label={t('references.action.detach_name', { name: row.name })}
          onClick={onDetach}
        >
          {t('references.action.detach')}
        </button>
        <button
          type="button"
          className="references__row-action"
          disabled={reloadRefusalKey !== null}
          title={reloadTitle}
          aria-label={t('references.action.reload_name', { name: row.name })}
          onClick={onReload}
        >
          {t('references.action.reload')}
        </button>
        <button
          type="button"
          className="references__row-action"
          disabled={unloadRefusalKey !== null}
          title={unloadTitle}
          aria-label={t('references.action.unload_name', { name: row.name })}
          onClick={onUnload}
        >
          {t('references.action.unload')}
        </button>
        <button
          type="button"
          className="references__row-action"
          disabled={changePathRefusalKey !== null}
          title={changePathTitle}
          aria-label={t('references.action.change_path_name', { name: row.name })}
          onClick={onChangePath}
        >
          {t('references.action.change_path')}
        </button>
        <button
          type="button"
          className="references__row-action"
          disabled={bindRefusalKey !== null}
          title={bindTitle}
          aria-label={t('references.action.bind_name', { name: row.name })}
          onClick={onBind}
        >
          {t('references.action.bind')}
        </button>
      </div>
      <div className="references__field">
        <span className="references__label">{t('references.label.kind')}</span>
        <span className="references__kind">{t(row.kindKey)}</span>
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
      {row.size === null ? null : (
        <div className="references__field">
          <span className="references__label">{t('references.label.size')}</span>
          <code className="references__size" title={t('references.label.size')}>{row.size}</code>
        </div>
      )}
      {row.reasonCode === null ? null : (
        <div className="references__field">
          <span className="references__label">{t('references.label.reason')}</span>
          <code className="references__reason">{row.reasonCode}</code>
        </div>
      )}
      {row.hintKey === null ? null : (
        <p className="references__hint">{t(row.hintKey)}</p>
      )}
      <p className="references__meta">
        <span>{t('references.depth', { depth: row.depth })}</span>
      </p>
    </li>
  );
}

export function ReferencesPanel({ variant = 'window' }: ReferencesPanelProps) {
  const { t } = useI18n();
  const shell = useShell();
  const rows = referenceRows(shell.status);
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
  const close = () => shell.setReferencesOpen(false);
  const floating = variant === 'floating';
  const changePathTarget = changePath.target;
  const changePathRow = changePathTarget === null
    ? null
    : rows.find(row => row.name === changePathTarget.name) ?? changePathTarget;
  return (
    <section
      className={['palette', 'references', floating ? 'references--floating' : ''].filter(Boolean).join(' ')}
      aria-label={t('resources.references')}
      role={floating ? 'dialog' : undefined}
      aria-modal={floating ? true : undefined}
    >
      <header className="palette__head">
        <h2><Icon name="reference" size={15} />{t('resources.references')}</h2>
        <IconButton icon="close" size="xs" label={t('resources.close')} onClick={close} />
      </header>
      <div className="palette__body references__body">
        {rows.length === 0 ? <p className="palette__empty">{t('resources.references.none')}</p> : (
          <ul className="references__list">
            {rows.map((row, index) => (
              <ReferenceCard
                key={`${row.name}:${row.path}:${index}`}
                row={row}
                detachRefusalKey={xrefDetachRefusalKey(row, {
                  documentOpen: shell.documentOpen,
                  busy: actionBusy,
                })}
                onDetach={() => detach.requestDetach(row)}
                reloadRefusalKey={xrefReloadRefusalKey(row, {
                  documentOpen: shell.documentOpen,
                  busy: actionBusy,
                })}
                onReload={() => reload.requestReload(row)}
                unloadRefusalKey={xrefUnloadRefusalKey(row, {
                  documentOpen: shell.documentOpen,
                  busy: actionBusy,
                })}
                onUnload={() => unload.requestUnload(row)}
                changePathRefusalKey={xrefChangePathRefusalKey(row, {
                  documentOpen: shell.documentOpen,
                  busy: actionBusy,
                })}
                onChangePath={() => changePath.requestChangePath(row)}
                bindRefusalKey={xrefBindRefusalKey(row, {
                  documentOpen: shell.documentOpen,
                  busy: actionBusy,
                })}
                onBind={() => bind.requestBind(row)}
              />
            ))}
          </ul>
        )}
      </div>
      <footer className="references__foot">
        <p className="references__hint">{t('references.actions.note')}</p>
        <div className="references__meta references__actions">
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
    </section>
  );
}
