// The grip session model: `cad_status.gripSession` parse, the status-bar badge
// and the shortcut menu's grip section.
//
// The block is the host's own projection of a clicked (hot) handle and its mode,
// so every reader here must be honest about what it knows: no fabricated mode
// when the block is absent, no invented capability (only the modes the host lists
// in `availableModes`), and no fake action on a row that cannot run.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  GRIP_HOT_COUNT_KEY,
  GRIP_MODE_PENDING_KEY,
  GRIP_MODE_MULTI_PENDING_KEY,
  GRIP_MULTI_MODE_TOKENS,
  GRIP_MODE_TOKENS,
  GRIP_OPTION_KEYS,
  gripMenuRows,
  gripModeAvailable,
  gripModeLabelKey,
  gripModeSupportsMulti,
  gripSessionBadge,
  gripSessionOf,
  parseGripSessionBlock,
} from '../src/cad/grip-session.ts';
import { buildContextMenu, menuItems } from '../src/commands/context-menu.ts';
import { toolCommandForKey } from '../src/commands/commands.ts';
import { readAppSource, readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

/** A live session in `Stretch`, the shape the host sends after a click. */
const HOT = Object.freeze({
  mode: 'stretch',
  availableModes: ['stretch', 'move', 'rotate', 'scale', 'mirror'],
  copy: false,
  base: null,
  basePicking: false,
  hotCount: 1,
});

const statusOf = (gripSession = HOT) => ({ documentLabel: 'fixture.dwg', gripSession });

test('an absent block is tolerated; a malformed one is a contract error', () => {
  // Absent / null: an older host and every idle moment keep parsing.
  parseGripSessionBlock({});
  parseGripSessionBlock({ gripSession: null });
  assert.equal(gripSessionOf({}), null);
  assert.equal(gripSessionOf({ gripSession: null }), null);

  // A well-formed block passes and reads back verbatim.
  parseGripSessionBlock({ gripSession: HOT });
  assert.deepEqual(gripSessionOf({ gripSession: HOT }), HOT);

  const bad = [
    { gripSession: 3 },
    { gripSession: [] },
    { gripSession: { ...HOT, mode: 'wrap' } },
    { gripSession: { ...HOT, mode: null } },
    { gripSession: { ...HOT, availableModes: 'stretch' } },
    { gripSession: { ...HOT, availableModes: ['stretch', 'teleport'] } },
    { gripSession: { ...HOT, copy: 'no' } },
    { gripSession: { ...HOT, hotCount: 0 } },
    { gripSession: { ...HOT, hotCount: 1.5 } },
    { gripSession: { ...HOT, base: [1, 2] } },
    { gripSession: { ...HOT, base: [1, Number.NaN, 3] } },
    { gripSession: { ...HOT, basePicking: 'yes' } },
  ];
  for (const payload of bad) {
    assert.throws(() => parseGripSessionBlock(payload), /CAD_STATUS_INVALID/, JSON.stringify(payload));
  }
});

test('the badge names the mode and never hides a pending one', () => {
  assert.equal(gripSessionBadge({}), null);
  const badge = gripSessionBadge(statusOf());
  assert.equal(badge.mode, 'stretch');
  assert.equal(badge.labelKey, 'grip.mode.stretch');
  assert.equal(badge.copy, false);
  assert.equal(badge.base, null);
  assert.equal(badge.basePicking, false);
  assert.equal(badge.hotCount, 1);
  assert.equal(badge.pendingKey, null, 'Stretch is wired, so nothing is pending');

  // All five modes are wired by the host: Rotate/Scale/Mirror are no longer
  // pending, and their badges carry no pending sentence.
  const rotate = gripSessionBadge(statusOf({ ...HOT, mode: 'rotate' }));
  assert.equal(rotate.mode, 'rotate');
  assert.equal(rotate.labelKey, 'grip.mode.rotate');
  assert.equal(rotate.pendingKey, null);
  for (const mode of ['scale', 'mirror'] as const) {
    const badge = gripSessionBadge(statusOf({ ...HOT, mode }));
    assert.equal(badge.mode, mode);
    assert.equal(badge.pendingKey, null, mode);
  }

  // A mode the host does NOT list in `availableModes` (an older host or a
  // genuinely unwired one) is still readable and carries the pending sentence:
  // the key only ever names a real capability gap.
  const older = gripSessionBadge(statusOf({
    ...HOT,
    mode: 'rotate',
    availableModes: ['stretch', 'move'],
  }));
  assert.equal(older.mode, 'rotate');
  assert.equal(older.pendingKey, GRIP_MODE_PENDING_KEY);

  // Copy is an option inside the mode, reported beside it (never a mode).
  const copying = gripSessionBadge(statusOf({ ...HOT, mode: 'move', copy: true }));
  assert.equal(copying.mode, 'move');
  assert.equal(copying.copy, true);
  assert.equal(copying.pendingKey, null);

  const picked = gripSessionBadge(statusOf({ ...HOT, base: [1, 2, 3], basePicking: false }));
  assert.deepEqual(picked.base, [1, 2, 3]);
  assert.equal(picked.basePicking, false);
  const picking = gripSessionBadge(statusOf({ ...HOT, basePicking: true }));
  assert.equal(picking.basePicking, true);
  assert.equal(copying.pendingKey, null);
});

test('the menu lists all five modes and both options with stable ids', () => {
  assert.deepEqual(gripMenuRows({}), [], 'no session, no section');

  const rows = gripMenuRows(statusOf());
  assert.deepEqual(rows.map(row => row.id), [
    'grip.cycle',
    'grip.mode.stretch', 'grip.mode.move', 'grip.mode.rotate', 'grip.mode.scale', 'grip.mode.mirror',
    'grip.copy', 'grip.basePoint',
  ]);
  // The one real action dispatches the same selector Space/Enter send.
  const cycle = rows[0];
  assert.equal(cycle.command, 'CONFIRM');
  assert.equal(cycle.enabled, true);
  assert.equal(cycle.key, 'grip.option.next');

  // The active mode is checked and cannot be re-run; the other wired modes are
  // disabled because this build has no "set mode directly" command (the cycle is
  // the only key path); a mode the host does not implement carries the pending
  // sentence instead.
  const byId = Object.fromEntries(rows.map(row => [row.id, row]));
  assert.equal(byId['grip.mode.stretch'].checked, true);
  assert.equal(byId['grip.mode.stretch'].enabled, false);
  assert.equal(byId['grip.mode.stretch'].command, null);
  assert.equal(byId['grip.mode.move'].checked, undefined);
  assert.equal(byId['grip.mode.move'].enabled, false);
  assert.equal(byId['grip.mode.move'].pendingKey, undefined, 'Move is wired, nothing to explain');
  for (const mode of ['rotate', 'scale', 'mirror']) {
    assert.equal(byId[`grip.mode.${mode}`].pendingKey, undefined, `${mode} is wired`);
    assert.equal(byId[`grip.mode.${mode}`].enabled, false, mode);
  }
  // A host that leaves Rotate unwired still gets the pending sentence on that
  // row only; the wired rows stay clean.
  const olderRows = Object.fromEntries(
    gripMenuRows(statusOf({
      ...HOT,
      mode: 'rotate',
      availableModes: ['stretch', 'move', 'scale', 'mirror'],
    })).map(row => [row.id, row]),
  );
  assert.equal(olderRows['grip.mode.rotate'].pendingKey, GRIP_MODE_PENDING_KEY);
  assert.equal(olderRows['grip.mode.rotate'].checked, true);
  assert.equal(olderRows['grip.mode.scale'].pendingKey, undefined);
  // The two options are real actions: the same selectors the C/B keys send.
  assert.equal(byId['grip.copy'].command, 'GRIPCOPY');
  assert.equal(byId['grip.copy'].enabled, true);
  assert.equal(byId['grip.copy'].pendingKey, undefined);
  assert.equal(byId['grip.copy'].checked, false);
  assert.equal(byId['grip.basePoint'].command, 'GRIPBASE');
  assert.equal(byId['grip.basePoint'].enabled, true);
  assert.equal(byId['grip.basePoint'].pendingKey, undefined);
  assert.equal(byId['grip.basePoint'].checked, false);
  assert.equal(byId['grip.basePoint'].key, GRIP_OPTION_KEYS.basePoint);

  // A picked base is checked; a pending pick says what the next click does.
  const pickedRows = Object.fromEntries(
    gripMenuRows(statusOf({ ...HOT, base: [1, 2, 3], basePicking: false }))
      .map(row => [row.id, row]),
  );
  assert.equal(pickedRows['grip.basePoint'].checked, true);
  assert.equal(pickedRows['grip.basePoint'].key, GRIP_OPTION_KEYS.basePoint);
  const pickingRows = Object.fromEntries(
    gripMenuRows(statusOf({ ...HOT, basePicking: true }))
      .map(row => [row.id, row]),
  );
  assert.equal(pickingRows['grip.basePoint'].key, GRIP_OPTION_KEYS.basePointPick);
  assert.equal(pickingRows['grip.basePoint'].command, 'GRIPBASE');
  assert.equal(pickingRows['grip.basePoint'].enabled, true);
});

test('the shortcut menu gains a leading grip section only while a grip is hot', () => {
  const idle = buildContextMenu({ selection: { count: 1 }, hasDocument: true });
  assert.deepEqual(idle.sections.map(section => section.id), [
    'repeat', 'recent', 'clipboard', 'selection', 'visibility', 'view', 'history', 'cancel',
  ]);

  const hot = buildContextMenu({ selection: { count: 1 }, hasDocument: true, gripSession: HOT });
  assert.deepEqual(hot.sections.map(section => section.id), [
    'grip', 'repeat', 'recent', 'clipboard', 'selection', 'visibility', 'view', 'history', 'cancel',
  ]);
  const gripItems = hot.sections[0].items;
  assert.deepEqual(gripItems.map(item => item.id), gripMenuRows(statusOf()).map(row => row.id));
  // The section is a real menu section: the shared flattening sees its rows.
  assert.ok(menuItems(hot).some(item => item.id === 'grip.cycle'));
  // Every row carries a catalog key that exists in both catalogs.
  for (const item of gripItems) {
    assert.equal(typeof en[item.key], 'string', `${item.key} (en)`);
    assert.equal(typeof zh[item.key], 'string', `${item.key} (zh)`);
    if (item.pendingKey !== undefined) {
      assert.equal(typeof en[item.pendingKey], 'string', `${item.pendingKey} (en)`);
      assert.equal(typeof zh[item.pendingKey], 'string', `${item.pendingKey} (zh)`);
    }
  }
});

test('Space and Enter cycle the mode only while a grip is hot', () => {
  // Without a hot grip the key table is exactly as before: Space does nothing and
  // Enter stays tool-only.
  assert.equal(toolCommandForKey(' ', {}), null);
  assert.equal(toolCommandForKey('Enter', {}), null);
  assert.equal(toolCommandForKey('Escape', {}), null);
  // A hot grip owns all three: Space/Enter are the host's mode cycle, Escape ends
  // the session.
  assert.equal(toolCommandForKey(' ', { gripSessionActive: true }), 'CONFIRM');
  assert.equal(toolCommandForKey('Enter', { gripSessionActive: true }), 'CONFIRM');
  assert.equal(toolCommandForKey('Escape', { gripSessionActive: true }), 'CANCEL');
  // A focused text field, an IME composition and an auto-repeat always win.
  assert.equal(toolCommandForKey(' ', { gripSessionActive: true, typing: true }), null);
  assert.equal(toolCommandForKey('Enter', { gripSessionActive: true, composing: true }), null);
  assert.equal(toolCommandForKey('Enter', { gripSessionActive: true, repeat: true }), null);
});

test('C and B send the real grip option selectors only while a grip is hot', () => {
  assert.equal(toolCommandForKey('c', {}), null);
  assert.equal(toolCommandForKey('b', {}), null);
  assert.equal(toolCommandForKey('c', { gripSessionActive: true }), 'GRIPCOPY');
  assert.equal(toolCommandForKey('C', { gripSessionActive: true }), 'GRIPCOPY');
  assert.equal(toolCommandForKey('b', { gripSessionActive: true }), 'GRIPBASE');
  assert.equal(toolCommandForKey('B', { gripSessionActive: true }), 'GRIPBASE');
  // Modifiers, text entry, IME composition and auto-repeat win over the plain key.
  assert.equal(toolCommandForKey('c', { gripSessionActive: true, ctrlKey: true }), null);
  assert.equal(toolCommandForKey('b', { gripSessionActive: true, metaKey: true }), null);
  assert.equal(toolCommandForKey('b', { gripSessionActive: true, altKey: true }), null);
  assert.equal(toolCommandForKey('c', { gripSessionActive: true, typing: true }), null);
  assert.equal(toolCommandForKey('b', { gripSessionActive: true, composing: true }), null);
  assert.equal(toolCommandForKey('c', { gripSessionActive: true, repeat: true }), null);
  // A tool owns the keyboard even while the session state still exists.
  assert.equal(toolCommandForKey('c', { gripSessionActive: true, toolActive: true }), null);
  assert.equal(toolCommandForKey('b', { gripSessionActive: true, toolActive: true }), null);
  // An armed drag owns the pointer/mode until its release.
  assert.equal(toolCommandForKey('c', { gripSessionActive: true, gripDragActive: true }), null);
  // An older block without basePicking still parses and reports the default.
  const older = { ...HOT } as Record<string, unknown>;
  delete older.basePicking;
  assert.equal(gripSessionOf({ gripSession: older })?.basePicking, false);
});

test('every mode has a bilingual label and the spec tokens are the documented order', () => {
  assert.deepEqual([...GRIP_MODE_TOKENS], ['stretch', 'move', 'rotate', 'scale', 'mirror']);
  for (const mode of GRIP_MODE_TOKENS) {
    const key = gripModeLabelKey(mode);
    assert.equal(key, `grip.mode.${mode}`);
    assert.equal(typeof en[key], 'string', `${key} (en)`);
    assert.equal(typeof zh[key], 'string', `${key} (zh)`);
    // No product name and no year in user-visible copy.
    assert.doesNotMatch(en[key], /AutoCAD|2024/i);
    assert.doesNotMatch(zh[key], /AutoCAD|2024/i);
  }
  for (const key of [
    GRIP_OPTION_KEYS.copy,
    GRIP_OPTION_KEYS.basePoint,
    GRIP_OPTION_KEYS.basePointPick,
    'grip.option.pending',
  ]) {
    assert.equal(typeof en[key], 'string', `${key} (en)`);
    assert.equal(typeof zh[key], 'string', `${key} (zh)`);
    assert.doesNotMatch(en[key], /AutoCAD|2024/i);
    assert.doesNotMatch(zh[key], /AutoCAD|2024/i);
  }
  // Capability is the host's list, never the full token set.
  const session = gripSessionOf({ gripSession: HOT });
  assert.equal(gripModeAvailable(session, 'move'), true);
  assert.equal(gripModeAvailable(session, 'mirror'), true);
  const olderSession = gripSessionOf({
    gripSession: { ...HOT, availableModes: ['stretch', 'move'] },
  });
  assert.equal(gripModeAvailable(olderSession, 'mirror'), false);
});

test('the chrome routes the keys from the status block, not from a local copy', async () => {
  // The shell reads the block through the model and passes the flag to the key
  // table; the badge is read from the same status. No second session exists.
  const app = await readAppSource();
  assert.match(app, /gripSessionOf\(status\)/, 'App reads the block through the model');
  assert.match(app, /gripSessionActive/, 'App passes the flag to the shortcuts');
  const shortcuts = await readModule('shell/use-shell-shortcuts.ts');
  assert.match(shortcuts, /gripSessionActive/, 'the shell forwards the flag');
  assert.match(shortcuts, /gripSessionActive,\n\s+promptPending/, 'it reaches the key table');
  const statusBar = await readModule('components/StatusBar.tsx');
  assert.match(statusBar, /gripSessionBadge\(shell\.status\)/, 'the badge reads the status');
  assert.match(statusBar, /data-grip-mode/, 'the badge exposes the mode token');
  assert.match(statusBar, /data-grip-base/, 'the badge exposes the base-point state');
  assert.match(statusBar, /data-grip-hot-count/, 'the badge exposes the real hot count');
  assert.match(statusBar, /status\.grip_session\.count/, 'the badge shows a count chip for multiple hot grips');
  assert.match(shortcuts, /ctrlKey: event\.ctrlKey/, 'the modifiers reach the key table');
});

test('multiple hot grips report their count and only Stretch/Move stay committable', () => {
  const multi = { ...HOT, hotCount: 3 };
  parseGripSessionBlock({ gripSession: multi });
  const badge = gripSessionBadge(statusOf(multi));
  assert.equal(badge.hotCount, 3);
  assert.equal(badge.pendingKey, null, 'Stretch commits with multiple hot grips');
  assert.equal(gripSessionBadge(statusOf({ ...multi, mode: 'move' })).pendingKey, null);
  for (const mode of ['rotate', 'scale', 'mirror'] as const) {
    const blocked = gripSessionBadge(statusOf({ ...multi, mode }));
    assert.equal(blocked.mode, mode);
    assert.equal(blocked.pendingKey, GRIP_MODE_MULTI_PENDING_KEY, mode);
  }
  // One hot grip keeps the single-hot answer: Rotate/Scale/Mirror are wired.
  assert.equal(gripSessionBadge(statusOf({ ...HOT, mode: 'rotate' })).pendingKey, null);

  // The menu keeps every single-hot row unchanged and adds one multi-hot count
  // row plus the multi pending sentence on the single-hot-only modes.
  const single = gripMenuRows(statusOf()).map(row => row.id);
  assert.ok(!single.includes('grip.hotCount'), 'no count row for one hot grip');
  const rows = gripMenuRows(statusOf(multi));
  const byId = Object.fromEntries(rows.map(row => [row.id, row]));
  assert.equal(byId['grip.hotCount'].key, GRIP_HOT_COUNT_KEY);
  assert.equal(byId['grip.hotCount'].enabled, false);
  assert.equal(byId['grip.hotCount'].command, null);
  assert.equal(byId['grip.mode.stretch'].pendingKey, undefined);
  assert.equal(byId['grip.mode.move'].pendingKey, undefined);
  for (const mode of ['rotate', 'scale', 'mirror'] as const) {
    assert.equal(byId[`grip.mode.${mode}`].pendingKey, GRIP_MODE_MULTI_PENDING_KEY, mode);
  }

  // Capability helper is the same set the host names.
  assert.deepEqual([...GRIP_MULTI_MODE_TOKENS], ['stretch', 'move']);
  assert.equal(gripModeSupportsMulti('stretch'), true);
  assert.equal(gripModeSupportsMulti('move'), true);
  for (const mode of ['rotate', 'scale', 'mirror'] as const) {
    assert.equal(gripModeSupportsMulti(mode), false, mode);
  }
  // New bilingual keys exist and never name a product or a year.
  for (const key of [GRIP_MODE_MULTI_PENDING_KEY, GRIP_HOT_COUNT_KEY, 'status.grip_session.count']) {
    assert.equal(typeof en[key], 'string', `${key} (en)`);
    assert.equal(typeof zh[key], 'string', `${key} (zh)`);
    assert.doesNotMatch(en[key], /AutoCAD|2024/i);
    assert.doesNotMatch(zh[key], /AutoCAD|2024/i);
  }
  // The badge count chip is formatted with the real count.
  assert.match(en['status.grip_session.count'], /\{count\}/);
  assert.match(zh['status.grip_session.count'], /\{count\}/);
});
