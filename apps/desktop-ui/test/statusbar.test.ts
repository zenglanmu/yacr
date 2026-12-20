// Status-bar contract: the idle hover-preview chip renders the host's real
// `status.hoverPreview` flag, dispatches the single HOVERPREVIEW command, and
// renders nothing when an older payload omits the field (never a guessed value).
import test from 'node:test';
import assert from 'node:assert/strict';
import { dispatchGrid, dispatchGridSnap, dispatchHoverPreview, dispatchObjectSnap, dispatchOrtho, draftingAcceleratorCommand, GRID_COMMAND, gridSnapToggle, gridToggle, GRID_SNAP_COMMAND, HOVER_PREVIEW_COMMAND, hoverPreviewToggle, OBJECT_SNAP_COMMAND, objectSnapToggle, ORTHO_COMMAND, orthoToggle, snapKindLabelKey } from '../src/cad/cad.ts';
import { statusBarSpaceLabel } from '../src/chrome/statusbar-items.ts';
import { activeScaleOf } from '../src/cad/cad-status-shape.ts';
import { createTranslator } from '../src/i18n.ts';
import { readAppSource, readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const t = createTranslator({ 'zh-CN': zh, en }, 'zh-CN');
const tEn = createTranslator({ 'zh-CN': zh, en }, 'en');

test('hover preview renders the real status flag and never fabricates one', () => {
  assert.deepEqual(hoverPreviewToggle({ hoverPreview: true }, true), { on: true, disabled: false });
  assert.deepEqual(hoverPreviewToggle({ hoverPreview: false }, true), { on: false, disabled: false });
  // The shell gates the command (pending / loading / unknown vocabulary).
  assert.deepEqual(hoverPreviewToggle({ hoverPreview: true }, false), { on: true, disabled: true });
  assert.deepEqual(hoverPreviewToggle({ hoverPreview: false }, false), { on: false, disabled: true });
  // No field (older host), no status, or a non-boolean shows no chip at all.
  for (const status of [null, undefined, {}, { hoverPreview: null }, { hoverPreview: 'true' }, { hoverPreview: 1 }]) {
    assert.equal(hoverPreviewToggle(status, true), null);
  }
});

test('the hover-preview toggle dispatches the single HOVERPREVIEW command', () => {
  const calls = [];
  dispatchHoverPreview(command => calls.push(command));
  assert.deepEqual(calls, ['HOVERPREVIEW']);
  assert.equal(HOVER_PREVIEW_COMMAND, 'HOVERPREVIEW');
});

test('the status bar reads the chip state from status and uses normal command admission', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes("hoverPreviewToggle(shell.status, shell.canCommand('HOVERPREVIEW'))"));
  assert.ok(source.includes('on={hoverPreview.on}'));
  assert.ok(source.includes('disabled={hoverPreview.disabled}'));
  assert.ok(source.includes('dispatchHoverPreview(shell.runCommand)'));
  // The title explains the real on/off behaviour from the catalogs.
  assert.ok(source.includes("t(hoverPreview.on ? 'status.toggle.hover_preview_on' : 'status.toggle.hover_preview_off')"));
  assert.ok(source.includes("label={t('status.toggle.hover_preview')}"));
  // Missing field: the chip is simply absent, not rendered as off.
  assert.ok(source.includes('{hoverPreview ? ('));
  // The server is the only truth: no local mirror of the flag.
  assert.ok(!source.includes('useState'));
  assert.ok(!source.includes('setHoverPreview'));
  // There is no disabled drafting placeholder left: every aid this build has is a
  // real projected toggle (the unsupported chip helper is gone from the bar).
  assert.ok(!source.includes('status.toggle_unsupported'));
  assert.ok(!source.includes('const DRAFTING'));
});

test('the hover-preview catalog keys exist in both locales with real copy', () => {
  for (const key of ['status.toggle.hover_preview', 'status.toggle.hover_preview_on', 'status.toggle.hover_preview_off']) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
  }
  assert.match(zh['status.toggle.hover_preview_on'], /悬停/);
  assert.match(en['status.toggle.hover_preview_on'], /hover/i);
});

