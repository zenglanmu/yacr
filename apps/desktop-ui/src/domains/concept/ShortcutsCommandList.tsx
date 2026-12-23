// The Preferences Shortcuts command list, split out of
// `ConceptShortcutsPage.tsx`. The page filters the rows, owns the selection,
// the capture state and the row keyboard navigation; this module only paints
// the rows from explicit props and forwards the selected id.
import type { KeyboardEvent } from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptShortcutFunction } from './preferences-shortcuts.ts';

export interface ShortcutsCommandRow {
  readonly row: ConceptShortcutFunction;
  readonly name: string;
  readonly keys: string;
}

export interface ShortcutsCommandListProps {
  readonly t: Translator;
  readonly rows: readonly ShortcutsCommandRow[];
  readonly selectedId: string | null;
  readonly onRowKeyDown: (event: KeyboardEvent<HTMLButtonElement>) => void;
  readonly onSelectRow: (id: string) => void;
}

export function ShortcutsCommandList({
  t,
  rows,
  selectedId,
  onRowKeyDown,
  onSelectRow,
}: ShortcutsCommandListProps) {
  return (
    <ul className="concept-preferences__list" aria-label={t('concept.preferences.shortcuts.function')}>
      {rows.length === 0 ? (
        <li className="concept-preferences__list-empty">{t('concept.preferences.shortcuts.no_results')}</li>
      ) : rows.map(({ row, name, keys }) => (
        <li key={row.id} className="concept-preferences__list-row">
          <button
            type="button"
            className={`concept-preferences__list-button${selectedId === row.id ? ' is-selected' : ''}`}
            data-shortcut-row={row.id}
            aria-keyshortcuts="ArrowUp ArrowDown Home End"
            onKeyDown={onRowKeyDown}
            onClick={() => onSelectRow(row.id)}
          >
            <span className="concept-preferences__list-name">{name}</span>
            <span className="concept-preferences__list-keys">{keys}</span>
          </button>
        </li>
      ))}
    </ul>
  );
}
