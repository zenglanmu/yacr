// Tool Palettes: the View Options host-backed preference, its strict parse and
// read-back, the dialog draft/cancel/failure paths, the two read-only tool
// dialogs, the palette menu and the redraw the view style actually drives.
//
// Nothing here mounts React, runs a host or paints a pixel. What is pinned is the
// part that would be wrong silently: a view style that stopped redrawing the
// palette, a size stop that no longer reached the glyph, an `OK` that applied
// nothing or a write that was never confirmed (or a `Cancel` that wrote anyway),
// an older host that got written to as if it persisted the choice, a menu entry
// that opened a dialog nobody built, a Tool Properties row that filled an absent
// field with a plausible value, and copy that named the reference product.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import {
  TOOL_PALETTES_APPLY_TO,
  TOOL_PALETTES_FLYOUT_SHAPES,
  TOOL_PALETTES_ICON_PX,
  TOOL_PALETTES_IMAGE_SIZES,
  TOOL_PALETTES_MENU,
  TOOL_PALETTES_PALETTE_COUNT,
  TOOL_PALETTES_VIEW_DEFAULT,
  TOOL_PALETTES_VIEW_SETTING_KEY,
  TOOL_PALETTES_VIEW_STYLES,
  formatToolPoint,
  normalizeViewState,
  parseToolPalettesViewSetting,
  resetToolPalettesView,
  selectedBlockRow,
  setToolPalettesView,
  subscribeToolPalettesView,
  toolAdmission,
  toolPalettesIconPx,
  toolPalettesIsList,
  toolPalettesMenuRealEntries,
  toolPalettesShowsText,
  toolPalettesTileMinWidthPx,
  toolPalettesViewEquals,
  toolPalettesViewSettingPayload,
  toolPalettesViewSnapshot,
  toolPropertiesModel,
  viewOptionsCancel,
  viewOptionsDirty,
  viewOptionsDraft,
  viewOptionsOk,
} from '../src/tools/tool-palettes.ts';
import {
  applyToolPalettesViewPreference,
  readToolPalettesViewFromSnapshot,
  readToolPalettesViewPreference,
  writeToolPalettesViewPreference,
} from '../src/tools/tool-palettes-prefs.ts';
import { readCatalog, readModule } from './helpers.ts';
import { NEW_KEYS, en, t, viewState, zh } from "./dialog-offers.ts";

test('the dialog shell keeps the palette alive on Escape', async () => {
  const shell = await readModule('components/ToolPalettesDialogShell.tsx');
  // The palette's own Escape listener lives on the window in the bubble phase;
  // the shell consumes the press in the capture phase first.
  assert.ok(shell.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(shell.includes('event.stopPropagation()'));
  assert.ok(shell.includes('useConfirmDialogFocus'), 'the trap and focus restore are shared');
  assert.ok(shell.includes('role="dialog"'));
  assert.ok(shell.includes('aria-modal="true"'));
});

test('no new source names the reference product, and none hardcodes copy', async () => {
  const sources = await Promise.all([
    readModule('tools/tool-palettes.ts'),
    readModule('components/ToolPalettesPanel.tsx'),
    readModule('components/ToolPalettesDialogShell.tsx'),
    readModule('components/ToolPalettesViewOptionsDialog.tsx'),
    readModule('components/ToolPalettesToolPropertiesDialog.tsx'),
    readModule('components/ToolPalettesFlyoutOptionsDialog.tsx'),
  ]);
  for (const source of sources) {
    assert.equal(/AutoCAD/i.test(source), false, 'no reference product name');
    assert.equal(/2024/.test(source), false, 'no reference release name');
    assert.equal(/[\u4e00-\u9fff]/.test(source), false, 'no hardcoded CJK copy');
  }
});

test('every new key exists in both languages with the same placeholders', () => {
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of NEW_KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const a = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
    assert.equal(/AutoCAD/i.test(zh[key]) || /AutoCAD/i.test(en[key]), false, `${key} names no product`);
  }
  // The placeholder-bearing new keys are the OK tooltip and the error line.
  assert.match(t('toolpalettes.view.ok_hint', { px: 24 }), /24/);
  assert.match(t('toolpalettes.view.ok_hint', { px: 16 }), /16/);
  assert.match(t('toolpalettes.view.ok_hint_session', { px: 24 }), /24/);
  assert.match(
    t('toolpalettes.view.write_failed', { error: 'settings.not_persisted: read-only' }),
    /settings\.not_persisted: read-only/,
    'the failure line shows the host error verbatim',
  );
  // Every View Options string is user-facing: no reference product/release name,
  // no developer note about this build or the preference file.
  for (const key of Object.keys(en).filter(key => key.startsWith('toolpalettes.view.'))) {
    const copy = `${en[key]} ${zh[key]}`;
    assert.equal(
      /AutoCAD|2024|this build|this host|not modelled|not modeled|preference\.json|reference|本版本|本构建|本宿主|未建模|参考/.test(copy),
      false,
      `${key} stays user-facing: ${copy}`,
    );
  }
});

