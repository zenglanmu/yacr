// Shared "added commands" list for the Customize dialog's Commands page.
//
// A built-in tab's appended additions and a custom tab's own commands render
// the same rows here: the catalog label (or the raw token when the catalog no
// longer knows it), Move Up / Move Down (disabled at the two ends), Remove and
// HTML5 drag-and-drop reordering constrained to this same list. The component
// owns only the presentation and drag payload; the dialog owns the target tab,
// the model call, persistence and the add-error state. Dropping a row from the
// other list (built-in <-> custom) resolves to no move, so a drop never edits a
// different tab or moves a command between tabs.
import type { DragEvent } from 'react';
import { useI18n } from '../../context.ts';
import { Button } from '../../components/primitives.tsx';
import { itemLabel } from '../../ribbon/ribbon-model.ts';
import { COMMAND_CATALOG } from '../../commands/catalog.ts';
import { customTabCatalogEntry } from './custom-tabs.ts';
import { ADDED_COMMAND_DRAG_MIME, addedCommandDropMove } from './added-command-drag.ts';

export interface AddedCommandsListProps {
  /** Display order of the active target's added command tokens. */
  readonly commands: readonly string[];
  /** Accessible name of the list (the existing customize label). */
  readonly ariaLabel: string;
  /** Reorder one command inside this list (`to` is the final index). */
  readonly onMove: (from: number, to: number) => void;
  /** Remove one command token from this list. */
  readonly onRemove: (token: string) => void;
}

export function AddedCommandsList({ commands, ariaLabel, onMove, onRemove }: AddedCommandsListProps) {
  const { t } = useI18n();

  function handleDragStart(event: DragEvent<HTMLLIElement>, token: string): void {
    event.dataTransfer.setData(ADDED_COMMAND_DRAG_MIME, token);
    event.dataTransfer.setData('text/plain', token);
    event.dataTransfer.effectAllowed = 'move';
  }

  function handleDragOver(event: DragEvent<HTMLLIElement>): void {
    event.preventDefault();
    event.dataTransfer.dropEffect = 'move';
  }

  function handleDrop(event: DragEvent<HTMLLIElement>, to: number): void {
    event.preventDefault();
    const source = event.dataTransfer.getData(ADDED_COMMAND_DRAG_MIME) || event.dataTransfer.getData('text/plain');
    const move = addedCommandDropMove(commands, source, to);
    if (move === null) return;
    onMove(move.from, move.to);
  }

  return (
    <ul className="cm-customize__list" aria-label={ariaLabel}>
      {commands.map((token, index) => {
        const entry = customTabCatalogEntry(token, COMMAND_CATALOG);
        const addedLabel = entry === null ? token : itemLabel(t, entry);
        return (
          <li
            key={`${token}:${index}`}
            className="cm-customize__row cm-customize__added-row"
            data-added-command={token}
            draggable
            onDragStart={event => handleDragStart(event, token)}
            onDragOver={handleDragOver}
            onDrop={event => handleDrop(event, index)}
          >
            <span className="cm-customize__row-label">
              {entry === null ? <code>{token}</code> : addedLabel}
            </span>
            <Button
              variant="ghost"
              size="xs"
              className="cm-customize__move cm-customize__reorder"
              disabled={index === 0}
              aria-label={`${t('ribbon.customize_move_up')} ${addedLabel}`}
              onClick={() => onMove(index, index - 1)}
            >
              {t('ribbon.customize_move_up')}
            </Button>
            <Button
              variant="ghost"
              size="xs"
              className="cm-customize__move cm-customize__reorder"
              disabled={index === commands.length - 1}
              aria-label={`${t('ribbon.customize_move_down')} ${addedLabel}`}
              onClick={() => onMove(index, index + 1)}
            >
              {t('ribbon.customize_move_down')}
            </Button>
            <Button
              variant="ghost"
              size="xs"
              className="cm-customize__remove"
              aria-label={`${t('ribbon.customize_remove_from_tab')} ${addedLabel}`}
              onClick={() => onRemove(token)}
            >
              {t('ribbon.customize_remove_from_tab')}
            </Button>
          </li>
        );
      })}
    </ul>
  );
}
