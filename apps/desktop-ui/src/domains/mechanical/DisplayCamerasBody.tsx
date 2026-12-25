// The mechanical DisplayManager's Cameras page.
//
// The rows are the document's real saved named views read from
// `cad_status.views[]` (`tables/views.json`): name, 2D/3D kind, drawing space
// and the stored camera's read-only eye/target summary. Saving, restoring and
// deleting reuse the shared named-view action controller, which sends the
// existing quoted `VIEW SAVE/RESTORE/DELETE "<name>"` lines through the one
// command funnel and waits for the host's fresh status before reporting success
// or the host's own failure words. No camera object is created or edited here:
// a row only sets the current view, saves the current display under a name or
// deletes a saved view. No command token, IPC call or storage key is added.
import React, { useEffect, useState } from 'react';
import { Icon } from '../../icons.tsx';
import { Button } from '../../components/primitives.tsx';
import { useI18n, useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import {
  namedViewNameErrorKey,
  namedViewPointText,
  namedViewSpaceKey,
  namedViewSuccessKey,
} from '../../cad/named-views.ts';
import type { NamedViewActionFailure } from '../../cad/named-views.ts';
import { useNamedViewActionController } from '../../cad/use-named-view-actions.ts';
import type { CadViewStatus } from '../../cad/cad-status.ts';

/** The failure sentence: a host refusal verbatim, or a local catalog key. */
function failureText(failure: NamedViewActionFailure | null, t: Translator): string | null {
  if (failure === null) return null;
  if (failure.kind === 'host') {
    return t('named_views.error.failed', { reason: failure.detail });
  }
  return t(failure.key, { ...failure.params });
}

export function DisplayCamerasBody() {
  const { t } = useI18n();
  const shell = useShell();
  const views: readonly CadViewStatus[] = shell.status?.views ?? [];
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;
  const controller = useNamedViewActionController();
  const [name, setName] = useState('');
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const busy = controller.busy;
  const outcome = controller.outcome;
  const outcomeId = outcome?.id ?? 0;
  const nameErrorKey = namedViewNameErrorKey(name);
  const failure = outcome !== null && outcome.phase === 'failed' ? outcome.failure : null;
  const errorText = failureText(failure, t);
  const notice = outcome !== null && outcome.phase === 'succeeded'
    ? t(namedViewSuccessKey(outcome.action), { name: outcome.targetName })
    : null;

  // Success side effects only: a saved view clears the name field. A failure
  // leaves the typed name in place so it can be corrected and retried.
  useEffect(() => {
    if (outcome !== null && outcome.phase === 'succeeded' && outcome.action === 'save') {
      setName('');
    }
  }, [outcomeId]);

  // A pending delete confirmation disappears when the row leaves the fresh
  // status list (for example after a delete succeeded or a document changed).
  useEffect(() => {
    if (confirmDelete !== null && !views.some(view => view.name === confirmDelete)) {
      setConfirmDelete(null);
    }
  }, [views, confirmDelete]);

  function saveCurrent(): void {
    if (busy || !hasDocument || nameErrorKey !== null) return;
    controller.clearOutcome();
    controller.submit('save', name);
  }

  function restoreView(viewName: string): void {
    if (busy || !hasDocument) return;
    controller.clearOutcome();
    controller.submit('restore', viewName);
  }

  function requestDelete(viewName: string): void {
    if (busy || !hasDocument) return;
    controller.clearOutcome();
    setConfirmDelete(viewName);
  }

  function confirmDeleteView(): void {
    if (confirmDelete === null || busy || !hasDocument) return;
    const target = confirmDelete;
    setConfirmDelete(null);
    controller.clearOutcome();
    controller.submit('delete', target);
  }

  return (
    <div className="sw-display-manager__cameras">
      <div className="sw-cameras__save">
        <label className="sw-cameras__save-label" htmlFor="sw-cameras-save-name">
          {t('mechanical.cameras.name_label')}
        </label>
        <input
          id="sw-cameras-save-name"
          className="sw-cameras__input"
          type="text"
          value={name}
          autoComplete="off"
          spellCheck={false}
          placeholder={t('mechanical.cameras.name_placeholder')}
          disabled={busy || !hasDocument}
          aria-invalid={(name.length > 0 && nameErrorKey !== null) || undefined}
          onChange={event => {
            setName(event.target.value);
            controller.clearOutcome();
          }}
          onKeyDown={event => {
            if (event.key !== 'Enter') return;
            event.preventDefault();
            saveCurrent();
          }}
        />
        <Button
          size="xs"
          icon="save"
          iconSize={13}
          disabled={busy || !hasDocument || nameErrorKey !== null}
          title={!hasDocument
            ? t('named_views.no_document')
            : busy
              ? t('named_views.pending.busy')
              : nameErrorKey === null ? undefined : t(nameErrorKey)}
          onClick={saveCurrent}
        >
          {t('mechanical.cameras.save')}
        </Button>
      </div>
      {name.length > 0 && nameErrorKey !== null ? (
        <p className="sw-cameras__error" role="alert">{t(nameErrorKey)}</p>
      ) : null}
      {errorText !== null ? (
        <p className="sw-cameras__error" role="alert">{errorText}</p>
      ) : null}
      {notice !== null ? (
        <p className="sw-cameras__notice" role="status">{notice}</p>
      ) : null}
      {!hasDocument ? (
        <p className="sw-cameras__empty" data-empty="no-document">{t('named_views.no_document')}</p>
      ) : views.length === 0 ? (
        <p className="sw-cameras__empty" data-empty="no-views">{t('mechanical.cameras.empty')}</p>
      ) : (
        <ul className="sw-cameras__list" aria-label={t('mechanical.cameras.list_label')}>
          {views.map(view => {
            const camera = view.camera ?? null;
            const rowNameError = namedViewNameErrorKey(view.name);
            const rowDisabled = busy || !hasDocument || rowNameError !== null;
            const rowTitle = !hasDocument
              ? t('named_views.no_document')
              : busy
                ? t('named_views.pending.busy')
                : rowNameError === null ? undefined : t(rowNameError);
            const cameraSummary = camera === null
              ? t('mechanical.cameras.no_camera')
              : t('mechanical.cameras.camera_summary', {
                eye: namedViewPointText(camera.eye),
                target: namedViewPointText(camera.target),
              });
            return (
              <li key={view.name} className="sw-cameras__row">
                <div className="sw-cameras__main">
                  <span className="sw-cameras__name" title={view.name}>
                    <Icon name="view" size={12} />
                    {view.name}
                  </span>
                  <span className="sw-cameras__meta">
                    <span>{t(view.is3d ? 'named_views.kind.3d' : 'named_views.kind.2d')}</span>
                    <span>{t(namedViewSpaceKey(view.space))}</span>
                    {camera !== null ? (
                      <span>
                        {t(camera.projection === 'perspective'
                          ? 'named_views.projection.perspective'
                          : 'named_views.projection.orthographic')}
                      </span>
                    ) : null}
                  </span>
                  <span className="sw-cameras__camera" title={cameraSummary}>{cameraSummary}</span>
                </div>
                <div className="sw-cameras__actions">
                  <Button
                    size="xs"
                    icon="check"
                    iconSize={13}
                    disabled={rowDisabled}
                    title={rowTitle}
                    onClick={() => restoreView(view.name)}
                  >
                    {t('named_views.set_current')}
                  </Button>
                  <Button
                    size="xs"
                    icon="trash"
                    iconSize={13}
                    disabled={rowDisabled}
                    title={rowTitle}
                    onClick={() => requestDelete(view.name)}
                  >
                    {t('named_views.delete')}
                  </Button>
                </div>
                {confirmDelete === view.name ? (
                  <div className="sw-cameras__confirm" role="alert">
                    <span>{t('named_views.delete_confirm', { name: view.name })}</span>
                    <Button
                      size="xs"
                      variant="solid"
                      icon="trash"
                      iconSize={13}
                      disabled={busy}
                      onClick={confirmDeleteView}
                    >
                      {t('named_views.delete')}
                    </Button>
                    <Button size="xs" disabled={busy} onClick={() => setConfirmDelete(null)}>
                      {t('dialog.options.cancel')}
                    </Button>
                  </div>
                ) : null}
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