// --- host-backed preference: strict parse, read, write/read-back, old host ------

/** A minimal fake of the two settings IPCs, with an in-memory durable snapshot. */
function createHost(initial, options = {}) {
  let snapshot = initial;
  let waitingReads = options.waitingReads ?? 0;
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    if (command === 'cad_settings') {
      if (waitingReads > 0) {
        waitingReads -= 1;
        throw new Error('cad_waiting');
      }
      if (options.readError) throw new Error(options.readError);
      return snapshot;
    }
    if (command === 'cad_set_setting') {
      if (options.writeError) throw new Error(options.writeError);
      if (options.refuseWrite) return { accepted: false };
      if (!options.ignoreWrite) {
        const parsed = JSON.parse(String(args.value));
        const base = snapshot !== null && typeof snapshot === 'object' ? snapshot : {};
        snapshot = { ...base, toolPalettesView: parsed };
      }
      return { accepted: true };
    }
    throw new Error(`unexpected command ${command}`);
  };
  return { invoke, calls, snapshot: () => snapshot };
}

const NEXT_VIEW = { style: 'iconOnly', size: 'large', applyTo: 'allPalettes' };

test('the setting key is the root toolPalettesView leaf and its payload is strict JSON text', () => {
  assert.equal(TOOL_PALETTES_VIEW_SETTING_KEY, 'toolPalettesView');
  const payload = toolPalettesViewSettingPayload({ style: 'iconOnly', size: 'large', applyTo: 'allPalettes' });
  assert.equal(payload, '{"style":"iconOnly","size":"large","applyTo":"allPalettes"}');
  // Normalization still protects the payload from an out-of-range draft built in code.
  assert.equal(
    toolPalettesViewSettingPayload({ style: 'details', size: 'large', applyTo: 'allPalettes' }),
    '{"style":"iconWithText","size":"large","applyTo":"allPalettes"}',
  );
});

test('the host preference parses strictly: exactly three closed fields, no per-field fallback', () => {
  assert.deepEqual(
    { ...parseToolPalettesViewSetting({ style: 'iconOnly', size: 'large', applyTo: 'allPalettes' }) },
    NEXT_VIEW,
  );
  const invalid = [
    { style: 'list', size: 'medium' },
    { style: 'list', size: 'medium', applyTo: 'allPalettes', extra: true },
    { style: 'details', size: 'medium', applyTo: 'currentPalette' },
    { style: 'list', size: 'huge', applyTo: 'currentPalette' },
    { style: 'list', size: 'medium', applyTo: 'somePalettes' },
    { style: 'List', size: 'medium', applyTo: 'allPalettes' },
    { style: 'list', size: 'medium ', applyTo: 'allPalettes' },
    null, undefined, 'list', 42, [], ['list', 'medium', 'allPalettes'],
  ];
  for (const value of invalid) {
    assert.equal(parseToolPalettesViewSetting(value), null, JSON.stringify(value));
  }
  assert.equal(
    toolPalettesViewEquals(
      { style: 'list', size: 'small', applyTo: 'currentPalette' },
      { style: 'list', size: 'small', applyTo: 'currentPalette' },
    ),
    true,
  );
  assert.equal(
    toolPalettesViewEquals(
      { style: 'list', size: 'small', applyTo: 'currentPalette' },
      { style: 'list', size: 'small', applyTo: 'allPalettes' },
    ),
    false,
  );
});

test('a snapshot without toolPalettesView is an older host; a malformed one is invalid', () => {
  assert.deepEqual(readToolPalettesViewFromSnapshot({}), { kind: 'absent' });
  assert.deepEqual(readToolPalettesViewFromSnapshot({ grid: true, theme: 'dark' }), { kind: 'absent' });
  assert.deepEqual(
    readToolPalettesViewFromSnapshot({ toolPalettesView: { style: 'iconOnly', size: 'large', applyTo: 'allPalettes' } }),
    { kind: 'available', view: NEXT_VIEW },
  );
  for (const bad of [
    null,
    'settings',
    { toolPalettesView: null },
    { toolPalettesView: { style: 'details', size: 'medium', applyTo: 'currentPalette' } },
    { toolPalettesView: { style: 'list', size: 'medium' } },
    { toolPalettesView: { style: 'list', size: 'medium', applyTo: 'allPalettes', extra: true } },
  ]) {
    assert.deepEqual(readToolPalettesViewFromSnapshot(bad), { kind: 'invalid' }, JSON.stringify(bad));
  }
});

