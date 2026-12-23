// The Preferences Shortcuts side controls, split out of
// `ConceptShortcutsPage.tsx`: capture input, assigned key row, clear/reset and
// file import/export actions. The page keeps the store, the capture state, the
// keyboard handlers, the file reading and the download; this module only paints
// from explicit props and forwards each callback.
import type { ChangeEvent, KeyboardEvent, RefObject } from 'react';
import type { Translator } from '../../i18n.ts';
import { Icon } from '../../icons.tsx';
import type { ShortcutEditError } from './shortcut-overrides.ts';
import type { ShortcutImportError } from './shortcuts-io.ts';

const ERROR_KEYS: Readonly<Record<ShortcutEditError, string>> = Object.freeze({
  unknown_command: 'concept.preferences.shortcuts.error_unknown_function',
  invalid_key: 'concept.preferences.shortcuts.error_invalid_key',
  conflict: 'concept.preferences.shortcuts.error_conflict',
});

const IMPORT_ERROR_KEYS: Readonly<Record<ShortcutImportError, string>> = Object.freeze({
  too_large: 'concept.preferences.shortcuts.import_too_large',
  invalid_json: 'concept.preferences.shortcuts.import_invalid',
  invalid_format: 'concept.preferences.shortcuts.import_invalid',
  unsupported_version: 'concept.preferences.shortcuts.import_version',
  unknown_command: 'concept.preferences.shortcuts.import_unknown_function',
  invalid_key: 'concept.preferences.shortcuts.import_invalid_key',
  conflict: 'concept.preferences.shortcuts.import_conflict',
});

function unavailable(t: Translator): string {
  return t('concept.preferences.unavailable');
}

export interface ShortcutsSidePanelProps {
  readonly t: Translator;
  readonly capturing: boolean;
  readonly busy: boolean;
  readonly hasSelectedCommand: boolean;
  readonly selected: boolean;
  readonly selectedKeys: string;
  readonly canClear: boolean;
  readonly hasOverride: boolean;
  readonly hasCustom: boolean;
  readonly error: ShortcutEditError | null;
  readonly ioError: ShortcutImportError | null;
  readonly inputRef: RefObject<HTMLInputElement | null>;
  readonly fileInputRef: RefObject<HTMLInputElement | null>;
  readonly onBeginCapture: () => void;
  readonly onAddKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
  readonly onCaptureBlur: () => void;
  readonly onClearSelected: () => void;
  readonly onResetAll: () => void;
  readonly onChooseImportFile: () => void;
  readonly onImportFile: (event: ChangeEvent<HTMLInputElement>) => Promise<void>;
  readonly onExportShortcuts: () => void;
}

export function ShortcutsSidePanel({
  t,
  capturing,
  busy,
  hasSelectedCommand,
  selected,
  selectedKeys,
  canClear,
  hasOverride,
  hasCustom,
  error,
  ioError,
  inputRef,
  fileInputRef,
  onBeginCapture,
  onAddKeyDown,
  onCaptureBlur,
  onClearSelected,
  onResetAll,
  onChooseImportFile,
  onImportFile,
  onExportShortcuts,
}: ShortcutsSidePanelProps) {
  return (
    <div className="concept-preferences__shortcut-side">
      <div className="concept-preferences__shortcut-add">
        <input
          ref={inputRef}
          type="text"
          className={`concept-preferences__input${capturing ? ' is-capturing' : ''}`}
          aria-label={t('concept.preferences.shortcuts.add_shortcut')}
          placeholder={t('concept.preferences.shortcuts.add_shortcut')}
          value={capturing ? t('concept.preferences.shortcuts.press_key') : ''}
          title={hasSelectedCommand
            ? t('concept.preferences.shortcuts.add_shortcut')
            : t('concept.preferences.shortcuts.no_command_hint')}
          data-shortcut-capture={capturing ? 'true' : undefined}
          readOnly
          disabled={!hasSelectedCommand}
          onClick={onBeginCapture}
          onKeyDown={onAddKeyDown}
          onBlur={onCaptureBlur}
        />
        <button
          type="button"
          className="concept-preferences__button concept-preferences__button--icon"
          aria-label={t('concept.preferences.shortcuts.add')}
          title={hasSelectedCommand
            ? t('concept.preferences.shortcuts.add_shortcut')
            : t('concept.preferences.shortcuts.no_command_hint')}
          disabled={!hasSelectedCommand || capturing}
          onClick={onBeginCapture}
        >
          <Icon name="plus" size={13} />
        </button>
      </div>
      {capturing && (
        <p className="concept-preferences__hint concept-preferences__shortcut-hint">
          {t('concept.preferences.shortcuts.capture_hint')}
        </p>
      )}
      {error !== null && (
        <p
          className="concept-preferences__notice concept-preferences__notice--error concept-preferences__shortcut-error"
          role="alert"
        >
          {t(ERROR_KEYS[error])}
        </p>
      )}
      {ioError !== null && (
        <p
          className="concept-preferences__notice concept-preferences__notice--error concept-preferences__shortcut-error"
          role="alert"
          data-shortcut-io-error={ioError}
        >
          {t(IMPORT_ERROR_KEYS[ioError])}
        </p>
      )}
      <h3 className="concept-preferences__assigned-title">{t('concept.preferences.shortcuts.assigned')}</h3>
      <div className="concept-preferences__assigned-line">
        <div
          className="concept-preferences__assigned"
          role="listbox"
          aria-label={t('concept.preferences.shortcuts.assigned')}
        >
          {!selected ? null : selectedKeys === '' ? (
            <span className="concept-preferences__assigned-empty">
              {t('concept.preferences.shortcuts.none')}
            </span>
          ) : (
            <span className="concept-preferences__assigned-row" role="option" aria-selected="true">
              {selectedKeys}
            </span>
          )}
        </div>
        <button
          type="button"
          className="concept-preferences__button concept-preferences__assigned-clear"
          aria-label={t('concept.preferences.shortcuts.clear')}
          title={canClear
            ? (hasOverride ? t('concept.preferences.shortcuts.clear_custom_hint') : t('concept.preferences.shortcuts.clear'))
            : unavailable(t)}
          disabled={!canClear}
          onClick={onClearSelected}
        >
          <Icon name="minus" size={13} />
        </button>
      </div>
      <button
        type="button"
        className="concept-preferences__button concept-preferences__reset-all"
        title={hasCustom ? t('concept.preferences.shortcuts.reset_all') : unavailable(t)}
        disabled={!hasCustom}
        onClick={onResetAll}
      >
        {t('concept.preferences.shortcuts.reset_all')}
      </button>
      <input
        ref={fileInputRef}
        type="file"
        accept=".json,application/json"
        className="concept-preferences__shortcut-file"
        aria-label={t('concept.preferences.shortcuts.import_file')}
        tabIndex={-1}
        hidden
        disabled={busy || capturing}
        onChange={event => { void onImportFile(event); }}
      />
      <div className="concept-preferences__shortcut-io">
        <button
          type="button"
          className="concept-preferences__button"
          aria-label={t('concept.preferences.shortcuts.import')}
          title={t('concept.preferences.shortcuts.import')}
          disabled={busy || capturing}
          onClick={onChooseImportFile}
        >
          {t('concept.preferences.shortcuts.import')}
        </button>
        <button
          type="button"
          className="concept-preferences__button"
          aria-label={t('concept.preferences.shortcuts.export')}
          title={t('concept.preferences.shortcuts.export')}
          disabled={busy || capturing}
          onClick={onExportShortcuts}
        >
          {t('concept.preferences.shortcuts.export')}
        </button>
      </div>
    </div>
  );
}
