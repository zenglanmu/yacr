// Preferences > Shortcuts: search, select a real function, capture a key and
// manage the live custom bindings.
//
// Edits are immediate: the store persists to chrome-local storage and the
// keyboard listener reads the same live snapshot. OK/Cancel therefore apply to
// the staged settings/toolbar draft only; Cancel closes the window without
// undoing a shortcut edit, while Reset All restores the default table.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { Translator } from '../../i18n.ts';
import { Icon } from '../../icons.tsx';
import {
  CONCEPT_SHORTCUT_FUNCTIONS,
  shortcutListNavigation,
} from './preferences-shortcuts.ts';
import type { ConceptShortcutFunction } from './preferences-shortcuts.ts';
import {
  clearShortcut,
  replaceShortcutOverrides,
  resetAllShortcuts,
  setShortcut,
  shortcutKeyFromEvent,
  shortcutOverridesSnapshot,
  subscribeConceptShortcuts,
} from './shortcut-overrides.ts';
import type { ConceptShortcutOverrides, ShortcutEditError } from './shortcut-overrides.ts';
import {
  CONCEPT_SHORTCUTS_FILE_NAME,
  CONCEPT_SHORTCUTS_IMPORT_MAX_LENGTH,
  parseShortcutImport,
  serializeShortcutExport,
} from './shortcuts-io.ts';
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

function keyText(key: string | null, t: Translator): string {
  if (key === null) return '';
  if (key === ' ') return t('concept.preferences.shortcuts.key_space');
  return key.length === 1 ? key.toUpperCase() : key;
}

function rowKey(row: ConceptShortcutFunction, overrides: ConceptShortcutOverrides): string | null {
  if (row.command === null) return null;
  return Object.prototype.hasOwnProperty.call(overrides, row.command)
    ? overrides[row.command]
    : row.defaultKey;
}

function rowKeysText(
  row: ConceptShortcutFunction,
  overrides: ConceptShortcutOverrides,
  t: Translator,
): string {
  if (row.command === null) {
    return row.defaultKeysKey === undefined ? '' : t(row.defaultKeysKey);
  }
  return keyText(rowKey(row, overrides), t);
}

function isModifierKey(key: string): boolean {
  return key === 'Shift' || key === 'Control' || key === 'Alt' || key === 'Meta';
}