test('object snap renders the real status flag and never fabricates one', () => {
  assert.deepEqual(objectSnapToggle({ snapEnabled: true }, true), { on: true, disabled: false });
  assert.deepEqual(objectSnapToggle({ snapEnabled: false }, true), { on: false, disabled: false });
  // The shell gates the command (pending / loading / unknown vocabulary).
  assert.deepEqual(objectSnapToggle({ snapEnabled: true }, false), { on: true, disabled: true });
  assert.deepEqual(objectSnapToggle({ snapEnabled: false }, false), { on: false, disabled: true });
  // No field (older host), no status, or a non-boolean shows no chip at all.
  for (const status of [null, undefined, {}, { snapEnabled: null }, { snapEnabled: 'true' }, { snapEnabled: 1 }]) {
    assert.equal(objectSnapToggle(status, true), null);
  }
});

test('the object-snap toggle dispatches the single OSNAP command', () => {
  const calls = [];
  dispatchObjectSnap(command => calls.push(command));
  assert.deepEqual(calls, ['OSNAP']);
  assert.equal(OBJECT_SNAP_COMMAND, 'OSNAP');
});

test('the status bar wires OSNAP from status with normal command admission', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes("objectSnapToggle(shell.status, shell.canCommand('OSNAP'))"));
  assert.ok(source.includes('on={objectSnap.on}'));
  assert.ok(source.includes('disabled={objectSnap.disabled}'));
  assert.ok(source.includes('dispatchObjectSnap(shell.runCommand)'));
  assert.ok(source.includes("label={t('status.toggle.osnap')}"));
  // Missing field: the chip is simply absent, not rendered as off.
  assert.ok(source.includes('{objectSnap ? ('));
  // The server is the only truth: no local mirror of the flag.
  assert.ok(!source.includes('setObjectSnap'));
  // SNAP, GRID and ORTHO are all real toggles now; the chip vocabulary is shared.
  assert.ok(source.includes("t('status.toggle.grid')"));
  assert.ok(source.includes("t('status.toggle.ortho')"));
  assert.ok(source.includes("t('status.toggle.snap')"));
});

test('the OSNAP catalog key exists in both locales with real copy', () => {
  for (const locale of [zh, en]) {
    assert.equal(typeof locale['status.toggle.osnap'], 'string');
    assert.ok(locale['status.toggle.osnap'].trim().length > 0);
  }
});

test('F3/F7/F8/F9 dispatch their drafting toggles through the command funnel with preventDefault', async () => {
  const source = await readAppSource();
  // One mapping table, one call site: the accelerators cannot drift from the
  // chips because both resolve through `draftingAcceleratorCommand`.
  assert.ok(
    source.includes('const draftingCommand = draftingAcceleratorCommand(event.key);'),
    'the drafting keys must resolve through the shared mapping table',
  );
  assert.ok(
    source.includes('if (draftingCommand) { event.preventDefault(); void submitCommand(draftingCommand); return; }'),
    'the resolved command must run through the same submit path as every other affordance',
  );
  assert.equal(draftingAcceleratorCommand('F3'), 'OSNAP');
  assert.equal(draftingAcceleratorCommand('F7'), 'GRID');
  assert.equal(draftingAcceleratorCommand('F8'), 'ORTHO');
  assert.equal(draftingAcceleratorCommand('F9'), 'SNAP');
});

test('the display grid renders the real status flag and never fabricates one', () => {
  assert.deepEqual(gridToggle({ gridEnabled: true }, true), { on: true, disabled: false });
  assert.deepEqual(gridToggle({ gridEnabled: false }, true), { on: false, disabled: false });
  // The shell gates the command (pending / loading / unknown vocabulary).
  assert.deepEqual(gridToggle({ gridEnabled: true }, false), { on: true, disabled: true });
  assert.deepEqual(gridToggle({ gridEnabled: false }, false), { on: false, disabled: true });
  // No field (older host), no status, or a non-boolean shows no chip at all.
  for (const status of [null, undefined, {}, { gridEnabled: null }, { gridEnabled: 'true' }, { gridEnabled: 1 }]) {
    assert.equal(gridToggle(status, true), null);
  }
});

test('the display-grid toggle dispatches the single GRID command', () => {
  const calls = [];
  dispatchGrid(command => calls.push(command));
  assert.deepEqual(calls, ['GRID']);
  assert.equal(GRID_COMMAND, 'GRID');
});

