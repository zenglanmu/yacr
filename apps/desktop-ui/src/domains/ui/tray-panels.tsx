// Match Photo and Overlays tray bodies, split out of `DomainTray.tsx` for the
// file-size gate. Both are host-read-backed; neither read writes anything.
// Materials lives in its own panel module and Outliner in its own; both are
// re-exported here so the shared `Body` dispatcher's import stays stable.

import { useEffect, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { readMatchPhoto, readOverlays } from '../concept/panels.ts';
import type { MatchPhotoAnswer, OverlaysAnswer } from '../concept/panels.ts';
import '../concept/concept-utility-panels.css';

/**
 * The Match Photo panel.
 *
 * Photo matching is not modeled: the host read reports `modeled: false` with a
 * stable reason, and the action dispatches `MATCHPHOTO`, whose refusal names the
 * same missing model. The panel never shows a fake photo list.
 */
export function MatchPhotoBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const [state, setState] = useState<{
    phase: 'ready' | 'loading' | 'error';
    answer: MatchPhotoAnswer | null;
    reason: string;
  }>({ phase: 'ready', answer: null, reason: '' });
  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readMatchPhoto(invoke)
      .then(answer => {
        if (live) setState({ phase: 'ready', answer, reason: '' });
      })
      .catch((error: unknown) => {
        if (!live) return;
        const reason = error instanceof Error ? error.message : String(error);
        setState(previous => ({ phase: 'error', answer: previous.answer, reason }));
      });
    return () => { live = false; };
  }, [documentLabel]);
  if (documentLabel === null) {
    return (
      <div className="concept-utility concept-matchphoto" data-state="empty">
        <p className="concept-utility__empty">{t('concept.panels.no_document')}</p>
      </div>
    );
  }
  const status = state.answer !== null && !state.answer.modeled ? state.answer : null;
  return (
    <div className="concept-utility concept-matchphoto">
      <p className="concept-utility__hint">{t('concept.match_photo.hint')}</p>
      {state.phase === 'error' ? (
        <p className="concept-utility__alert" role="alert">
          {t('concept.match_photo.error', { reason: state.reason })}
        </p>
      ) : null}
      {status !== null || (state.phase === 'loading' && state.answer === null) ? (
        <section className="concept-utility__group">
          <h3 className="concept-utility__section-title">{t('concept.match_photo.status')}</h3>
          {status !== null ? (
            <p className="concept-utility__status" role="status">
              {status.reason !== '' ? status.reason : t('concept.match_photo.hint')}
            </p>
          ) : (
            <p className="concept-utility__hint">{t('concept.panels.loading')}</p>
          )}
        </section>
      ) : null}
      <div className="concept-utility__actions">
        <button
          type="button"
          className="concept-panel__action"
          onClick={() => shell.runCommand('MATCHPHOTO')}
        >
          {t('concept.match_photo.action')}
        </button>
      </div>
    </div>
  );
}

/**
 * The Overlays panel.
 *
 * The rows are the renderer-owned overlay channels this build really draws, with
 * their current on/off state. There is no user-managed overlay definition model,
 * so the management action dispatches `OVERLAYS`, whose refusal says so.
 */
export function OverlaysBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const [state, setState] = useState<{
    phase: 'ready' | 'loading' | 'error';
    answer: OverlaysAnswer | null;
    reason: string;
  }>({ phase: 'ready', answer: null, reason: '' });
  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readOverlays(invoke)
      .then(answer => {
        if (live) setState({ phase: 'ready', answer, reason: '' });
      })
      .catch((error: unknown) => {
        if (!live) return;
        const reason = error instanceof Error ? error.message : String(error);
        setState(previous => ({ phase: 'error', answer: previous.answer, reason }));
      });
    return () => { live = false; };
  }, [documentLabel]);
  if (documentLabel === null) {
    return (
      <div className="concept-utility concept-overlays" data-state="empty">
        <p className="concept-utility__empty">{t('concept.panels.no_document')}</p>
      </div>
    );
  }
  const rows = state.answer?.rows ?? [];
  return (
    <div className="concept-utility concept-overlays">
      <p className="concept-utility__hint">{t('concept.overlays.hint')}</p>
      {state.phase === 'error' ? (
        <p className="concept-utility__alert" role="alert">
          {t('concept.overlays.error', { reason: state.reason })}
        </p>
      ) : null}
      <section className="concept-utility__group">
        <h3 className="concept-utility__section-title">{t('concept.overlays.channels')}</h3>
        {rows.length === 0 && state.phase !== 'error' ? (
          <p className="concept-utility__hint">
            {state.phase === 'loading' ? t('concept.panels.loading') : t('concept.overlays.empty')}
          </p>
        ) : null}
        {rows.length > 0 ? (
          <ul className="concept-rows">
            {rows.map(row => (
              <li key={row.key}>
                <span className="concept-rows__label">{t(`concept.overlays.row.${row.key}`)}</span>
                <span className="concept-rows__value" data-active={row.active ? 'true' : 'false'}>
                  {t(row.active ? 'concept.overlays.on' : 'concept.overlays.off')}
                </span>
              </li>
            ))}
          </ul>
        ) : null}
      </section>
      <div className="concept-utility__actions">
        <button
          type="button"
          className="concept-panel__action"
          onClick={() => shell.runCommand('OVERLAYS')}
        >
          {t('concept.overlays.manage')}
        </button>
      </div>
    </div>
  );
}

// Materials and the Outliner body live in their own modules (the Outliner is
// the largest of the four).
export { MaterialsBody } from '../concept/MaterialsPanel.tsx';
export { OutlinerBody } from './outliner-body.tsx';
