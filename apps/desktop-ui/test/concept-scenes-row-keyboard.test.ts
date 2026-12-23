// Concept Scenes panel row keyboard contract (round 151).
//
// A focused real scene row's main button answers F2 by opening that row's
// existing inline rename editor and Delete by opening the existing delete
// confirmation. Neither key submits a command or restores the scene; the
// confirm bar, the rename editor, the row menu, inputs and the row's nested
// buttons keep their own keys. There is no new command, IPC, host field or
// local scene data, and the shared stylesheet already scopes focus-visible.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const PANEL = 'domains/concept/ConceptScenesPanel.tsx';

function handlerSlice(source: string): string {
  const start = source.indexOf('const rowKeyTargetAllowed =');
  const end = source.indexOf('const problemText =');
  assert.ok(start >= 0 && end > start, 'row keyboard helpers stay between rowKeyTargetAllowed and problemText');
  return source.slice(start, end);
}

function sceneButtonSlice(source: string): string {
  const start = source.indexOf('className="concept-scenespanel__scene"');
  const end = source.indexOf('className="concept-scenespanel__delete"');
  assert.ok(start >= 0 && end > start, 'scene row button precedes its delete button');
  return source.slice(start, end);
}

test('the row main button wires F2/Delete to the existing rename and confirm states only', async () => {
  const source = await readModule(PANEL);
  const row = await readModule('domains/concept/ScenePanelRow.tsx');
  const handler = handlerSlice(source);
  const button = sceneButtonSlice(row);

  // The handler calls the existing local state setters and never a command.
  assert.ok(handler.includes('beginRename(rowName);'));
  assert.ok(handler.includes('requestDeleteConfirm(rowName);'));
  assert.ok(!handler.includes('submitAction'));
  assert.ok(!handler.includes('submitCommand'));
  assert.ok(!handler.includes('shell.'));
  assert.ok(!handler.includes('invoke'));
  assert.ok(!handler.includes('readScenes'));
  assert.ok(!handler.includes('setActiveScene'));
  assert.ok(!handler.includes('renameActiveScene'));
  // Delete is not a direct delete: only the confirmation state opens.
  assert.ok(!handler.includes("'delete'"));
  assert.ok(!handler.includes('sceneDeleteCommand'));

  // F2 and Delete both prevent the default action and stop propagation, so
  // neither reaches a browser/global shortcut nor triggers the row's restore.
  assert.equal(handler.split('event.preventDefault();').length - 1, 2);
  assert.equal(handler.split('event.stopPropagation();').length - 1, 2);
  assert.ok(handler.indexOf('event.preventDefault();') < handler.indexOf('beginRename(rowName);'));
  assert.ok(handler.lastIndexOf('event.preventDefault();') < handler.indexOf('requestDeleteConfirm(rowName);'));

  // Only the F2 and Delete keys are handled; everything else passes through.
  assert.ok(handler.includes("if (event.key !== 'F2' && event.key !== 'Delete') return;"));
  // IME composition and modifier-held keystrokes never open the row editor or
  // the delete confirmation.
  assert.ok(handler.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  assert.ok(handler.includes('event.ctrlKey || event.metaKey || event.altKey || event.shiftKey'));

  // The guard rejects text fields, confirmation bars, the rename editor, the
  // menu overlay and every nested row button except the row's own main button.
  assert.ok(handler.includes("target.closest('input, textarea, select') !== null"));
  assert.ok(handler.includes("target.closest('.concept-scenespanel__confirm') !== null"));
  assert.ok(handler.includes("target.closest('.concept-scenespanel__rename-editor') !== null"));
  assert.ok(handler.includes('const button = target.closest(\'button\');'));
  assert.ok(handler.includes("button === null || button.classList.contains('concept-scenespanel__scene')"));

  // Busy/playing/unavailable rows, an open rename editor, an open menu and an
  // open confirmation keep F2 inert; Delete also stays inert while editing or
  // while the menu is open.
  assert.ok(handler.includes(
    'if (restoreDisabled || renaming !== null || confirmDelete !== null || menu !== null) return;',
  ));
  assert.ok(handler.includes('if (restoreDisabled || renaming !== null || menu !== null) return;'));

  // The row main button keeps its real restore click and type=button, and only
  // this button carries the row key handler and the placeholder-free shortcut
  // names. aria-keyshortcuts advertises the arrow focus keys plus both row
  // keys while rename is available, and only Delete while another row's
  // confirmation is open.
  assert.equal(row.split('onRowKeyDown={event => { onRowKeyDown(scene.name, event); }}').length - 1, 1);
  assert.equal(source.split('onRowKeyDown={rowKeyDown}').length - 1, 1);
  assert.equal(button.split('type="button"').length - 1, 1);
  assert.ok(button.includes('aria-keyshortcuts={renameKeyReady ? \'ArrowUp ArrowDown Home End F2 Delete\' : deleteKeyReady ? \'Delete\' : undefined}'));
  assert.ok(button.includes('onClick={onRestore}'));
  assert.ok(source.includes("onRestore={name => { submitAction('restore', name); }}"));
  assert.ok(button.includes('disabled={restoreDisabled}'));
  assert.ok(row.includes('const renameKeyReady = !restoreDisabled && renaming === null'));
  assert.ok(row.includes('&& confirmDelete === null && !menuOpen;'));
  assert.ok(row.includes('const deleteKeyReady = !restoreDisabled && renaming === null && !menuOpen;'));
  assert.ok(!/SketchUp|Trimble|2026|2027/.test(button), 'no brand in the row shortcut copy');
});

test('the existing delete, confirm, rename and restore behavior is unchanged', async () => {
  const source = await readModule(PANEL);
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const menuHook = await readModule('domains/concept/useScenePanelMenu.ts');
  const renameHook = await readModule('domains/concept/useScenePanelRename.ts');
  const row = await readModule('domains/concept/ScenePanelRow.tsx');

  // One read site and one command funnel remain; keyboard handling adds no IPC.
  assert.equal(dataHook.split('readScenes(invoke)').length - 1, 1);
  assert.ok(!source.includes('readScenes(invoke)'), 'the read site lives in the data hook');
  assert.equal(source.split('shell.submitCommand(').length - 1, 1);
  assert.ok(!source.includes("invoke('"));
  assert.ok(!source.includes('cad_command'));
  assert.ok(!source.includes('localStorage'));

  // Row delete button only opens the existing confirmation; the confirm bar
  // still owns the only delete dispatch, and the row menu wiring is intact.
  assert.ok(source.includes('onDeleteRequest={requestDeleteConfirm}'));
  assert.ok(row.includes('onClick={onDeleteRequest}'));
  assert.ok(source.includes('onConfirmDelete={runDeleteConfirm}'));
  assert.ok(row.includes('onClick={onConfirmDelete}'));
  assert.ok(row.includes('confirming={confirmDelete === scene.name}'));
  assert.ok(row.includes('{confirming ? ('));
  assert.ok(source.includes('onContextMenu={openRowMenu}'));
  assert.ok(row.includes('onContextMenu={event => { onContextMenu(scene.name, event); }}'));
  assert.ok(source.includes("onRestore={name => { submitAction('restore', name); }}"));
  assert.ok(row.includes('onClick={onRestore}'));
  // The row menu's confirmDelete branch and its switch actions stay untouched.
  assert.ok(menuHook.includes("if (current.phase === 'confirmDelete') {"));
  assert.ok(menuHook.includes("setMenu({ ...current, phase: 'confirmDelete' });"));

  // The shared rename editor still validates and submits through the funnel;
  // F2 reuses beginRename, which resets the draft and closes sibling UI.
  const begin = renameHook.slice(
    renameHook.indexOf('const beginRename ='),
    renameHook.indexOf('const beginActiveRename ='),
  );
  assert.ok(begin.includes('if (restoreDisabled()) return;'));
  assert.ok(begin.includes('setRenaming(rowName);'));
  assert.ok(begin.includes('setRenameDraft(rowName);'));
  assert.ok(begin.includes('setConfirmDelete(null);'));
  assert.ok(!begin.includes('submitAction'));
  assert.ok(!begin.includes('submitCommand'));
  assert.ok(renameHook.includes("if (submitAction('rename', renaming, target)) setRenameProblem(null);"));
  assert.ok(dataHook.includes('renameActiveScene(documentLabel, current.name, stored)'));
  assert.ok(renameHook.includes('const beginActiveRename = () => {'));
  assert.ok(renameHook.includes('if (active === null) return;'));
  assert.ok(renameHook.includes('setRenaming(active); setRenameDraft(active);'));

  // Active scene bookkeeping keeps going through the shared store and the
  // fresh-read confirmation, not through either keyboard key.
  assert.ok(source.includes('setActiveScene(documentLabel, current.name);'));
  assert.ok(dataHook.includes('syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name));'));
  assert.ok(row.includes('const isActive = active === scene.name;'));
  assert.ok(row.includes('aria-current={isActive ? \'true\' : undefined}'));
  assert.ok(row.includes('data-active={isActive ? \'true\' : undefined}'));
});

test('focus-visible and keyboard entry stay inside the Scenes panel stylesheet', async () => {
  const css = await readModule('domains/concept/concept-scenes-panel.css');
  assert.match(css, /\.concept-scenespanel__scene:focus-visible \{[^}]*outline: 2px solid var\(--focus\)/);
  assert.ok(css.includes('outline-offset: -2px;'));
});
