// Concept Scenes panel row menu and delete-confirmation hook split (round 189).
//
// The controlled row menu state, the delete confirmation state, the row/model
// derivation, the pointer and keyboard open paths, dismiss with focus return,
// the action dispatch, the inline delete confirmation handlers and the
// vanished-row close effect live in `useScenePanelMenu.ts`; the panel body
// keeps the read state, pending action, problem, rename editor, selection,
// keyboard navigation, playback hook binding, the public `ScenesBody` export
// and the one command funnel. This suite pins the hook exports, the exact
// import set, the no-cycle rule, the state and effect ownership, the hook call
// position, the open/run/close ordering, the line budget and the absence of a
// second command, IPC, storage, copy or stylesheet.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import { BANNED, CODE_BANNED, HOOK, PANEL, importSet, menuHookOf, physicalLines, stateHookOf, withoutComments } from "./confirmation-named.ts";

test('the hooks preserve open, gate, dismiss, focus-return and delete-confirm ordering', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);
  const renameHook = await readModule('domains/concept/useScenePanelRename.ts');

  // State hook internal order: menu, confirmation, request and cancel, return.
  const stateHook = stateHookOf(hook);
  const menuStateAt = stateHook.indexOf('const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);');
  const confirmStateAt = stateHook.indexOf('const [confirmDelete, setConfirmDelete] = useState<string | null>(null);');
  const requestAt = stateHook.indexOf('const requestDeleteConfirm =');
  const cancelAt = stateHook.indexOf('const cancelDeleteConfirm =');
  const stateReturnAt = stateHook.indexOf('  return {');
  assert.ok(
    menuStateAt > 0 && menuStateAt < confirmStateAt && confirmStateAt < requestAt
      && requestAt < cancelAt && cancelAt < stateReturnAt,
    'state hook keeps menu, confirmation, request and cancel in order',
  );

  // Menu hook internal registration and handler order.
  const menuHook = menuHookOf(hook);
  const effectAt = menuHook.indexOf('useEffect(() => {');
  const rowAt = menuHook.indexOf('const menuRow = menu === null');
  const modelAt = menuHook.indexOf('const menuModel = menu !== null && menuRow !== null');
  const keyAt = menuHook.indexOf('const openRowMenuByKey =');
  const openAt = menuHook.indexOf('const openRowMenu =');
  const dismissAt = menuHook.indexOf('const dismissRowMenu =');
  const runAt = menuHook.indexOf('const runRowMenu =');
  const deleteAt = menuHook.indexOf('const runDeleteConfirm =');
  const returnAt = menuHook.indexOf('  return {');
  assert.ok(
    effectAt > 0 && effectAt < rowAt && rowAt < modelAt && modelAt < keyAt
      && keyAt < openAt && openAt < dismissAt && dismissAt < runAt
      && runAt < deleteAt && deleteAt < returnAt,
    'effect, model and handlers keep their order',
  );
  assert.ok(menuHook.includes('  }, [menu, readState]);'), 'the close effect keeps its exact dependencies');
  assert.ok(
    menuHook.includes('if (readState.phase !== \'ready\' || readState.answer === null) return;'),
    'the close effect only checks ready answers',
  );
  assert.ok(
    menuHook.includes('if (!readState.answer.scenes.some(scene => scene.name === menu.rowName)) setMenu(null);'),
    'a vanished row still closes its menu through the same condition',
  );
  assert.ok(
    menuHook.indexOf('if (readState.phase !== \'ready\' || readState.answer === null) return;')
      < menuHook.indexOf('setMenu(null);', effectAt),
  );

  // Keyboard entry: only the row button, consumed gesture, gate before anchor.
  const keyBody = menuHook.slice(keyAt, openAt);
  assert.ok(keyBody.includes('sceneRowContextMenuKey('));
  assert.ok(keyBody.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  assert.ok(keyBody.includes('{ ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey }'));
  assert.ok(keyBody.includes('event.target !== event.currentTarget'));
  assert.ok(keyBody.includes("if (!event.currentTarget.classList.contains('concept-scenespanel__scene')) return false;"));
  assert.ok(keyBody.indexOf('key === null') < keyBody.indexOf('event.preventDefault();'));
  assert.ok(keyBody.indexOf('event.preventDefault();') < keyBody.indexOf('event.stopPropagation();'));
  assert.ok(keyBody.indexOf('event.stopPropagation();') < keyBody.indexOf('const allowed = sceneRowMenuAllowed({'));
  for (const gateField of [
    'playing: playingRef.current,',
    'restoreDisabled,',
    'renaming,',
    'confirming: confirmDelete !== null,',
    'menuOpen: menu !== null',
  ]) {
    assert.ok(keyBody.includes(gateField), `gate ${gateField}`);
  }
  assert.ok(keyBody.includes('if (!allowed) return true;'), 'blocked gestures are still consumed');
  assert.ok(keyBody.indexOf('getBoundingClientRect()') < keyBody.indexOf('setMenu({'));
  assert.ok(keyBody.includes('rowName,'));
  assert.ok(keyBody.includes('x: anchor.x,'));
  assert.ok(keyBody.includes('y: anchor.y,'));
  assert.ok(keyBody.includes("phase: 'main',"));
  assert.ok(keyBody.includes('trigger: event.currentTarget'));
  assert.ok(keyBody.includes('return true;'));
  assert.ok(!keyBody.includes('submitAction'));
  assert.ok(!keyBody.includes('beginRename'));
  assert.ok(!keyBody.includes('setConfirmDelete'));

  // Pointer entry: playback first ends, the same guards, pointer coordinates.
  const openBody = menuHook.slice(openAt, dismissAt);
  assert.ok(openBody.indexOf('event.preventDefault();') < openBody.indexOf('event.stopPropagation();'));
  assert.ok(
    openBody.indexOf('event.stopPropagation();')
      < openBody.indexOf('if (playingRef.current) { stopPlayback(); return; }'),
  );
  assert.ok(
    openBody.indexOf('if (playingRef.current) { stopPlayback(); return; }')
      < openBody.indexOf('if (restoreDisabled || renaming) return;'),
  );
  for (const needle of [
    "const button = target.closest('button');",
    "if (button !== null && !button.classList.contains('concept-scenespanel__scene')) return;",
    "if (target.closest('input, textarea, select') !== null) return;",
    "if (target.closest('.concept-scenespanel__confirm') !== null) return;",
    "if (target.closest('.concept-scenespanel__rename-editor') !== null) return;",
    'querySelector<HTMLButtonElement>(',
    "'.concept-scenespanel__scene',",
    'setConfirmDelete(null);',
    'setMenu({',
    'rowName,',
    'x: event.clientX,',
    'y: event.clientY,',
    "phase: 'main',",
    'trigger,',
  ]) {
    assert.ok(openBody.includes(needle), needle);
  }
  assert.ok(openBody.indexOf('querySelector<HTMLButtonElement>(') < openBody.indexOf('setConfirmDelete(null);'));
  assert.ok(openBody.indexOf('setConfirmDelete(null);') < openBody.indexOf('setMenu({'));
  assert.ok(!openBody.includes('submitAction'));
  assert.ok(!openBody.includes('getBoundingClientRect'));
  assert.ok(!openBody.includes('beginRename'));

  // Dismiss: the trigger is read before clearing, focus returns afterwards.
  const dismissBody = menuHook.slice(dismissAt, runAt);
  assert.ok(dismissBody.indexOf('const trigger = menu?.trigger ?? null;') < dismissBody.indexOf('setMenu(null);'));
  assert.ok(dismissBody.indexOf('setMenu(null);') < dismissBody.indexOf('if (restoreFocus) trigger?.focus?.({ preventScroll: true });'));
  assert.equal(menuHook.split('if (restoreFocus) trigger?.focus?.({ preventScroll: true });').length - 1, 1);
  assert.ok(!dismissBody.includes('submitAction'));

  // Run: delete keeps its confirming second step; rename closes the menu
  // before opening the editor; restore/update dispatch through the body.
  const runBody = menuHook.slice(runAt, deleteAt);
  assert.ok(runBody.includes('if (current === null || row === null || !item.enabled) {'));
  assert.ok(runBody.includes("if (current.phase === 'confirmDelete') {"));
  assert.ok(runBody.indexOf('dismissRowMenu(true);') < runBody.indexOf('if (item.id === SCENE_TAB_MENU_CONFIRM_ITEMS.confirm) {'));
  assert.ok(runBody.indexOf('if (item.id === SCENE_TAB_MENU_CONFIRM_ITEMS.confirm) {') < runBody.indexOf("submitAction('delete', row.name);"));
  for (const needle of [
    'case SCENE_TAB_MENU_ITEMS.restore:',
    "submitAction('restore', row.name);",
    'case SCENE_TAB_MENU_ITEMS.update:',
    "submitAction('update', row.name);",
    'case SCENE_TAB_MENU_ITEMS.rename:',
    'beginRename(row.name);',
    'case SCENE_TAB_MENU_ITEMS.delete:',
    "setMenu({ ...current, phase: 'confirmDelete' });",
    'default:',
    'setMenu(null);',
  ]) {
    assert.ok(runBody.includes(needle), needle);
  }
  const renameCase = runBody.slice(
    runBody.indexOf('case SCENE_TAB_MENU_ITEMS.rename:'),
    runBody.indexOf('case SCENE_TAB_MENU_ITEMS.delete:'),
  );
  assert.ok(renameCase.indexOf('setMenu(null);') < renameCase.indexOf('beginRename(row.name);'));
  assert.ok(!runBody.includes('setActiveScene'));
  assert.ok(!runBody.includes('renameActiveScene'));
  assert.ok(!runBody.includes('submitCommand'));
  const deleteBody = menuHook.slice(deleteAt, returnAt);
  assert.ok(deleteBody.includes('submitAction(\'delete\', rowName);'));

  // The body's hook call position and effect order stay as before: the
  // playback hook still runs before the document reset/read effects, the menu
  // hook (and its close effect) registers after the read effect and before the
  // settle effect, and the handlers/command funnel still read this render's
  // callbacks after the early no-document return.
  const bodyMarkers = [
    '} = useScenePanelMenuState();',
    'const editing = renaming !== null || confirmDelete !== null || menu !== null;',
    'const playAvailable = scenePlayAvailable({',
    '} = useScenesPlayback({',
    'const busy = actionBusy || playing;',
    'const restoreDisabled = !canScene || busy;',
    '// A new drawing starts with no local selection',
    'useScenesPanelRead({',
    '} = useScenePanelMenu({',
    '// Settle the in-flight request',
    'return <p className="concept-panel__hint">{t(\'concept.scenes.no_document\')}</p>;',
    'const submitAction = (',
    'submitActionRef.current = submitAction;',
    'const rowKeyDown = (rowName: string, event: React.KeyboardEvent<HTMLButtonElement>) => {',
    'const problemText = problem === null',
  ];
  let previous = -1;
  for (const marker of bodyMarkers) {
    const at = panel.indexOf(marker);
    assert.ok(at > previous, `body order: ${marker}`);
    previous = at;
  }
  for (const option of [
    '    readState: state,',
    '    scenes,',
    '    active,',
    '    canScene,',
    '    busy,',
    '    ready,',
    '    restoreDisabled,',
    '    renaming: renaming !== null,',
    '    playingRef,',
    '    stopPlayback,',
    '    submitAction: (kind, name) => submitAction(kind, name),',
    '    beginRename: name => beginRename(name),',
    '    menu,',
    '    setMenu,',
    '    confirmDelete,',
    '    setConfirmDelete,',
  ]) {
    assert.ok(panel.includes(option), option);
  }

  // The row key handler still tries navigation, then the keyboard menu, then
  // F2/Delete; Delete only records the confirmation row through the hook.
  const rowHandler = panel.slice(
    panel.indexOf('const rowKeyDown ='),
    panel.indexOf('const problemText = problem === null'),
  );
  const navAt = rowHandler.indexOf('if (navigateRow(rowName, event)) return;');
  const menuAt = rowHandler.indexOf('if (openRowMenuByKey(rowName, event)) return;');
  const keysAt = rowHandler.indexOf("if (event.key !== 'F2' && event.key !== 'Delete') return;");
  assert.ok(navAt >= 0 && menuAt > navAt && keysAt > menuAt, 'row key ordering');
  assert.ok(rowHandler.includes('beginRename(rowName);'));
  assert.ok(rowHandler.includes('requestDeleteConfirm(rowName);'));
  assert.equal(rowHandler.split('event.preventDefault();').length - 1, 2);
  assert.equal(rowHandler.split('event.stopPropagation();').length - 1, 2);

  // The rename editor still closes the menu and any confirmation itself.
  const begin = renameHook.slice(
    renameHook.indexOf('const beginRename ='),
    renameHook.indexOf('const beginActiveRename ='),
  );
  for (const needle of [
    'if (restoreDisabled()) return;',
    'setMenu(null);',
    'setProblem(null);',
    'setRenaming(rowName);',
    'setRenameDraft(rowName);',
    'setRenameProblem(null);',
    'setConfirmDelete(null);',
  ]) {
    assert.ok(begin.includes(needle), needle);
  }
  assert.ok(!begin.includes('submitAction'));
});

