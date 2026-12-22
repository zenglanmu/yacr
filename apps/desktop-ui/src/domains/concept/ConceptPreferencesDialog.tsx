// The concept profile's Preferences window.
//
// The category sidebar follows the documented category order. General edits the
// real `recoveryInterval` seconds (auto-save recovery snapshots), Compatibility
// edits the real boolean `zoomWheel`, and Workspace edits the local toolbar
// preferences. The settings values are read from `cad_settings` on open into a
// local draft; OK writes each changed real key through `cad_set_setting` and
// only closes after the host confirms the read-back. Cancel, the title-bar X
// and a backdrop click discard the draft. Reset Workspace is an action: it
// resets the real toolbar/tray stores immediately and keeps the staged settings
// fields. The Shortcuts page lists the real read-only key table; its editing
// controls stay disabled. Pages without a real backend keep disabled controls
// with a neutral title.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import { invoke } from '../../host/invoke.ts';
import { readSettings, settleSettings, writeSetting } from '../../options/options.ts';
import {
  closeConceptPreferencesDialog,
  conceptPreferencesDialogOpen,
  subscribeConceptPreferencesDialog,
} from './preferences-dialog.ts';
import {
  applyConceptPreferencesToolbarDraft,
  conceptPreferencesAutoSaveEnabled,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  resetConceptWorkspace,
  withConceptPreferencesAutoSave,
  withConceptPreferencesLargeToolIcons,
  withConceptPreferencesRecoverySecondsText,
  withConceptPreferencesSettings,
  withConceptPreferencesZoomWheel,
} from './preferences-draft.ts';
import type { ConceptPreferencesDraft, ConceptPreferencesSettings } from './preferences-draft.ts';
import { CONCEPT_PREFERENCES_SHORTCUTS } from './preferences-shortcuts.ts';
import './concept-preferences.css';

type PageId =
  | 'accessibility'
  | 'applications'
  | 'compatibility'
  | 'drawing'
  | 'files'
  | 'general'
  | 'graphics'
  | 'shortcuts'
  | 'template'
  | 'workspace';

interface PageEntry {
  readonly id: PageId;
  readonly labelKey: string;
  readonly tall: boolean;
}

const PAGES: readonly PageEntry[] = Object.freeze([
  { id: 'accessibility', labelKey: 'concept.preferences.page.accessibility', tall: false },
  { id: 'applications', labelKey: 'concept.preferences.page.applications', tall: false },
  { id: 'compatibility', labelKey: 'concept.preferences.page.compatibility', tall: false },
  { id: 'drawing', labelKey: 'concept.preferences.page.drawing', tall: true },
  { id: 'files', labelKey: 'concept.preferences.page.files', tall: true },
  { id: 'general', labelKey: 'concept.preferences.page.general', tall: true },
  { id: 'graphics', labelKey: 'concept.preferences.page.graphics', tall: true },
  { id: 'shortcuts', labelKey: 'concept.preferences.page.shortcuts', tall: true },
  { id: 'template', labelKey: 'concept.preferences.page.template', tall: false },
  { id: 'workspace', labelKey: 'concept.preferences.page.workspace', tall: true },
]);

const DEFAULT_PAGE: PageId = 'general';

const EMPTY_SETTINGS: ConceptPreferencesSettings = Object.freeze({
  recoverySeconds: null,
  zoomWheel: null,
});

const FILE_ROWS: readonly string[] = Object.freeze([
  'models',
  'components',
  'materials',
  'styles',
  'texture_images',
  'watermark_images',
  'export',
  'classifications',
  'templates',
]);

function unavailable(t: Translator): string {
  return t('concept.preferences.unavailable');
}

function DisabledCheck({
  t,
  id,
  labelKey,
  checked = false,
  indent = false,
  name,
  type = 'checkbox',
}: {
  readonly t: Translator;
  readonly id: string;
  readonly labelKey: string;
  readonly checked?: boolean;
  readonly indent?: boolean;
  readonly name?: string;
  readonly type?: 'checkbox' | 'radio';
}) {
  return (
    <div className={`concept-preferences__row${indent ? ' concept-preferences__row--indent' : ''}`}>
      <input
        id={id}
        type={type}
        name={name}
        className="concept-preferences__check"
        checked={checked}
        readOnly
        disabled
        title={unavailable(t)}
      />
      <label htmlFor={id} className="concept-preferences__label concept-preferences__label--disabled" title={unavailable(t)}>
        {t(labelKey)}
      </label>
    </div>
  );
}