test('the status bar wires GRID from status with normal command admission', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes("gridToggle(shell.status, shell.canCommand('GRID'))"));
  assert.ok(source.includes('on={grid.on}'));
  assert.ok(source.includes('disabled={grid.disabled}'));
  assert.ok(source.includes('dispatchGrid(shell.runCommand)'));
  assert.ok(source.includes("label={t('status.toggle.grid')}"));
  // The chip advertises AutoCAD's own key for the display grid.
  assert.ok(source.includes('(F7)'));
  // Missing field: the chip is simply absent, not rendered as off.
  assert.ok(source.includes('{grid ? ('));
  // The server is the only truth: no local mirror of the flag.
  assert.ok(!source.includes('setGridEnabled'));
});

test('the display-grid catalog key exists in both locales with real copy', () => {
  for (const locale of [zh, en]) {
    assert.equal(typeof locale['status.toggle.grid'], 'string');
    assert.ok(locale['status.toggle.grid'].trim().length > 0);
  }
  assert.match(zh['status.toggle.grid'], /栅格/);
  assert.equal(en['status.toggle.grid'], 'Grid');
});

test('F7 is the display-grid accelerator, resolved by the same one mapping table as F3', () => {
  // One table, not a second key handler: the shell's single `keydown` funnel asks
  // it which router command a drafting-aid function key means.
  assert.equal(draftingAcceleratorCommand('F7'), 'GRID');
  assert.equal(draftingAcceleratorCommand('F3'), 'OSNAP');
  // Every other key (and a non-string) resolves to nothing: no hijack.
  for (const key of ['F1', 'F2', 'F5', 'F12', 'a', 'Enter', '', null, undefined, 7]) {
    assert.equal(draftingAcceleratorCommand(key), null, String(key));
  }
  // F7 and F3 dispatch the *same* toggle their chips dispatch.
  assert.equal(draftingAcceleratorCommand('F7'), GRID_COMMAND);
  assert.equal(draftingAcceleratorCommand('F3'), OBJECT_SNAP_COMMAND);
});

test('ORTHO renders the real status flag and never fabricates one', () => {
  assert.deepEqual(orthoToggle({ orthoEnabled: true }, true), { on: true, disabled: false });
  assert.deepEqual(orthoToggle({ orthoEnabled: false }, true), { on: false, disabled: false });
  // The shell gates the command (pending / loading / unknown vocabulary).
  assert.deepEqual(orthoToggle({ orthoEnabled: true }, false), { on: true, disabled: true });
  assert.deepEqual(orthoToggle({ orthoEnabled: false }, false), { on: false, disabled: true });
  // No field (older host), no status, or a non-boolean shows no chip at all.
  for (const status of [null, undefined, {}, { orthoEnabled: null }, { orthoEnabled: 'true' }, { orthoEnabled: 1 }]) {
    assert.equal(orthoToggle(status, true), null);
  }
});

test('the ORTHO toggle dispatches the single ORTHO command', () => {
  const calls = [];
  dispatchOrtho(command => calls.push(command));
  assert.deepEqual(calls, ['ORTHO']);
  assert.equal(ORTHO_COMMAND, 'ORTHO');
});

test('the status bar wires ORTHO from status with normal command admission', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes("orthoToggle(shell.status, shell.canCommand('ORTHO'))"));
  assert.ok(source.includes('on={ortho.on}'));
  assert.ok(source.includes('disabled={ortho.disabled}'));
  assert.ok(source.includes('dispatchOrtho(shell.runCommand)'));
  assert.ok(source.includes("label={t('status.toggle.ortho')}"));
  // The chip advertises AutoCAD's own key for the orthographic constraint.
  assert.ok(source.includes('(F8)'));
  // Missing field: the chip is simply absent, not rendered as off.
  assert.ok(source.includes('{ortho ? ('));
  // The server is the only truth: no local mirror of the flag.
  assert.ok(!source.includes('setOrthoEnabled'));
  // SNAP is a real toggle too now (grid snap, F9), not a disabled placeholder.
  assert.ok(source.includes('gridSnapToggle(shell.status'));
});

test('the ORTHO catalog key exists in both locales with real copy', () => {
  for (const locale of [zh, en]) {
    assert.equal(typeof locale['status.toggle.ortho'], 'string');
    assert.ok(locale['status.toggle.ortho'].trim().length > 0);
  }
  assert.match(zh['status.toggle.ortho'], /正交/);
  assert.equal(en['status.toggle.ortho'], 'Ortho');
});

