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
import { ShortcutsCommandList } from './ShortcutsCommandList.tsx';
import { ShortcutsSidePanel } from './ShortcutsSidePanel.tsx';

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
  const inputRef = useRef<HTMLInputElement | null>(null);
  const fileInputRef = useRef<HTMLInputElement | null>(null);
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
  const displayRows = rows.map(row => ({
    row,
    name: t(row.labelKey),
    keys: rowKeysText(row, overrides, t),
  }));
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

  function blurCapture(): void {
    if (capturing) {
      setCapturing(false);
      setError(null);
    }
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
        <ShortcutsCommandList
          t={t}
          rows={displayRows}
          selectedId={selectedId}
          onRowKeyDown={onRowKeyDown}
          onSelectRow={selectRow}
        />
        <ShortcutsSidePanel
          t={t}
          capturing={capturing}
          busy={busy}
          hasSelectedCommand={selectedCommand !== null}
          selected={selected !== null}
          selectedKeys={selectedKeys}
          canClear={canClear}
          hasOverride={hasOverride}
          hasCustom={hasCustom}
          error={error}
          ioError={ioError}
          inputRef={inputRef}
          fileInputRef={fileInputRef}
          onBeginCapture={beginCapture}
          onAddKeyDown={onAddKeyDown}
          onCaptureBlur={blurCapture}
          onClearSelected={clearSelected}
          onResetAll={resetAll}
          onChooseImportFile={chooseImportFile}
          onImportFile={onImportFile}
          onExportShortcuts={exportShortcuts}
        />
      </div>
    </div>
  );
}