function AccessibilityPage({ t }: { readonly t: Translator }) {
  const colors: readonly { readonly id: string; readonly labelKey: string; readonly swatch: string }[] = [
    { id: 'x', labelKey: 'concept.preferences.accessibility.axis_x', swatch: 'x' },
    { id: 'y', labelKey: 'concept.preferences.accessibility.axis_y', swatch: 'y' },
    { id: 'z', labelKey: 'concept.preferences.accessibility.axis_z', swatch: 'z' },
  ];
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.accessibility.axis_colors')}</h3>
        {colors.map(entry => (
          <div key={entry.id} className="concept-preferences__row">
            <span className="concept-preferences__label" title={unavailable(t)}>
              {t(entry.labelKey)}
            </span>
            <button
              type="button"
              className={`concept-preferences__swatch concept-preferences__swatch--${entry.swatch}`}
              aria-label={t(entry.labelKey)}
              title={unavailable(t)}
              disabled
            />
          </div>
        ))}
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.accessibility.other_colors')}</h3>
        <div className="concept-preferences__row">
          <span className="concept-preferences__label" title={unavailable(t)}>
            {t('concept.preferences.accessibility.parallel')}
          </span>
          <button
            type="button"
            className="concept-preferences__swatch concept-preferences__swatch--parallel"
            aria-label={t('concept.preferences.accessibility.parallel')}
            title={unavailable(t)}
            disabled
          />
        </div>
        <div className="concept-preferences__row">
          <span className="concept-preferences__label" title={unavailable(t)}>
            {t('concept.preferences.accessibility.tangents')}
          </span>
          <button
            type="button"
            className="concept-preferences__swatch concept-preferences__swatch--tangent"
            aria-label={t('concept.preferences.accessibility.tangents')}
            title={unavailable(t)}
            disabled
          />
        </div>
        <div className="concept-preferences__row concept-preferences__row--flush">
          <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
            {t('concept.preferences.accessibility.reset_all')}
          </button>
        </div>
      </section>
    </div>
  );
}

function ApplicationsPage({ t }: { readonly t: Translator }) {
  return (
    <section className="concept-preferences__group">
      <h3 className="concept-preferences__group-title">{t('concept.preferences.applications.image_editor')}</h3>
      <div className="concept-preferences__row">
        <span className="concept-preferences__label" title={unavailable(t)}>
          {t('concept.preferences.applications.editor_label')}
        </span>
        <input
          type="text"
          className="concept-preferences__input"
          aria-label={t('concept.preferences.applications.editor_label')}
          title={unavailable(t)}
          readOnly
          disabled
        />
        <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
          {t('concept.preferences.applications.choose')}
        </button>
      </div>
    </section>
  );
}