test('F8 is the ORTHO accelerator, resolved by the same one mapping table as F3/F7', () => {
  assert.equal(draftingAcceleratorCommand('F8'), 'ORTHO');
  // It dispatches the *same* toggle the chip dispatches.
  assert.equal(draftingAcceleratorCommand('F8'), ORTHO_COMMAND);
  // F9 is the grid-snap key, a different aid from ORTHO (F8) and OSNAP (F3).
  assert.equal(draftingAcceleratorCommand('F9'), GRID_SNAP_COMMAND);
  assert.notEqual(GRID_SNAP_COMMAND, ORTHO_COMMAND);
  assert.notEqual(GRID_SNAP_COMMAND, OBJECT_SNAP_COMMAND);
});

test('the current snap candidate kind maps to real catalog labels and never guesses', () => {
  // Every real `cad_measure::SnapKind` machine key maps to its own label key.
  const kinds = {
    endpoint: 'snap.kind.endpoint',
    midpoint: 'snap.kind.midpoint',
    center: 'snap.kind.center',
    quadrant: 'snap.kind.quadrant',
    perpendicular: 'snap.kind.perpendicular',
    intersection: 'snap.kind.intersection',
  };
  for (const [kind, key] of Object.entries(kinds)) {
    assert.equal(snapKindLabelKey({ snapKind: kind }), key);
  }
  // No candidate (null), an older host (absent field), a non-string or an
  // unknown kind renders nothing rather than a guessed label.
  for (const status of [null, undefined, {}, { snapKind: null }, { snapKind: 1 }, { snapKind: 'future_osnap' }]) {
    assert.equal(snapKindLabelKey(status), null);
  }
});

test('the status bar shows the current snap kind next to OSNAP and nothing without one', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes('snapKindLabelKey(shell.status)'));
  // Rendered only when a candidate kind is present: no placeholder chip.
  assert.ok(source.includes('{snapKindKey ? ('));
  // The label is localized through the catalog, never a hardcoded string.
  assert.ok(source.includes('{t(snapKindKey)}'));
});

test('the drafting chips follow the AutoCAD 2024 relative order: Grid → Snap → Ortho → Object Snap', async () => {
  const source = await readModule('components/StatusBar.tsx');
  const start = source.indexOf('className="statusbar__group" role="group"');
  const end = source.indexOf('className="statusbar__tool"');
  assert.ok(start > 0 && end > start, 'the drafting group precedes the tool chip');
  const group = source.slice(start, end);
  const at = needle => {
    const index = group.indexOf(needle);
    assert.ok(index > 0, `drafting group must contain ${needle}`);
    return index;
  };
  const grid = at("label={t('status.toggle.grid')}");
  const snap = at("label={t('status.toggle.snap')}");
  const ortho = at("label={t('status.toggle.ortho')}");
  const osnap = at("label={t('status.toggle.osnap')}");
  const snapKind = at('{snapKindKey ? (');
  const hover = at("label={t('status.toggle.hover_preview')}");
  assert.ok(grid < snap, 'Grid precedes Snap');
  assert.ok(snap < ortho, 'Snap precedes Ortho');
  assert.ok(ortho < osnap, 'Ortho precedes Object Snap');
  assert.ok(osnap < snapKind, 'the snap-kind readout follows Object Snap');
  assert.ok(snapKind < hover, 'hover preview stays the extension chip after them');
});

test('the drawing-space chip names the real active space and never invents a layout', () => {
  const layout = { id: 2, name: 'Layout1', supported: true, reason: null, viewportCount: 1 };
  assert.equal(statusBarSpaceLabel({ activeSpace: { kind: 'model' }, layouts: [] }, t), zh['layout.tab.model']);
  assert.equal(statusBarSpaceLabel({ activeSpace: { kind: 'model' }, layouts: [] }, tEn), en['layout.tab.model']);
  assert.equal(
    statusBarSpaceLabel({ activeSpace: { kind: 'paper', id: 2 }, layouts: [layout] }, t),
    'Layout1',
  );
  // A layout with a blank stored name keeps the catalog's explicit unnamed copy.
  assert.equal(
    statusBarSpaceLabel({ activeSpace: { kind: 'paper', id: 2 }, layouts: [{ ...layout, name: '   ' }] }, t),
    zh['layout.tab.unnamed'],
  );
  // A paper space the host did not describe in `layouts` yields no chip at all.
  assert.equal(statusBarSpaceLabel({ activeSpace: { kind: 'paper', id: 9 }, layouts: [layout] }, t), null);
  assert.equal(statusBarSpaceLabel({ activeSpace: { kind: 'paper', id: 2 }, layouts: [] }, t), null);
});