test('the menu model stays on real row facts and the body keeps the confirm copy', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);
  const menuHook = menuHookOf(hook);

  assert.ok(menuHook.includes('    : (scenes.find(scene => scene.name === menu.rowName) ?? null);'));
  const model = menuHook.slice(
    menuHook.indexOf('const menuModel = menu !== null && menuRow !== null'),
    menuHook.indexOf('// Shift+F10 / ContextMenu'),
  );
  assert.ok(model.indexOf("menu.phase === 'confirmDelete'") < model.indexOf('sceneTabDeleteConfirmMenu({'));
  for (const needle of [
    'name: menuRow.name,',
    'activeName: active,',
    'canScene,',
    'busy,',
    'ready,',
    'renaming,',
  ]) {
    assert.equal(model.split(needle).length - 1, 2, `both menu models carry ${needle}`);
  }
  assert.ok(model.includes('buildSceneTabMenu({'));
  assert.ok(model.includes('    : null;'));

  assert.ok(panel.includes("const menuMessage = menu !== null && menuRow !== null && menu.phase === 'confirmDelete'"));
  assert.ok(panel.includes("t('concept.scenes.delete_confirm', { name: menuRow.name })"));
  assert.ok(panel.includes('menu !== null && menuRow !== null && menuModel !== null'));
  assert.ok(panel.includes('<ScenePanelContextMenu'));
  assert.equal(panel.split('<ScenePanelContextMenu').length - 1, 1, 'one overlay render site');
});

test('both split files stay within the line budget and carry no brand or development wording', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);

  const panelLines = physicalLines(panel);
  const hookLines = physicalLines(hook);
  assert.ok(panelLines >= 380 && panelLines <= 450, `ConceptScenesPanel.tsx is ${panelLines} lines`);
  assert.ok(panelLines < 1000, 'panel body under the code-file ceiling');
  assert.ok(hookLines > 0 && hookLines < 1000, `useScenePanelMenu.ts is ${hookLines} lines`);

  for (const [name, source, banned] of [
    ['ConceptScenesPanel.tsx', panel, CODE_BANNED],
    ['useScenePanelMenu.ts', hook, BANNED],
  ] as const) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(withoutComments(source), banned, `${name}: no brand or development wording`);
    assert.ok(!source.includes("invoke('cad_command'"), `${name}: no direct command invoke`);
    assert.ok(!source.includes('window.confirm'), `${name}: no browser confirm`);
    assert.ok(!source.includes('localStorage'), `${name}: no local persistence`);
  }
});