function CompatibilityPage({
  t,
  draft,
  busy,
  settingsReady,
  onZoomWheel,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onZoomWheel: (value: boolean) => void;
}) {
  const available = settingsReady && draft.zoomWheel !== null;
  const title = available
    ? t('concept.preferences.compatibility.invert_wheel_hint')
    : unavailable(t);
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.compatibility.highlighting')}</h3>
        <DisabledCheck t={t} id="concept-preferences-bounding-box" labelKey="concept.preferences.compatibility.bounding_box" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.compatibility.mouse_wheel')}</h3>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-invert-wheel"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.zoomWheel === true}
            disabled={!available || busy}
            title={title}
            onChange={event => onZoomWheel(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-invert-wheel"
            className={`concept-preferences__label${available ? '' : ' concept-preferences__label--disabled'}`}
            title={title}
          >
            {t('concept.preferences.compatibility.invert_wheel')}
          </label>
        </div>
        {available && (
          <p className="concept-preferences__hint">{t('concept.preferences.compatibility.invert_wheel_hint')}</p>
        )}
      </section>
    </div>
  );
}

function DrawingPage({ t }: { readonly t: Translator }) {
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.drawing.click_style')}</h3>
        <DisabledCheck t={t} type="radio" name="concept-preferences-click-style" id="concept-preferences-click-drag" labelKey="concept.preferences.drawing.click_drag_release" />
        <DisabledCheck t={t} type="radio" name="concept-preferences-click-style" id="concept-preferences-auto-detect" labelKey="concept.preferences.drawing.auto_detect" checked />
        <DisabledCheck t={t} type="radio" name="concept-preferences-click-style" id="concept-preferences-click-move" labelKey="concept.preferences.drawing.click_move_click" />
        <DisabledCheck t={t} id="concept-preferences-continue-line" labelKey="concept.preferences.drawing.continue_line" checked indent />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.drawing.lasso_direction')}</h3>
        <DisabledCheck t={t} type="radio" name="concept-preferences-lasso" id="concept-preferences-lasso-cw" labelKey="concept.preferences.drawing.lasso_clockwise" />
        <DisabledCheck t={t} type="radio" name="concept-preferences-lasso" id="concept-preferences-lasso-ccw" labelKey="concept.preferences.drawing.lasso_counterclockwise" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.drawing.miscellaneous')}</h3>
        <DisabledCheck t={t} id="concept-preferences-crosshairs" labelKey="concept.preferences.drawing.crosshairs" />
        <DisabledCheck t={t} id="concept-preferences-disable-prepick" labelKey="concept.preferences.drawing.disable_prepick" />
        <DisabledCheck t={t} id="concept-preferences-rotation-grips" labelKey="concept.preferences.drawing.rotation_grips" />
      </section>
    </div>
  );
}

function FilesPage({ t }: { readonly t: Translator }) {
  return (
    <section className="concept-preferences__group">
      <h3 className="concept-preferences__group-title">{t('concept.preferences.files.locations')}</h3>
      {FILE_ROWS.map(row => (
        <div key={row} className="concept-preferences__file-row">
          <span className="concept-preferences__file-label">{t(`concept.preferences.files.${row}`)}</span>
          <input
            type="text"
            className="concept-preferences__input concept-preferences__file-path"
            aria-label={t(`concept.preferences.files.${row}`)}
            title={unavailable(t)}
            readOnly
            disabled
          />
          <button
            type="button"
            className="concept-preferences__button concept-preferences__folder-button"
            aria-label={t('concept.preferences.files.open_folder')}
            title={t('concept.preferences.files.open_folder')}
            disabled
          >
            <Icon name="open" size={13} />
          </button>
        </div>
      ))}
    </section>
  );
}

