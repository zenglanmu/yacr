// The Preferences window chrome: title bar, category sidebar and footer.
//
// These blocks are presentational only. The window owns the dialog state, the
// draft, the focus refs and every confirm/cancel/select action, and passes the
// callbacks down here so the chrome never reaches into a store or the host.
import React from 'react';
import { Icon } from '../../icons.tsx';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesPageId } from './preferences-dialog.ts';

export function ConceptPreferencesTitleBar({
  t,
  busy,
  onClose,
}: {
  readonly t: Translator;
  readonly busy: boolean;
  readonly onClose: () => void;
}) {
  return (
    <header className="concept-preferences__titlebar">
      <span className="concept-preferences__title-icon" aria-hidden="true">
        <Icon name="app" size={16} />
      </span>
      <h2 id="concept-preferences-title" className="concept-preferences__title">
        {t('concept.preferences.title')}
      </h2>
      <button
        type="button"
        className="concept-preferences__close-x"
        aria-label={t('concept.preferences.close')}
        title={t('concept.preferences.close')}
        onClick={onClose}
        disabled={busy}
      >
        <Icon name="close" size={14} />
      </button>
    </header>
  );
}

export function ConceptPreferencesSidebar({
  t,
  pages,
  page,
  onPageRef,
  onSelect,
  onKeyDown,
}: {
  readonly t: Translator;
  readonly pages: readonly {
    readonly id: ConceptPreferencesPageId;
    readonly labelKey: string;
    readonly tall: boolean;
  }[];
  readonly page: ConceptPreferencesPageId;
  readonly onPageRef: (page: ConceptPreferencesPageId, node: HTMLButtonElement | null) => void;
  readonly onSelect: (page: ConceptPreferencesPageId) => void;
  readonly onKeyDown: (event: React.KeyboardEvent<HTMLButtonElement>, page: ConceptPreferencesPageId) => void;
}) {
  return (
    <nav className="concept-preferences__sidebar" aria-label={t('concept.preferences.pages_label')}>
      {pages.map(entry => (
        <button
          key={entry.id}
          ref={node => { onPageRef(entry.id, node); }}
          type="button"
          className={`concept-preferences__page${page === entry.id ? ' is-selected' : ''}`}
          aria-current={page === entry.id ? 'page' : undefined}
          onClick={() => onSelect(entry.id)}
          onKeyDown={event => onKeyDown(event, entry.id)}
        >
          {t(entry.labelKey)}
        </button>
      ))}
    </nav>
  );
}

export function ConceptPreferencesFooter({
  t,
  busy,
  onConfirm,
  onCancel,
}: {
  readonly t: Translator;
  readonly busy: boolean;
  readonly onConfirm: () => void;
  readonly onCancel: () => void;
}) {
  return (
    <footer className="concept-preferences__footer">
      <button
        type="button"
        className="concept-preferences__button concept-preferences__button--default"
        onClick={onConfirm}
        disabled={busy}
      >
        {t('concept.preferences.ok')}
      </button>
      <button
        type="button"
        className="concept-preferences__button concept-preferences__button--cancel"
        onClick={onCancel}
        disabled={busy}
      >
        {t('concept.preferences.cancel')}
      </button>
    </footer>
  );
}
