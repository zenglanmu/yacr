// Preferences > Workspace: tool palette display options, toolbar visibility and
// the real navigation/ViewCube visibility switches.
//
// "Use large tool buttons" stays in the staged draft: OK commits it and
// Cancel discards it. The Getting Started and Large Tool Set checkboxes write
// the shared toolbar-prefs store immediately (the same writer the Toolbars
// window uses) and read it through `useSyncExternalStore`, so hiding from
// either window and Reset Workspace update both surfaces at once.
//
// The navigation-bar and 2D/3D ViewCube switches are real root settings in
// the same staged draft as the other Preferences pages: they are read from
// `cad_settings`, written through the shared OK path and disabled with the
// neutral unavailable title when the host does not report the key.
//
// The interface-theme select reads the real root `theme` (`dark`/`light`) from
// the same snapshot. It stages the choice in the draft; OK writes the changed
// key and the host confirms it before the interface switches.
import React, { useSyncExternalStore } from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import { THEME_SETTING_CHOICES } from './preferences-draft.ts';
import {
  conceptToolbarPrefsSnapshot,
  setConceptToolbarVisible,
  subscribeConceptToolbarPrefs,
} from './toolbar-prefs.ts';

function unavailable(t: Translator): string {
  return t('concept.preferences.unavailable');
}

export function ConceptWorkspacePage({
  t,
  draft,
  busy,
  settingsReady,
  onLargeToolIcons,
  onTheme,
  onNavbarVisible,
  onViewCubeIn2d,
  onViewCubeIn3d,
  onReset,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onLargeToolIcons: (value: boolean) => void;
  readonly onTheme: (value: string) => void;
  readonly onNavbarVisible: (value: boolean) => void;
  readonly onViewCubeIn2d: (value: boolean) => void;
  readonly onViewCubeIn3d: (value: boolean) => void;
  readonly onReset: () => void;
}) {
  const prefs = useSyncExternalStore(
    subscribeConceptToolbarPrefs,
    conceptToolbarPrefsSnapshot,
    conceptToolbarPrefsSnapshot,
  );
  const gettingStartedVisible = !prefs.hidden.includes('gettingStarted');
  const largeToolSetVisible = !prefs.hidden.includes('largeToolSet');
  const themeAvailable = settingsReady && draft.theme !== null;
  const navbarAvailable = settingsReady && draft.navbarVisible !== null;
  const viewCube2dAvailable = settingsReady && draft.viewCubeIn2d !== null;
  const viewCube3dAvailable = settingsReady && draft.viewCubeIn3d !== null;
  const themeTitle = themeAvailable ? t('options.help.theme') : unavailable(t);
  const navbarTitle = navbarAvailable
    ? t('concept.preferences.workspace.show_navbar')
    : unavailable(t);
  const viewCube2dTitle = viewCube2dAvailable
    ? t('concept.preferences.workspace.show_viewcube_2d')
    : unavailable(t);
  const viewCube3dTitle = viewCube3dAvailable
    ? t('concept.preferences.workspace.show_viewcube_3d')
    : unavailable(t);
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.styles.theme')}</h3>
        <div className="concept-preferences__row">
          <label
            htmlFor="concept-preferences-theme"
            className={`concept-preferences__label${themeAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={themeTitle}
          >
            {t('options.field.theme')}
          </label>
          <select
            id="concept-preferences-theme"
            className="concept-preferences__select"
            aria-label={t('options.field.theme')}
            value={draft.theme ?? ''}
            disabled={!themeAvailable || busy}
            title={themeTitle}
            onChange={event => onTheme(event.target.value)}
          >
            {draft.theme === null && (
              <option value="" disabled>{t('concept.preferences.unavailable')}</option>
            )}
            {THEME_SETTING_CHOICES.map(choice => (
              <option key={choice} value={choice}>{t(`options.theme.${choice}`)}</option>
            ))}
          </select>
        </div>
        {themeAvailable && (
          <p className="concept-preferences__hint">{t('options.help.theme')}</p>
        )}
      </section>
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
        <h3 className="concept-preferences__group-title">{t('concept.preferences.workspace.navigation_section')}</h3>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-show-navbar"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.navbarVisible === true}
            disabled={!navbarAvailable || busy}
            title={navbarTitle}
            onChange={event => onNavbarVisible(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-show-navbar"
            className={`concept-preferences__label${navbarAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={navbarTitle}
          >
            {t('concept.preferences.workspace.show_navbar')}
          </label>
        </div>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-show-viewcube-2d"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.viewCubeIn2d === true}
            disabled={!viewCube2dAvailable || busy}
            title={viewCube2dTitle}
            onChange={event => onViewCubeIn2d(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-show-viewcube-2d"
            className={`concept-preferences__label${viewCube2dAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={viewCube2dTitle}
          >
            {t('concept.preferences.workspace.show_viewcube_2d')}
          </label>
        </div>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-show-viewcube-3d"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.viewCubeIn3d === true}
            disabled={!viewCube3dAvailable || busy}
            title={viewCube3dTitle}
            onChange={event => onViewCubeIn3d(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-show-viewcube-3d"
            className={`concept-preferences__label${viewCube3dAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={viewCube3dTitle}
          >
            {t('concept.preferences.workspace.show_viewcube_3d')}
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