function GeneralPage({
  t,
  draft,
  busy,
  settingsReady,
  onRecoverySecondsText,
  onAutoSave,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onRecoverySecondsText: (value: string) => void;
  readonly onAutoSave: (enabled: boolean) => void;
}) {
  const secondsText = draft.recoverySecondsText;
  const available = settingsReady && secondsText !== null;
  const title = available ? t('concept.preferences.general.auto_save_hint') : unavailable(t);
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.saving')}</h3>
        <DisabledCheck t={t} id="concept-preferences-create-backup" labelKey="concept.preferences.general.create_backup" checked />
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-auto-save"
            type="checkbox"
            className="concept-preferences__check"
            checked={conceptPreferencesAutoSaveEnabled(draft)}
            disabled={!available || busy}
            title={title}
            onChange={event => onAutoSave(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-auto-save"
            className={`concept-preferences__label${available ? '' : ' concept-preferences__label--disabled'}`}
            title={title}
          >
            {t('concept.preferences.general.auto_save')}
          </label>
          <span className="concept-preferences__inline">
            <input
              id="concept-preferences-auto-save-seconds"
              type="number"
              className="concept-preferences__input concept-preferences__input--short"
              aria-label={t('concept.preferences.general.auto_save_interval')}
              min={0}
              max={3600}
              step={1}
              value={secondsText ?? ''}
              disabled={!available || busy}
              title={title}
              onChange={event => onRecoverySecondsText(event.target.value)}
            />
            <label htmlFor="concept-preferences-auto-save-seconds" title={title}>
              {t('concept.preferences.general.auto_save_interval')}
            </label>
          </span>
        </div>
        {available && (
          <p className="concept-preferences__hint">{t('concept.preferences.general.auto_save_hint')}</p>
        )}
        <DisabledCheck t={t} id="concept-preferences-purge" labelKey="concept.preferences.general.ask_purge" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.check_problems')}</h3>
        <DisabledCheck t={t} id="concept-preferences-auto-fix" labelKey="concept.preferences.general.auto_fix" checked />
        <DisabledCheck t={t} id="concept-preferences-notify-fixed" labelKey="concept.preferences.general.notify_fixed" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.messages')}</h3>
        <div className="concept-preferences__row">
          <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
            {t('concept.preferences.general.reset_warnings')}
          </button>
        </div>
        <DisabledCheck t={t} id="concept-preferences-urgent-only" labelKey="concept.preferences.general.urgent_only" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.software_updates')}</h3>
        <DisabledCheck t={t} id="concept-preferences-check-updates" labelKey="concept.preferences.general.check_updates" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.welcome_window')}</h3>
        <DisabledCheck t={t} id="concept-preferences-show-welcome" labelKey="concept.preferences.general.show_welcome" checked />
        <DisabledCheck t={t} id="concept-preferences-show-last-closed" labelKey="concept.preferences.general.show_last_model_closed" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.thumbnails')}</h3>
        <DisabledCheck t={t} id="concept-preferences-show-preview" labelKey="concept.preferences.general.show_preview" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.library')}</h3>
        <DisabledCheck t={t} id="concept-preferences-close-library" labelKey="concept.preferences.general.close_library" />
      </section>
    </div>
  );
}

function GraphicsPage({ t }: { readonly t: Translator }) {
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.settings')}</h3>
        <div className="concept-preferences__row">
          <span className="concept-preferences__label" title={unavailable(t)}>
            {t('concept.preferences.graphics.multisample')}
          </span>
          <select className="concept-preferences__select" aria-label={t('concept.preferences.graphics.multisample')} title={unavailable(t)} disabled />
        </div>
        <DisabledCheck t={t} id="concept-preferences-fast-feedback" labelKey="concept.preferences.graphics.fast_feedback" />
        <DisabledCheck t={t} id="concept-preferences-max-texture" labelKey="concept.preferences.graphics.max_texture" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.capabilities')}</h3>
        <div className="concept-preferences__row">
          <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
            {t('concept.preferences.graphics.engine_details')}
          </button>
          <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
            {t('concept.preferences.graphics.show_log')}
          </button>
        </div>
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.engine')}</h3>
        <DisabledCheck t={t} type="radio" name="concept-preferences-engine" id="concept-preferences-engine-new" labelKey="concept.preferences.graphics.engine_new" />
        <DisabledCheck t={t} type="radio" name="concept-preferences-engine" id="concept-preferences-engine-classic" labelKey="concept.preferences.graphics.engine_classic" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.gpu_selection')}</h3>
        <div
          className="concept-preferences__listbox"
          role="listbox"
          aria-label={t('concept.preferences.graphics.gpu_selection')}
          title={unavailable(t)}
        />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.enhance')}</h3>
        <DisabledCheck t={t} id="concept-preferences-metalness" labelKey="concept.preferences.graphics.metalness" />
        <DisabledCheck t={t} id="concept-preferences-roughness" labelKey="concept.preferences.graphics.roughness" />
        <div className="concept-preferences__row">
          <input
            type="range"
            className="concept-preferences__slider"
            aria-label={t('concept.preferences.graphics.metalness')}
            title={unavailable(t)}
            disabled
          />
          <input
            type="range"
            className="concept-preferences__slider"
            aria-label={t('concept.preferences.graphics.roughness')}
            title={unavailable(t)}
            disabled
          />
        </div>
      </section>
    </div>
  );
}