test('the status bar renders the read-only space chip after the coordinates and before the drafting group', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes('statusBarSpaceLabel(shell.status, t)'));
  assert.ok(source.includes('className="statusbar__space"'));
  assert.ok(source.includes("aria-label={t('status.space.aria')}"));
  assert.ok(source.includes("title={`${t('status.space.aria')}: ${spaceLabel}`}"));
  const at = needle => {
    const index = source.indexOf(needle);
    assert.ok(index > 0, `StatusBar.tsx must contain ${needle}`);
    return index;
  };
  const state = at('className="statusbar__state"');
  const coords = at('className="statusbar__coords"');
  const space = at('className="statusbar__space"');
  const drafting = at('className="statusbar__group" role="group"');
  assert.ok(state < coords && coords < space && space < drafting);
  // Read-only projection: it is an output, never a button or a switch.
  const chipStart = source.lastIndexOf('<output', space);
  const chip = source.slice(chipStart, source.indexOf('</output>', chipStart));
  assert.ok(!chip.includes('<button'), 'the space chip is not a button');
  assert.ok(!chip.includes('onClick'), 'the space chip has no switch handler');
  assert.ok(!chip.includes('chevron'));
  for (const catalog of [zh, en]) {
    assert.equal(typeof catalog['status.space.aria'], 'string');
    assert.ok(catalog['status.space.aria'].trim().length > 0);
  }
});

test('the snap-kind catalog keys exist in both locales with real copy', () => {
  const keys = [
    'snap.kind.endpoint',
    'snap.kind.midpoint',
    'snap.kind.center',
    'snap.kind.quadrant',
    'snap.kind.perpendicular',
    'snap.kind.intersection',
  ];
  for (const key of keys) {
    for (const locale of [zh, en]) {
      assert.equal(typeof locale[key], 'string', `missing ${key}`);
      assert.ok(locale[key].trim().length > 0, `empty ${key}`);
    }
  }
  assert.match(zh['snap.kind.endpoint'], /端点/);
  assert.match(en['snap.kind.endpoint'], /endpoint/i);
});

test('grid snap renders the real status flag and its spacing, and never fabricates one', () => {
  assert.deepEqual(
    gridSnapToggle({ snapGridEnabled: true, snapSpacing: 10 }, true),
    { on: true, spacing: 10, disabled: false },
  );
  assert.deepEqual(
    gridSnapToggle({ snapGridEnabled: false, snapSpacing: 2.5 }, true),
    { on: false, spacing: 2.5, disabled: false },
  );
  // The shell gates the command (pending / loading / unknown vocabulary).
  assert.deepEqual(
    gridSnapToggle({ snapGridEnabled: true, snapSpacing: 10 }, false),
    { on: true, spacing: 10, disabled: true },
  );
  // No flag (older host), no status, or a non-boolean shows no chip at all.
  for (const status of [null, undefined, {}, { snapGridEnabled: null }, { snapGridEnabled: 'true' }, { snapGridEnabled: 1 }]) {
    assert.equal(gridSnapToggle(status, true), null);
  }
  // A missing or unusable spacing keeps the toggle but reports no spacing: the
  // chip never advertises a number the host did not send.
  for (const snapSpacing of [undefined, null, 0, -5, '10', Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.deepEqual(
      gridSnapToggle({ snapGridEnabled: true, snapSpacing }, true),
      { on: true, spacing: null, disabled: false },
      String(snapSpacing),
    );
  }
});

test('the grid-snap toggle dispatches the single SNAP command', () => {
  const calls = [];
  dispatchGridSnap(command => calls.push(command));
  assert.deepEqual(calls, ['SNAP']);
  assert.equal(GRID_SNAP_COMMAND, 'SNAP');
  // It is a different selector from object snap and from the display grid.
  assert.notEqual(GRID_SNAP_COMMAND, OBJECT_SNAP_COMMAND);
  assert.notEqual(GRID_SNAP_COMMAND, GRID_COMMAND);
});

test('the status bar wires SNAP from status with normal command admission', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes("gridSnapToggle(shell.status, shell.canCommand('SNAP'))"));
  assert.ok(source.includes('on={snapGrid.on}'));
  assert.ok(source.includes('disabled={snapGrid.disabled}'));
  assert.ok(source.includes('dispatchGridSnap(shell.runCommand)'));
  assert.ok(source.includes("label={t('status.toggle.snap')}"));
  // The chip advertises AutoCAD's own key for grid snap and reports the spacing.
  assert.ok(source.includes('(F9)'));
  assert.ok(source.includes('snapGrid.spacing'));
  // Missing field: the chip is simply absent, not rendered as off.
  assert.ok(source.includes('{snapGrid ? ('));
  // The server is the only truth: no local mirror of the flag.
  assert.ok(!source.includes('setSnapGridEnabled'));
});