export function ConceptShortcutsPage({ t }: { readonly t: Translator }) {
  const [filter, setFilter] = useState('');
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [capturing, setCapturing] = useState(false);
  const [error, setError] = useState<ShortcutEditError | null>(null);
  const [ioError, setIoError] = useState<ShortcutImportError | null>(null);
  const [busy, setBusy] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);
  const overrides = useSyncExternalStore(
    subscribeConceptShortcuts,
    shortcutOverridesSnapshot,
    shortcutOverridesSnapshot,
  );
  const needle = filter.trim().toLowerCase();
  const rows = CONCEPT_SHORTCUT_FUNCTIONS.filter(row => {
    if (needle === '') return true;
    const name = t(row.labelKey).toLowerCase();
    const keys = rowKeysText(row, overrides, t).toLowerCase();
    return name.includes(needle) || keys.includes(needle);
  });
  const selected = CONCEPT_SHORTCUT_FUNCTIONS.find(row => row.id === selectedId) ?? null;
  const selectedCommand = selected?.command ?? null;
  const activeKey = selected === null ? null : rowKey(selected, overrides);
  const selectedKeys = selected === null ? '' : rowKeysText(selected, overrides, t);
  const hasOverride = selected !== null
    && selectedCommand !== null
    && Object.prototype.hasOwnProperty.call(overrides, selectedCommand);
  const canClear = selected !== null && selectedCommand !== null && activeKey !== null;
  const hasCustom = Object.keys(overrides).length > 0;

  useEffect(() => {
    if (capturing) inputRef.current?.focus();
  }, [capturing]);

  function selectRow(id: string): void {
    setSelectedId(id);
    setCapturing(false);
    setError(null);
    setIoError(null);
  }

  // Arrow Up/Down/Home/End move focus between the painted command rows;
  // Enter/Space, IME, modifier chords and an active key capture stay out.
  function onRowKeyDown(event: React.KeyboardEvent<HTMLButtonElement>): void {
    if (capturing) return;
    if (event.defaultPrevented || event.target !== event.currentTarget) return;
    const list = event.currentTarget.closest('.concept-preferences__list');
    const buttons = list === null
      ? []
      : Array.from(list.querySelectorAll<HTMLButtonElement>('button.concept-preferences__list-button:not(:disabled)'));
    const currentId = event.currentTarget.dataset.shortcutRow ?? '';
    const navigation = shortcutListNavigation(
      buttons.map(button => button.dataset.shortcutRow ?? ''),
      currentId,
      event.key,
      {
        composing: event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229,
        modifiers: { ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey },
        capturing,
      },
    );
    if (!navigation.handled) return;
    event.preventDefault();
    event.stopPropagation();
    if (navigation.target === null) return;
    const next = buttons.find(button => (button.dataset.shortcutRow ?? '') === navigation.target);
    if (next !== undefined && !next.disabled) next.focus();
  }

  function beginCapture(): void {
    if (selectedCommand === null) return;
    setError(null);
    setIoError(null);
    setCapturing(true);
  }

  function clearSelected(): void {
    if (selectedCommand === null || activeKey === null) return;
    const result = clearShortcut(selectedCommand, activeKey);
    if (!result.ok) {
      setError(result.error);
      return;
    }
    setError(null);
    setIoError(null);
    setCapturing(false);
  }

  function resetAll(): void {
    const result = resetAllShortcuts();
    if (!result.ok) {
      setError(result.error);
      return;
    }
    setError(null);
    setIoError(null);
    setCapturing(false);
  }

  function exportShortcuts(): void {
    if (capturing || busy) return;
    const text = serializeShortcutExport(overrides);
    const blob = new Blob([text], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement('a');
    anchor.href = url;
    anchor.download = CONCEPT_SHORTCUTS_FILE_NAME;
    anchor.style.display = 'none';
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    window.setTimeout(() => { URL.revokeObjectURL(url); }, 0);
    setIoError(null);
  }

  function chooseImportFile(): void {
    if (capturing || busy) return;
    setIoError(null);
    fileInputRef.current?.click();
  }

  async function onImportFile(event: React.ChangeEvent<HTMLInputElement>): Promise<void> {
    const input = event.currentTarget;
    const files = input.files;
    const file = files === null || files.length === 0 ? null : files[0];
    // Clear immediately so choosing the same file again fires another change.
    input.value = '';
    if (file === null || capturing || busy) return;
    setIoError(null);
    if (file.size > CONCEPT_SHORTCUTS_IMPORT_MAX_LENGTH) {
      setIoError('too_large');
      return;
    }
    setBusy(true);
    try {
      const text = await file.text();
      const parsed = parseShortcutImport(text);
      if (!parsed.ok) {
        setIoError(parsed.error);
        return;
      }
      const applied = replaceShortcutOverrides(parsed.overrides);
      if (!applied.ok) {
        setIoError(applied.error);
        return;
      }
      setError(null);
      setIoError(null);
      setCapturing(false);
    } catch {
      setIoError('invalid_json');
    } finally {
      setBusy(false);
    }
  }

  function onAddKeyDown(event: React.KeyboardEvent<HTMLInputElement>): void {
    if (!capturing) {
      if (event.key === 'Enter' && selectedCommand !== null) {
        event.preventDefault();
        beginCapture();
      }
      return;
    }
    event.stopPropagation();
    if (event.key === 'Escape') {
      event.preventDefault();
      setCapturing(false);
      setError(null);
      return;
    }
    if (event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) return;
    if (isModifierKey(event.key)) return;
    event.preventDefault();
    const key = shortcutKeyFromEvent(event.nativeEvent);
    if (key === null) {
      setError('invalid_key');
      return;
    }
    if (selectedCommand === null) {
      setCapturing(false);
      return;
    }
    const result = setShortcut(selectedCommand, key);
    if (!result.ok) {
      setError(result.error);
      return;
    }
    setError(null);
    setCapturing(false);
  }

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
            const keys = rowKeysText(row, overrides, t);
            return (
              <li key={row.id} className="concept-preferences__list-row">
                <button
                  type="button"
                  className={`concept-preferences__list-button${selectedId === row.id ? ' is-selected' : ''}`}
                  data-shortcut-row={row.id}
                  aria-keyshortcuts="ArrowUp ArrowDown Home End"
                  onKeyDown={onRowKeyDown}
                  onClick={() => selectRow(row.id)}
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
              ref={inputRef}
              type="text"
              className={`concept-preferences__input${capturing ? ' is-capturing' : ''}`}
              aria-label={t('concept.preferences.shortcuts.add_shortcut')}
              placeholder={t('concept.preferences.shortcuts.add_shortcut')}
              value={capturing ? t('concept.preferences.shortcuts.press_key') : ''}
              title={selectedCommand === null
                ? t('concept.preferences.shortcuts.no_command_hint')
                : t('concept.preferences.shortcuts.add_shortcut')}
              data-shortcut-capture={capturing ? 'true' : undefined}
              readOnly
              disabled={selectedCommand === null}
              onClick={beginCapture}
              onKeyDown={onAddKeyDown}
              onBlur={() => {
                if (capturing) {
                  setCapturing(false);
                  setError(null);
                }
              }}
            />
            <button
              type="button"
              className="concept-preferences__button concept-preferences__button--icon"
              aria-label={t('concept.preferences.shortcuts.add')}
              title={selectedCommand === null
                ? t('concept.preferences.shortcuts.no_command_hint')
                : t('concept.preferences.shortcuts.add_shortcut')}
              disabled={selectedCommand === null || capturing}
              onClick={beginCapture}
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
              {selected === null ? null : selectedKeys === '' ? (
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
              onClick={clearSelected}
            >
              <Icon name="minus" size={13} />
            </button>
          </div>
          <button
            type="button"
            className="concept-preferences__button concept-preferences__reset-all"
            title={hasCustom ? t('concept.preferences.shortcuts.reset_all') : unavailable(t)}
            disabled={!hasCustom}
            onClick={resetAll}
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
              onClick={chooseImportFile}
            >
              {t('concept.preferences.shortcuts.import')}
            </button>
            <button
              type="button"
              className="concept-preferences__button"
              aria-label={t('concept.preferences.shortcuts.export')}
              title={t('concept.preferences.shortcuts.export')}
              disabled={busy || capturing}
              onClick={exportShortcuts}
            >
              {t('concept.preferences.shortcuts.export')}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