function ShortcutsPage({ t }: { readonly t: Translator }) {
  const [filter, setFilter] = useState('');
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const needle = filter.trim().toLowerCase();
  const rows = CONCEPT_PREFERENCES_SHORTCUTS.filter(row => {
    if (needle === '') return true;
    const name = t(row.labelKey).toLowerCase();
    const keys = (row.keysKey ? t(row.keysKey) : row.keys).toLowerCase();
    return name.includes(needle) || keys.includes(needle);
  });
  const selected = CONCEPT_PREFERENCES_SHORTCUTS.find(row => row.id === selectedId) ?? null;
  const selectedKeys = selected ? (selected.keysKey ? t(selected.keysKey) : selected.keys) : '';
  return (
    <div className="concept-preferences__shortcuts">
      <div className="concept-preferences__search">
        <span className="concept-preferences__search-icon" aria-hidden="true">
          <Icon name="search" size={13} />
        </span>
        <input
          type="search"
          className="concept-preferences__search-input"
          aria-label={t('concept.preferences.shortcuts.search')}
          placeholder={t('concept.preferences.shortcuts.search_placeholder')}
          value={filter}
          onChange={event => setFilter(event.target.value)}
        />
      </div>
      <div className="concept-preferences__shortcuts-body">
        <ul className="concept-preferences__list" aria-label={t('concept.preferences.shortcuts.function')}>
          {rows.length === 0 ? (
            <li className="concept-preferences__list-empty">{t('concept.preferences.shortcuts.no_results')}</li>
          ) : rows.map(row => {
            const keys = row.keysKey ? t(row.keysKey) : row.keys;
            return (
              <li key={row.id} className="concept-preferences__list-row">
                <button
                  type="button"
                  className={`concept-preferences__list-button${selectedId === row.id ? ' is-selected' : ''}`}
                  onClick={() => setSelectedId(row.id)}
                >
                  <span className="concept-preferences__list-name">{t(row.labelKey)}</span>
                  <span className="concept-preferences__list-keys">{keys}</span>
                </button>
              </li>
            );
          })}
        </ul>
        <div className="concept-preferences__shortcut-side">
          <div className="concept-preferences__shortcut-add">
            <input
              type="text"
              className="concept-preferences__input"
              aria-label={t('concept.preferences.shortcuts.add_shortcut')}
              placeholder={t('concept.preferences.shortcuts.add_shortcut')}
              title={unavailable(t)}
              readOnly
              disabled
            />
            <button
              type="button"
              className="concept-preferences__button concept-preferences__button--icon"
              aria-label={t('concept.preferences.shortcuts.add')}
              title={unavailable(t)}
              disabled
            >
              <Icon name="plus" size={13} />
            </button>
          </div>
          <h3 className="concept-preferences__assigned-title">{t('concept.preferences.shortcuts.assigned')}</h3>
          <div className="concept-preferences__assigned-line">
            <div
              className="concept-preferences__assigned"
              role="listbox"
              aria-label={t('concept.preferences.shortcuts.assigned')}
              title={unavailable(t)}
            >
              {selectedKeys}
            </div>
            <button
              type="button"
              className="concept-preferences__button concept-preferences__assigned-clear"
              aria-label={t('concept.preferences.shortcuts.clear')}
              title={unavailable(t)}
              disabled
            >
              <Icon name="minus" size={13} />
            </button>
          </div>
          <button
            type="button"
            className="concept-preferences__button concept-preferences__reset-all"
            title={unavailable(t)}
            disabled
          >
            {t('concept.preferences.shortcuts.reset_all')}
          </button>
        </div>
      </div>
    </div>
  );
}

function TemplatePage({ t }: { readonly t: Translator }) {
  return (
    <section className="concept-preferences__group">
      <h3 className="concept-preferences__group-title">{t('concept.preferences.template.title')}</h3>
      <div className="concept-preferences__row">
        <span className="concept-preferences__label" title={unavailable(t)}>
          {t('concept.preferences.template.default_template')}
        </span>
      </div>
      <div
        className="concept-preferences__listbox"
        role="listbox"
        aria-label={t('concept.preferences.template.list')}
        title={unavailable(t)}
      />
    </section>
  );
}