test('the grid-snap catalog key exists in both locales with real copy', () => {
  for (const locale of [zh, en]) {
    assert.equal(typeof locale['status.toggle.snap'], 'string');
    assert.ok(locale['status.toggle.snap'].trim().length > 0);
  }
  assert.match(zh['status.toggle.snap'], /捕捉/);
  assert.equal(en['status.toggle.snap'], 'Snap');
});

test('F9 is the grid-snap accelerator, a distinct switch from F3/F7/F8', () => {
  assert.equal(draftingAcceleratorCommand('F9'), 'SNAP');
  assert.equal(draftingAcceleratorCommand('F9'), GRID_SNAP_COMMAND);
  assert.notEqual(draftingAcceleratorCommand('F9'), draftingAcceleratorCommand('F3'));
  assert.notEqual(draftingAcceleratorCommand('F9'), draftingAcceleratorCommand('F7'));
  assert.notEqual(draftingAcceleratorCommand('F9'), draftingAcceleratorCommand('F8'));
});

// The bar's left cluster is the state word followed by the drawing-coordinate
// readout and then the drafting chips (AutoCAD's far-left coordinate habit); the
// tool chip and parameter strip sit to the chips' right. Pinned by source position
// so a re-order cannot quietly move the state anchor or separate the readout from
// the left cluster.
test('the state word and coordinate readout stay in the left cluster before the drafting chips', async () => {
  const source = await readModule('components/StatusBar.tsx');
  const at = (needle) => {
    const index = source.indexOf(needle);
    assert.ok(index > 0, `StatusBar.tsx must contain ${needle}`);
    return index;
  };
  const state = at('className="statusbar__state"');
  const drafting = at('className="statusbar__group" role="group"');
  const hoverPreview = at("t('status.toggle.hover_preview')");
  const coords = at('className="statusbar__coords"');
  const tool = at('className="statusbar__tool"');
  const params = at("'statusbar__params'");
  const spacer = at('className="statusbar__spacer"');
  const end = at('statusbar__group--end');
  // 1. the state word is the leftmost cell, 2. the coordinate readout follows it
  // in the left cluster, 3. the drafting group comes after the readout.
  assert.ok(state < coords, 'the coordinate readout follows the state word');
  assert.ok(coords < drafting, 'the drafting chips follow the left cluster readout');
  assert.ok(coords < hoverPreview, 'the coordinate readout sits left of the chips');
  // 4./5. the tool chip and the parameter strip follow the drafting chips.
  assert.ok(hoverPreview < tool, 'the tool chip sits right of the drafting chips');
  assert.ok(tool < params, 'the parameter strip follows the tool chip');
  // 6. the spacer and the end utilities stay last.
  assert.ok(params < spacer && spacer < end, 'the right-hand utilities stay last');

  // The anchor only holds if nothing in it can be squeezed: the group never
  // shrinks, the state cell reserves a fixed width, the readout keeps tabular
  // digits in a bounded cell, and the parameter strip yields long before the
  // state cell does.
  const css = await readModule('style.css');
  const rule = (selector) => {
    const start = css.indexOf(`${selector} {`);
    assert.ok(start > 0, `${selector} must exist`);
    return css.slice(start, css.indexOf('}', start));
  };
  assert.ok(rule('.statusbar__group').includes('flex: 0 0 auto'), 'the drafting group never shrinks');
  assert.match(rule('.statusbar__state'), /width:\s*\d+ch/, 'the state cell reserves a fixed width');
  assert.match(rule('.statusbar__params'), /flex-shrink:\s*\d{2,}/, 'the parameter strip yields first');
  // Its horizontal scroller has no visible scrollbar, so the wheel must be able
  // to reach the rows that remain on the right of a narrow bar.
  assert.ok(source.includes('onWheel={scrollParams}'), 'the parameter strip accepts the wheel');
  assert.ok(source.includes('strip.scrollLeft += event.deltaY'), 'the wheel scrolls the strip horizontally');
  const readout = rule('.statusbar__coords .mono');
  assert.match(readout, /min-width:\s*\d+ch/, 'the readout reserves its normal width');
  assert.ok(readout.includes('font-variant-numeric: tabular-nums'));
});

