// The Model Info > Components page: a read-only list of the drawing's real
// component definitions plus the shared Purge Unused entry.
//
// The page reads `cad_status.blocks` directly (the same projection the
// Components tray lists). Each row shows only the stored name and the real
// member count; unnamed definitions keep the neutral "Unnamed component"
// label, and a member count the host did not report reads as unavailable
// rather than a guessed zero. The three display toggles below the list have
// no backing store and stay disabled with a neutral title. Purge Unused opens
// the real Purge dialog through the shared command funnel: admission decides
// whether it can run, and the host owns every candidate and result.
import type { ReactNode } from 'react';
import { useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import { closeConceptModelInfoDialog } from './model-info-dialog.ts';
import { modelInfoComponents } from './model-info-components.ts';

function ComponentsGroup({
  t,
  children,
}: {
  readonly t: Translator;
  readonly children: ReactNode;
}) {
  return (
    <section
      className="concept-model-info__group"
      aria-label={t('concept.model_info.components.group')}
    >
      <h3 className="concept-model-info__group-title">
        {t('concept.model_info.components.group')}
      </h3>
      {children}
    </section>
  );
}

function DisabledViewCheck({
  labelKey,
  t,
}: {
  readonly labelKey: string;
  readonly t: Translator;
}) {
  const title = t('concept.model_info.unavailable');
  return (
    <label className="concept-model-info__check is-disabled" title={title}>
      <input type="checkbox" disabled />
      <span>{t(labelKey)}</span>
    </label>
  );
}

export function ConceptModelInfoComponentsPage({ t }: { readonly t: Translator }) {
  const shell = useShell();
  const status = shell.status;
  const view = modelInfoComponents({
    documentLabel: status?.documentLabel ?? null,
    loading: status?.loading === true,
    blocks: status?.blocks,
  });
  const unavailable = t('concept.model_info.unavailable');
  // Bare PURGE is the shared Purge dialog selector: the chrome answers it with
  // the real candidate read and the dialog submits typed `PURGE <KIND> ...`
  // lines through the one command funnel. Admission decides whether it can run
  // right now (an open, idle document); the host stays the authority for every
  // candidate and result, so this page never reports a purge itself.
  const purgeAdmitted = shell.canCommand('PURGE');
  const purgeTitle = purgeAdmitted
    ? t('concept.model_info.components.purge_hint')
    : t(
      status?.documentLabel
        ? 'concept.model_info.unavailable'
        : 'units_dialog.no_document',
    );

  function runPurge(): void {
    if (!shell.canCommand('PURGE')) return;
    // The Purge dialog is its own chrome surface. Closing this window first
    // leaves the real dialog unobstructed instead of stacking two overlays.
    closeConceptModelInfoDialog();
    shell.runCommand('PURGE');
  }

  const message =
    view.state === 'loading'
      ? t('concept.model_info.components.loading')
      : view.state === 'no-document'
        ? t('concept.model_info.components.no_document')
        : view.state === 'unavailable'
          ? t('concept.model_info.components.unavailable')
          : view.state === 'empty'
            ? t('concept.model_info.components.empty')
            : null;

  return (
    <>
      {message !== null ? <p className="concept-model-info__empty">{message}</p> : null}
      <ComponentsGroup t={t}>
        {view.state === 'rows' ? (
          <>
            <p className="concept-model-info__components-total">
              {t('concept.model_info.components.total', { count: view.total })}
            </p>
            <ul
              className="concept-model-info__list concept-model-info__components-list"
              aria-label={t('concept.model_info.components.list_label')}
            >
              {view.rows.map(row => {
                const displayName = row.name ?? t('concept.model_info.components.unnamed');
                const members = row.memberCount === null
                  ? unavailable
                  : t('concept.model_info.components.members', { count: row.memberCount });
                return (
                  <li key={row.id} className="concept-model-info__components-row">
                    <span className="concept-model-info__components-name" title={displayName}>
                      {displayName}
                    </span>
                    <span className="concept-model-info__components-members">{members}</span>
                  </li>
                );
              })}
            </ul>
            <p className="concept-model-info__components-note">
              {t('concept.model_info.components.read_only')}
            </p>
          </>
        ) : null}
        <div className="concept-model-info__row concept-model-info__row--stacked">
          <DisabledViewCheck labelKey="concept.model_info.components.hide_rest" t={t} />
          <DisabledViewCheck labelKey="concept.model_info.components.hide_similar" t={t} />
          <DisabledViewCheck labelKey="concept.model_info.components.show_axes" t={t} />
        </div>
        <div className="concept-model-info__button-row">
          <button
            type="button"
            className="concept-model-info__button"
            disabled={!purgeAdmitted}
            title={purgeTitle}
            onClick={runPurge}
          >
            {t('concept.model_info.components.purge')}
          </button>
        </div>
      </ComponentsGroup>
    </>
  );
}