function WorkspacePage({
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

interface PreferencesPageControls {
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onLargeToolIcons: (value: boolean) => void;
  readonly onRecoverySecondsText: (value: string) => void;
  readonly onAutoSave: (enabled: boolean) => void;
  readonly onZoomWheel: (value: boolean) => void;
  readonly onReset: () => void;
}

function renderPage(
  page: PageId,
  t: Translator,
  draft: ConceptPreferencesDraft,
  controls: PreferencesPageControls,
) {
  switch (page) {
    case 'accessibility': return <AccessibilityPage t={t} />;
    case 'applications': return <ApplicationsPage t={t} />;
    case 'compatibility':
      return (
        <CompatibilityPage
          t={t}
          draft={draft}
          busy={controls.busy}
          settingsReady={controls.settingsReady}
          onZoomWheel={controls.onZoomWheel}
        />
      );
    case 'drawing': return <DrawingPage t={t} />;
    case 'files': return <FilesPage t={t} />;
    case 'general':
      return (
        <GeneralPage
          t={t}
          draft={draft}
          busy={controls.busy}
          settingsReady={controls.settingsReady}
          onRecoverySecondsText={controls.onRecoverySecondsText}
          onAutoSave={controls.onAutoSave}
        />
      );
    case 'graphics': return <GraphicsPage t={t} />;
    case 'shortcuts': return <ShortcutsPage t={t} />;
    case 'template': return <TemplatePage t={t} />;
    case 'workspace':
      return (
        <WorkspacePage
          t={t}
          draft={draft}
          onLargeToolIcons={controls.onLargeToolIcons}
          onReset={controls.onReset}
        />
      );
  }
}

function PreferencesWindow() {
  const { t } = useI18n();
  const shell = useShell();
  const [page, setPage] = useState<PageId>(DEFAULT_PAGE);
  const [draft, setDraft] = useState<ConceptPreferencesDraft>(() => conceptPreferencesDraftFrom(EMPTY_SETTINGS));
  const [baseline, setBaseline] = useState<ConceptPreferencesSettings | null>(null);
  const [loadPhase, setLoadPhase] = useState<'loading' | 'ready' | 'failed'>('loading');
  const [loadError, setLoadError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pageRefs = useRef<Partial<Record<PageId, HTMLButtonElement | null>>>({});
  const statusErrorRef = useRef<string | null>(null);

  useEffect(() => {
    const statusError = shell.status?.error;
    statusErrorRef.current = typeof statusError === 'string' && statusError.length > 0
      ? statusError
      : null;
  }, [shell.status?.error]);

  useEffect(() => {
    let alive = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const load = async (): Promise<void> => {
      const read = await readSettings(invoke);
      if (!alive) return;
      if (read.kind === 'ok') {
        const settings = conceptPreferencesSettingsFrom(read.settings);
        setBaseline(settings);
        setDraft(current => withConceptPreferencesSettings(current, settings));
        setLoadError(null);
        setLoadPhase('ready');
        return;
      }
      if (read.kind === 'waiting') {
        timer = setTimeout(() => { void load(); }, 250);
        return;
      }
      setLoadError(read.error);
      setLoadPhase('failed');
    };
    void load();
    return () => {
      alive = false;
      if (timer !== undefined) clearTimeout(timer);
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing || busy) return;
      event.preventDefault();
      event.stopPropagation();
      closeConceptPreferencesDialog();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [busy]);

  useEffect(() => {
    const previous = document.activeElement;
    pageRefs.current[DEFAULT_PAGE]?.focus();
    return () => {
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, []);

  const active = PAGES.find(entry => entry.id === page) ?? PAGES[0];

  function onPageKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, current: PageId): void {
    const index = PAGES.findIndex(entry => entry.id === current);
    let next = index;
    if (event.key === 'ArrowDown' || event.key === 'ArrowRight') next = (index + 1) % PAGES.length;
    else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') next = (index - 1 + PAGES.length) % PAGES.length;
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = PAGES.length - 1;
    else return;
    event.preventDefault();
    const target = PAGES[next].id;
    setPage(target);
    pageRefs.current[target]?.focus();
  }

  async function confirm(): Promise<void> {
    if (busy) return;
    if (baseline === null) {
      applyConceptPreferencesToolbarDraft(draft);
      closeConceptPreferencesDialog();
      return;
    }
    const planned = conceptPreferencesWrites(draft, baseline);
    if (planned.error !== null) {
      setError(t('concept.preferences.error.invalid_interval'));
      return;
    }
    if (planned.writes.length === 0) {
      applyConceptPreferencesToolbarDraft(draft);
      closeConceptPreferencesDialog();
      return;
    }
    setBusy(true);
    setError(null);
    try {
      for (const write of planned.writes) {
        const result = await writeSetting(invoke, write.key, write.value);
        if (result.kind !== 'accepted') {
          setError(t('concept.preferences.error.write_failed', { reason: result.code }));
          return;
        }
      }
      const settled = await settleSettings(invoke, planned.writes);
      if (settled.kind !== 'ok') {
        const reason = settled.kind === 'failed'
          ? settled.error
          : (statusErrorRef.current ?? t('concept.preferences.error.unconfirmed'));
        setError(t('concept.preferences.error.confirm_failed', { reason }));
        return;
      }
      const next = conceptPreferencesSettingsFrom(settled.settings);
      setBaseline(next);
      setDraft(current => withConceptPreferencesSettings(current, next));
      applyConceptPreferencesToolbarDraft(draft);
      closeConceptPreferencesDialog();
    } finally {
      setBusy(false);
    }
  }

  function resetWorkspace(): void {
    setDraft(current => resetConceptWorkspace(current));
    setError(null);
  }

  const controls: PreferencesPageControls = {
    busy,
    settingsReady: loadPhase === 'ready' && baseline !== null,
    onLargeToolIcons: value => setDraft(current => withConceptPreferencesLargeToolIcons(current, value)),
    onRecoverySecondsText: value => setDraft(current => withConceptPreferencesRecoverySecondsText(current, value)),
    onAutoSave: enabled => setDraft(current => withConceptPreferencesAutoSave(current, enabled)),
    onZoomWheel: value => setDraft(current => withConceptPreferencesZoomWheel(current, value)),
    onReset: resetWorkspace,
  };

  return (
    <div
      className="concept-preferences-layer"
      onPointerDown={event => {
        if (event.target === event.currentTarget && !busy) closeConceptPreferencesDialog();
      }}
    >
      <section
        className={`concept-preferences${active.tall ? ' concept-preferences--tall' : ''}`}
        role="dialog"
        aria-modal="true"
        aria-labelledby="concept-preferences-title"
      >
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
            onClick={closeConceptPreferencesDialog}
            disabled={busy}
          >
            <Icon name="close" size={14} />
          </button>
        </header>

        <div className="concept-preferences__body">
          <nav className="concept-preferences__sidebar" aria-label={t('concept.preferences.pages_label')}>
            {PAGES.map(entry => (
              <button
                key={entry.id}
                ref={node => { pageRefs.current[entry.id] = node; }}
                type="button"
                className={`concept-preferences__page${page === entry.id ? ' is-selected' : ''}`}
                aria-current={page === entry.id ? 'page' : undefined}
                onClick={() => setPage(entry.id)}
                onKeyDown={event => onPageKeyDown(event, entry.id)}
              >
                {t(entry.labelKey)}
              </button>
            ))}
          </nav>

          <div className="concept-preferences__content" role="region" aria-label={t(active.labelKey)}>
            {loadPhase === 'loading' && (
              <p className="concept-preferences__notice" role="status">
                {t('concept.preferences.loading')}
              </p>
            )}
            {loadError !== null && (
              <p className="concept-preferences__notice concept-preferences__notice--error" role="alert">
                {t('concept.preferences.error.load_failed', { reason: loadError })}
              </p>
            )}
            {error !== null && (
              <p className="concept-preferences__notice concept-preferences__notice--error" role="alert">
                {error}
              </p>
            )}
            {renderPage(page, t, draft, controls)}
          </div>
        </div>

        <footer className="concept-preferences__footer">
          {page === 'shortcuts' && (
            <>
              <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
                {t('concept.preferences.shortcuts.import')}
              </button>
              <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
                {t('concept.preferences.shortcuts.export')}
              </button>
            </>
          )}
          <button
            type="button"
            className="concept-preferences__button concept-preferences__button--default"
            onClick={() => { void confirm(); }}
            disabled={busy}
          >
            {t('concept.preferences.ok')}
          </button>
          <button
            type="button"
            className="concept-preferences__button concept-preferences__button--cancel"
            onClick={closeConceptPreferencesDialog}
            disabled={busy}
          >
            {t('concept.preferences.cancel')}
          </button>
        </footer>
      </section>
    </div>
  );
}

/** The concept profile's Preferences window; mounted by the dialog host. */
export function ConceptPreferencesDialog() {
  const open = useSyncExternalStore(
    subscribeConceptPreferencesDialog,
    conceptPreferencesDialogOpen,
    conceptPreferencesDialogOpen,
  );
  if (!open) return null;
  return <PreferencesWindow />;
}
