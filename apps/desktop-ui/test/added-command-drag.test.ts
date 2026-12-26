// Shared drag-reorder for the Customize dialog's added-command lists.
//
// `added-command-drag.ts` is pure data (same-list drop resolution) and runs
// directly; `AddedCommandsList.tsx` is the shared row renderer and is asserted
// at the source level because the Node test runner has no JSX loader. The
// dialog wiring (which model handler each list calls) stays covered by
// `custom-tabs.test.ts` and `builtin-tab-additions.test.ts`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import {
  ADDED_COMMAND_DRAG_MIME,
  addedCommandDropMove,
} from '../src/domains/ui/added-command-drag.ts';
import {
  builtInAdditionsFor,
  moveBuiltInCommandInTab,
  moveCommandInCustomTab,
} from '../src/domains/ui/custom-tabs.ts';

const COMPONENT = 'domains/ui/AddedCommandsList.tsx';
const HELPER = 'domains/ui/added-command-drag.ts';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

const LIST = Object.freeze(['LINE', 'CIRCLE', 'NOT_IN_CATALOG']);

test('the added-command drag MIME is an application-scoped custom type', () => {
  assert.equal(ADDED_COMMAND_DRAG_MIME, 'application/x-yacr-added-command');
});

test('addedCommandDropMove resolves a same-list drop to from/to and refuses everything else', () => {
  assert.deepEqual(addedCommandDropMove(LIST, 'LINE', 2), { from: 0, to: 2 });
  assert.deepEqual(addedCommandDropMove(LIST, 'NOT_IN_CATALOG', 0), { from: 2, to: 0 },
    'an unknown stored token that is in this list still resolves');
  assert.deepEqual(addedCommandDropMove(LIST, 'CIRCLE', 0), { from: 1, to: 0 });

  assert.equal(addedCommandDropMove(LIST, 'CIRCLE', 1), null, 'a row dropped onto itself is refused');
  assert.equal(addedCommandDropMove(LIST, '', 1), null, 'an empty drag payload is refused');
  assert.equal(addedCommandDropMove(LIST, 'ARC', 0), null, 'a token from another list is refused');
  assert.equal(addedCommandDropMove([], 'LINE', 0), null, 'an empty list refuses drops');
  assert.equal(addedCommandDropMove(LIST, 'LINE', 3), null, 'a target past the last row is refused');
  assert.equal(addedCommandDropMove(LIST, 'LINE', -1), null, 'a negative target is refused');
  assert.equal(addedCommandDropMove(LIST, 'LINE', 1.5), null, 'a fractional target is refused');
  assert.deepEqual(LIST, ['LINE', 'CIRCLE', 'NOT_IN_CATALOG'], 'the list is never mutated');
});

test('a resolved drop reorders as the final index in both added-command models', () => {
  const custom = Object.freeze({
    tabs: Object.freeze([
      Object.freeze({ id: 'custom-1', name: 'Mine', commands: LIST }),
    ]),
    additions: Object.freeze({}),
  });
  const customMove = addedCommandDropMove(LIST, 'LINE', 2);
  assert.deepEqual(customMove, { from: 0, to: 2 });
  const movedCustom = moveCommandInCustomTab(custom, 'custom-1', customMove.from, customMove.to);
  assert.deepEqual(movedCustom.tabs[0].commands, ['CIRCLE', 'NOT_IN_CATALOG', 'LINE'],
    'to is the final index after removing from');

  const builtIn = Object.freeze({
    tabs: Object.freeze([]),
    additions: Object.freeze({ 'mechanical.sketch': LIST }),
  });
  const builtInMove = addedCommandDropMove(builtInAdditionsFor(builtIn, 'mechanical.sketch'), 'NOT_IN_CATALOG', 0);
  assert.deepEqual(builtInMove, { from: 2, to: 0 });
  const movedBuiltIn = moveBuiltInCommandInTab(builtIn, 'mechanical.sketch', builtInMove.from, builtInMove.to);
  assert.deepEqual(builtInAdditionsFor(movedBuiltIn, 'mechanical.sketch'),
    ['NOT_IN_CATALOG', 'LINE', 'CIRCLE']);

  assert.equal(addedCommandDropMove(LIST, 'LINE', 0), null, 'the same row never reaches a model call');
});