// The annotation-scale readout is the drawing's real `cad_status.activeScale`
// name (`1:1`), read-only, placed after the drafting chips; an absent block or
// a blank name renders nothing instead of a guessed default.
test('the active annotation scale projects only a real non-blank name', async () => {
  const source = await readModule('components/StatusBar.tsx');
  const start = source.indexOf('export function statusBarAnnotationScaleLabel');
  assert.ok(start > 0, 'the status bar owns a pure annotation-scale label helper');
  const body = source.slice(start, source.indexOf('\n}\n', start) + 3);
  assert.ok(body.includes('const scale = activeScaleOf(status);'));
  assert.ok(body.includes("if (!scale || typeof scale.name !== 'string') return null;"));
  assert.ok(body.includes('const name = scale.name.trim();'));
  assert.ok(body.includes('return name.length > 0 ? name : null;'));

  // The pure reader beneath it: a real block yields its stored name; an older
  // host (absent field), explicit null or no status yields nothing.
  assert.equal(activeScaleOf({ activeScale: { name: '1:100', value: 0.01, named: true } })?.name, '1:100');
  assert.equal(activeScaleOf({ activeScale: { name: '1:1', value: 1, named: false } })?.name, '1:1');
  assert.equal(activeScaleOf({}), null);
  assert.equal(activeScaleOf({ activeScale: null }), null);
  assert.equal(activeScaleOf(null), null);
});

test('the status bar shows a real annotation-scale selector after the drafting chips and before the tool chip', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes('activeScaleOf') && source.includes("from '../cad/cad-status-shape.ts'"));
  assert.ok(source.includes('activeScaleChoices') && source.includes("from '../cad/scale-list.ts'"));
  assert.ok(source.includes('const annotationScale = statusBarAnnotationScaleLabel(shell.status);'));
  assert.ok(source.includes('const scaleChoices = activeScaleChoices(shell.status);'));
  assert.ok(source.includes('const scaleSelected = selectedScaleChoice(scaleChoices);'));
  assert.ok(source.includes('const scaleNamed = activeScaleIsNamed(shell.status);'));
  // Missing block and no scale rows: the chip is simply absent, never a fake 1:1.
  assert.ok(source.includes('{annotationScale !== null || scaleChoices.length > 0 ? ('));
  assert.ok(source.includes('className="statusbar__scale"'));
  assert.ok(source.includes("data-scale-active={annotationScale === null ? 'unset' : scaleNamed ? 'named' : 'fallback'}"));
  assert.ok(source.includes("title={t('status.annotation_scale.title')}"));
  assert.ok(source.includes("aria-label={`${t('status.annotation_scale')}: ${annotationScale ?? t('status.annotation_scale.unset')}`}"));
  assert.ok(source.includes('<span className="mono">{annotationScale}</span>'));
  // The chip is a real selector over the drawing's stored scale rows: options
  // come from `cad_status.scales` and the value is read back from the host.
  assert.ok(source.includes('{scaleChoices.length > 0 ? ('));
  assert.ok(source.includes('<select'));
  assert.ok(source.includes('value={scaleSelected}'));
  assert.ok(source.includes("disabled={!shell.canCommand('CANNOSCALE 1:1')}"));
  assert.ok(source.includes('const command = cannoScaleCommand(event.target.value);'));
  assert.ok(source.includes('if (command !== null) shell.runCommand(command);'));
  assert.ok(source.includes('{scaleChoices.map(choice => ('));
  assert.ok(source.includes('disabled={choice.disabled}'));
  assert.ok(source.includes("{t('status.annotation_scale.no_scales_short')}"));
  assert.ok(source.includes("shell.runCommand('SCALELISTEDIT')"), 'the scale list entry stays');

  const scaleAt = source.indexOf('className="statusbar__scale"');
  const chipStart = source.lastIndexOf('<span', scaleAt);
  const chip = source.slice(chipStart, source.indexOf('</select>', chipStart));
  assert.ok(chip.includes('<select'), 'the scale chip is a real selector');
  assert.ok(chip.includes('onChange={event => {'), 'a selection dispatches a real command');
  assert.ok(!source.includes('setAnnotationScale'), 'no optimistic local mirror');

  const draftingStart = source.indexOf('className="statusbar__group" role="group"');
  const draftingEnd = source.indexOf('</div>', draftingStart);
  const tool = source.indexOf('className="statusbar__tool"');
  assert.ok(draftingStart > 0 && draftingEnd > draftingStart, 'the drafting group closes');
  assert.ok(draftingStart < scaleAt, 'the draft group precedes the scale chip');
  assert.ok(draftingEnd < scaleAt, 'the scale chip sits after the drafting group');
  assert.ok(scaleAt < tool, 'the scale chip sits before the active-tool chip');

  // Always-on readout: no new STATUS_BAR_ITEM_ID and no local mirror.
  assert.ok(!source.includes('statusItems.annotationScale'));
  assert.ok(!source.includes('statusItems.scale'));
  assert.ok(!source.includes('setAnnotationScale'));
  assert.ok(!source.includes('useState'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
});

