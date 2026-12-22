// Preferences > Workspace: tool palette display options and toolbar visibility.
//
// "Use large tool buttons" stays in the staged draft: OK commits it and
// Cancel discards it. The Getting Started and Large Tool Set checkboxes write
// the shared toolbar-prefs store immediately (the same writer the Toolbars
// window uses) and read it through `useSyncExternalStore`, so hiding from
// either window and Reset Workspace update both surfaces at once.
import React, { useSyncExternalStore } from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import {
  conceptToolbarPrefsSnapshot,
  setConceptToolbarVisible,
  subscribeConceptToolbarPrefs,
} from './toolbar-prefs.ts';

export function ConceptWorkspacePage({
  t,
  draft,
  onLargeToolIcons,
  onReset,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly onLargeToolIcons: (value: boolean) => void;
  readonly onReset: () => void;
}) {
  const prefs = useSyncExternalStore(
    subscribeConceptToolbarPrefs,
    conceptToolbarPrefsSnapshot,
    conceptToolbarPrefsSnapshot,
  );
  const gettingStartedVisible = !prefs.hidden.includes('gettingStarted');
  const largeToolSetVisible = !prefs.hidden.includes('largeToolSet');
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.workspace.options')}</h3>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-large-tool-buttons"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.largeToolIcons}
            onChange={event => onLargeToolIcons(event.target.checked)}
          />
          <label htmlFor="concept-preferences-large-tool-buttons" className="concept-preferences__label">
            {t('concept.preferences.workspace.large_tool_buttons')}
          </label>
        </div>
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.workspace.toolbars_section')}</h3>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-show-getting-started"
            type="checkbox"
            className="concept-preferences__check"
            checked={gettingStartedVisible}
            onChange={event => setConceptToolbarVisible('gettingStarted', event.target.checked)}
          />
          <label htmlFor="concept-preferences-show-getting-started" className="concept-preferences__label">
            {t('concept.preferences.workspace.show_getting_started')}
          </label>
        </div>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-show-large-tool-set"
            type="checkbox"
            className="concept-preferences__check"
            checked={largeToolSetVisible}
            onChange={event => setConceptToolbarVisible('largeToolSet', event.target.checked)}
          />
          <label htmlFor="concept-preferences-show-large-tool-set" className="concept-preferences__label">
            {t('concept.preferences.workspace.show_large_tool_set')}
          </label>
        </div>
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.workspace.reset_section')}</h3>
        <div className="concept-preferences__row concept-preferences__row--flush">
          <button type="button" className="concept-preferences__button" onClick={onReset}>
            {t('concept.preferences.workspace.reset_workspace')}
          </button>
        </div>
      </section>
    </div>
  );
}