test('the host read retries cad_waiting and reports absent, invalid, failure and value', async () => {
  const waiting = createHost({ toolPalettesView: NEXT_VIEW }, { waitingReads: 2 });
  const read = await readToolPalettesViewPreference(waiting.invoke, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.deepEqual(read, { kind: 'available', view: NEXT_VIEW });
  assert.equal(waiting.calls.length, 3, 'two waiting reads then the snapshot');

  const oldHost = createHost({});
  assert.deepEqual(await readToolPalettesViewPreference(oldHost.invoke, { attempts: 1 }), { kind: 'absent' });

  const malformed = createHost({ toolPalettesView: { style: 'details', size: 'medium', applyTo: 'currentPalette' } });
  assert.deepEqual(await readToolPalettesViewPreference(malformed.invoke, { attempts: 1 }), { kind: 'invalid' });

  const failed = createHost({}, { readError: 'cad_settings offline' });
  assert.deepEqual(
    await readToolPalettesViewPreference(failed.invoke, { attempts: 1 }),
    { kind: 'failed', error: 'cad_settings offline' },
  );
});

test('OK writes cad_set_setting, confirms the read-back, and never reports an unconfirmed value', async () => {
  const host = createHost({ toolPalettesView: { style: 'iconWithText', size: 'medium', applyTo: 'currentPalette' } });
  const commit = await writeToolPalettesViewPreference(host.invoke, NEXT_VIEW, {
    attempts: 2,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.deepEqual(commit, { kind: 'persisted', view: NEXT_VIEW });
  assert.equal(host.calls[0].command, 'cad_set_setting');
  assert.deepEqual(host.calls[0].args, {
    key: 'toolPalettesView',
    value: '{"style":"iconOnly","size":"large","applyTo":"allPalettes"}',
  });
  assert.equal(host.calls[1].command, 'cad_settings', 'success is confirmed by a fresh read');
  // A restart reads the same value back from the host's durable snapshot.
  assert.deepEqual(
    await readToolPalettesViewPreference(host.invoke, { attempts: 1 }),
    { kind: 'available', view: NEXT_VIEW },
  );

  // A waiting host retries the read-back instead of declaring failure.
  const slow = createHost(
    { toolPalettesView: { style: 'iconWithText', size: 'medium', applyTo: 'currentPalette' } },
    { waitingReads: 1 },
  );
  assert.deepEqual(
    await writeToolPalettesViewPreference(slow.invoke, NEXT_VIEW, { attempts: 3, delayMs: 0, sleep: async () => {} }),
    { kind: 'persisted', view: NEXT_VIEW },
  );

  // A refused write returns the stable host code and changes nothing.
  const refused = createHost({}, { writeError: 'settings.invalid_value' });
  assert.deepEqual(
    await writeToolPalettesViewPreference(refused.invoke, NEXT_VIEW, { attempts: 1, sleep: async () => {} }),
    { kind: 'failed', error: 'settings.invalid_value' },
  );

  // Accepted but never visible: the real host error wins when present, and the
  // generic not-visible code is the last resort — never a fake success.
  const stale = createHost(
    { toolPalettesView: { style: 'iconWithText', size: 'medium', applyTo: 'currentPalette' } },
    { ignoreWrite: true },
  );
  assert.deepEqual(
    await writeToolPalettesViewPreference(stale.invoke, NEXT_VIEW, {
      attempts: 2,
      delayMs: 0,
      sleep: async () => {},
      hostError: () => 'settings.not_persisted: preference store is read-only',
    }),
    { kind: 'failed', error: 'settings.not_persisted: preference store is read-only' },
  );
  const staleWithoutError = createHost(
    { toolPalettesView: { style: 'iconWithText', size: 'medium', applyTo: 'currentPalette' } },
    { ignoreWrite: true },
  );
  assert.deepEqual(
    await writeToolPalettesViewPreference(staleWithoutError.invoke, NEXT_VIEW, {
      attempts: 2,
      delayMs: 0,
      sleep: async () => {},
    }),
    { kind: 'failed', error: 'settings.not_visible' },
  );
});

test('an older host keeps the session-only path and receives no write', async () => {
  const host = createHost({});
  assert.deepEqual(
    await readToolPalettesViewPreference(host.invoke, { attempts: 1 }),
    { kind: 'absent' },
  );
  const sessionView = { style: 'list', size: 'small', applyTo: 'currentPalette' };
  const sessionCommit = await applyToolPalettesViewPreference(host.invoke, sessionView, false);
  assert.deepEqual(sessionCommit, { kind: 'session', view: sessionView });
  assert.equal(host.calls.some(call => call.command === 'cad_set_setting'), false,
    'an old host is never written to as if it persisted the choice');

  // A host that reports the field takes the real write path.
  const current = createHost({ toolPalettesView: { style: 'iconWithText', size: 'medium', applyTo: 'currentPalette' } });
  const persisted = await applyToolPalettesViewPreference(current.invoke, NEXT_VIEW, true, {
    attempts: 1,
    sleep: async () => {},
  });
  assert.deepEqual(persisted, { kind: 'persisted', view: NEXT_VIEW });
  assert.equal(current.calls[0].command, 'cad_set_setting');
});