test('the annotation-scale copy exists in both locales, names a real entry and stays neutral', async () => {
  for (const key of [
    'status.annotation_scale',
    'status.annotation_scale.title',
    'status.annotation_scale.unset',
    'status.annotation_scale.select',
    'status.annotation_scale.choose',
    'status.annotation_scale.select_placeholder',
    'status.annotation_scale.no_scales_short',
    'status.annotation_scale.no_scales',
    'status.annotation_scale.untyped',
    'status.annotation_scale.edit_list',
  ]) {
    for (const locale of [zh, en]) {
      assert.equal(typeof locale[key], 'string', `missing ${key}`);
      assert.ok(locale[key].trim().length > 0, `empty ${key}`);
      assert.equal(/autocad|2024/i.test(locale[key]), false, `reference product name in ${key}`);
    }
  }
  assert.equal(zh['status.annotation_scale'], '注释比例');
  assert.equal(en['status.annotation_scale'], 'Annotation scale');
  // The copy describes the real write path and the honest model-space scope;
  // the old read-only claim is gone.
  assert.doesNotMatch(zh['status.annotation_scale.title'], /只读/);
  assert.doesNotMatch(en['status.annotation_scale.title'], /read-only/i);
  assert.match(zh['status.annotation_scale.title'], /CANNOSCALE/);
  assert.match(en['status.annotation_scale.title'], /CANNOSCALE/);
  assert.match(zh['status.annotation_scale.title'], /模型空间/);
  assert.match(en['status.annotation_scale.title'], /model-space/i);
  assert.match(zh['status.annotation_scale.title'], /ANNOALLVISIBLE/);
  assert.match(en['status.annotation_scale.title'], /ANNOALLVISIBLE/);
  assert.match(zh['status.annotation_scale.title'], /SCALELISTEDIT/);
  assert.match(en['status.annotation_scale.title'], /SCALELISTEDIT/);
  // The edit entry named in the title is a real command in this build.
  const catalog = await readModule('commands/catalog-view-file.ts');
  assert.ok(catalog.includes("id: 'SCALELISTEDIT'"));
});

test('the annotation-scale chip uses the status-bar chip tokens in a fixed cell', async () => {
  const css = await readModule('style.css');
  const start = css.indexOf('.statusbar__scale {');
  assert.ok(start > 0, '.statusbar__scale exists');
  const rule = css.slice(start, css.indexOf('}', start));
  assert.ok(rule.includes('flex: 0 0 auto'), 'the chip never shrinks');
  assert.match(rule, /width:\s*\d+ch/, 'the chip keeps a fixed cell');
  assert.ok(rule.includes('height: 20px'));
  assert.ok(rule.includes('border: 1px solid var(--line-soft)'));
  assert.ok(rule.includes('font-variant-numeric: tabular-nums'));
  const valueStart = css.indexOf('.statusbar__scale .mono {');
  assert.ok(valueStart > 0, 'the scale value cell is styled');
  const value = css.slice(valueStart, css.indexOf('}', valueStart));
  assert.ok(value.includes('text-overflow: ellipsis'));
  assert.ok(value.includes('white-space: nowrap'));
});