test('the shared list renders draggable rows with Move Up/Down, Remove and room for callback wiring', async () => {
  const source = await readModule(COMPONENT);
  assert.ok(source.includes("import type { DragEvent } from 'react';"));
  assert.ok(source.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(source.includes("import { Button } from '../../components/primitives.tsx';"));
  assert.ok(source.includes("import { COMMAND_CATALOG } from '../../commands/catalog.ts';"));
  assert.ok(source.includes("import { customTabCatalogEntry } from './custom-tabs.ts';"));
  assert.ok(source.includes("import { ADDED_COMMAND_DRAG_MIME, addedCommandDropMove } from './added-command-drag.ts';"));
  assert.ok(source.includes('export function AddedCommandsList({ commands, ariaLabel, onMove, onRemove }: AddedCommandsListProps)'));
  assert.ok(source.includes('const { t } = useI18n();'));
  assert.ok(source.includes('className="cm-customize__list" aria-label={ariaLabel}'));
  assert.ok(source.includes('commands.map((token, index) => {'));
  assert.ok(source.includes('const entry = customTabCatalogEntry(token, COMMAND_CATALOG);'));
  assert.ok(source.includes('const addedLabel = entry === null ? token : itemLabel(t, entry);'));
  assert.ok(source.includes('className="cm-customize__row cm-customize__added-row"'));
  assert.ok(source.includes('data-added-command={token}'));
  assert.ok(source.includes('{entry === null ? <code>{token}</code> : addedLabel}'));
  assert.ok(/^\s+draggable$/m.test(source), 'every added-command row is draggable');
  assert.ok(source.includes('onDragStart={event => handleDragStart(event, token)}'));
  assert.ok(source.includes('onDragOver={handleDragOver}'));
  assert.ok(source.includes('onDrop={event => handleDrop(event, index)}'));
  assert.ok(source.includes('function handleDragStart(event: DragEvent<HTMLLIElement>, token: string): void {'));
  assert.ok(source.includes('event.dataTransfer.setData(ADDED_COMMAND_DRAG_MIME, token)'));
  assert.ok(source.includes("event.dataTransfer.setData('text/plain', token)"), 'text/plain is the fallback payload');
  assert.ok(source.includes("event.dataTransfer.effectAllowed = 'move'"));
  assert.ok(source.includes('function handleDragOver(event: DragEvent<HTMLLIElement>): void {'));
  assert.ok(source.includes('function handleDrop(event: DragEvent<HTMLLIElement>, to: number): void {'));
  assert.ok((source.match(/event\.preventDefault\(\);/g) ?? []).length === 2,
    'both dragover and drop call preventDefault()');
  assert.ok(source.includes("event.dataTransfer.dropEffect = 'move'"));
  assert.ok(source.includes(
    "const source = event.dataTransfer.getData(ADDED_COMMAND_DRAG_MIME) || event.dataTransfer.getData('text/plain');",
  ), 'the custom MIME falls back to text/plain');
  assert.ok(source.includes('const move = addedCommandDropMove(commands, source, to);'));
  assert.ok(source.includes('if (move === null) return;'));
  assert.ok(source.includes('onMove(move.from, move.to);'));
  assert.ok(source.includes('aria-label={`${t(\'ribbon.customize_move_up\')} ${addedLabel}`}'));
  assert.ok(source.includes('aria-label={`${t(\'ribbon.customize_move_down\')} ${addedLabel}`}'));
  assert.ok(source.includes('disabled={index === 0}'), 'the first row cannot move up');
  assert.ok(source.includes('disabled={index === commands.length - 1}'), 'the last row cannot move down');
  assert.ok(source.includes('onClick={() => onMove(index, index - 1)}'));
  assert.ok(source.includes('onClick={() => onMove(index, index + 1)}'));
  assert.ok(source.includes('cm-customize__move cm-customize__reorder'),
    'the row reuses the move button style plus the compact reorder class');
  assert.ok(source.includes('className="cm-customize__remove"'));
  assert.ok(source.includes('aria-label={`${t(\'ribbon.customize_remove_from_tab\')} ${addedLabel}`}'));
  assert.ok(source.includes('onClick={() => onRemove(token)}'));
  assert.ok(source.includes('{t(\'ribbon.customize_move_up\')}'));
  assert.ok(source.includes('{t(\'ribbon.customize_move_down\')}'));
  assert.ok(source.includes('{t(\'ribbon.customize_remove_from_tab\')}'));
});

test('the shared list and drag helper add no command dispatch, IPC, storage, target mutation or CJK', async () => {
  const component = await readModule(COMPONENT);
  const helper = await readModule(HELPER);
  for (const [label, source] of [['component', component], ['helper', helper]]) {
    for (const token of [
      'invoke(', 'queueCadCommand', 'cad_command', 'fetch(', 'localStorage', 'sessionStorage',
      'indexedDB', '@tauri-apps', 'runCommand(', 'setTargetTabId', 'setCustomTabs', 'setAddErrorKey',
    ]) {
      assert.equal(source.includes(token), false, `${label} must not use ${token}`);
    }
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${label} must not hardcode CJK`);
  }
  assert.ok(helper.includes('export function addedCommandDropMove('));
  assert.ok(helper.includes('const from = commands.indexOf(source);'));
  assert.ok(helper.includes('if (from < 0 || from === target) return null;'));
  assert.ok(helper.includes('if (!Number.isInteger(target) || target < 0 || target >= commands.length) return null;'));
  assert.ok(helper.includes('return { from, to: target };'));
  assert.equal(helper.includes("from 'react'"), false, 'the helper stays plain data');
  assert.equal(component.includes("from 'react-dom'"), false, 'the list renders inline, not as a portal');
});

test('the shared list and helper stay within the file-size gate', async () => {
  const files = [
    ['AddedCommandsList.tsx', await readModule(COMPONENT)],
    ['added-command-drag.ts', await readModule(HELPER)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
