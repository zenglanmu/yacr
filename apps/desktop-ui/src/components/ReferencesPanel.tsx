// References panel: the external references the host reports in
// `cad_status.references`. It is a floating palette window on the desktop and a
// bottom sheet on the compact layout (same component, same host rows). `RESOURCES`,
// `XREF` and `EXTERNALREFERENCES` open this one panel; `EXTERNALREFERENCESCLOSE`
// (and the panel's own close control) closes it. The classic panel reads the same
// `referenceRows` projection, so all entry points share one data source.
//
// Every row is the host's: name, attachment kind (the real `overlay` field),
// status, stored path, resolved path (only when it really resolved), optional
// host-reported size, stable reason code and depth. The xref table is import-time
// (builder-only) with no write API, so attach/detach/reload/unload/bind/change
// path stay disabled and say why; no action is faked.
import React from 'react';
import { Icon } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { REFERENCE_ACTIONS, referenceRows } from '../references/references.ts';
import type { ReferenceRow } from '../references/references.ts';

/** The panel's `variant`: the desktop window, or the modal compact sheet. */
export type ReferencesPanelVariant = 'window' | 'floating';

export interface ReferencesPanelProps {
  readonly variant?: ReferencesPanelVariant;
}

function ReferenceCard({ row }: { readonly row: ReferenceRow }) {
  const { t } = useI18n();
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
  const close = () => shell.setReferencesOpen(false);
  const floating = variant === 'floating';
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
              <ReferenceCard key={`${row.name}:${row.path}:${index}`} row={row} />
            ))}
          </ul>
        )}
      </div>
      <footer className="references__foot">
        <p className="references__hint">{t('references.actions.note')}</p>
        <div className="references__meta references__actions">
          {REFERENCE_ACTIONS.map(action => (
            <button
              key={action.id}
              type="button"
              disabled
              title={t(action.refusalKey)}
            >
              {t(action.labelKey)}
            </button>
          ))}
        </div>
      </footer>
    </section>
  );
}
