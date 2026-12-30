// BIM View Control Bar: the pure control model.
//
// The rendered bar is only as honest as this list: each row must be exactly one
// live dispatch line or chrome action, or one pending explanation (the scale
// selector row may be neither while a scale list is reported but no scale is
// active), the pending rows must be disabled, and an unrecognised visual style
// or unreadable shadow record must not turn into a guessed toggle. These tests
// walk the model without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  VIEWBAR_ORDER,
  itemEnabled,
  shadowsToggleCommand,
  viewBarDisabledReason,
  viewBarItems,
  visualStyleReadout,
} from '../src/domains/bim/viewbar-model.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';

const SHADOWS_ON = { phase: 'ready', enabled: true } as const;
const SHADOWS_OFF = { phase: 'ready', enabled: false } as const;

const SCALES = [
  { name: '1:100', paperUnits: 1, drawingUnits: 100, factor: 0.01 },
  { name: '1:50', paperUnits: 1, drawingUnits: 50, factor: 0.02 },
] as const;
const ACTIVE_SCALE = { name: '1:100', value: 0.01, named: true } as const;
const SCALE_READY = { scales: SCALES, activeScale: ACTIVE_SCALE } as const;

function items(overrides: Record<string, unknown> = {}) {
  return viewBarItems({
    visualStyle: 'SHADED',
    shadows: SHADOWS_ON,
    scale: SCALE_READY,
    documentOpen: true,
    ...overrides,
  });
}

function byId(id: string, overrides: Record<string, unknown> = {}) {
  const item = items(overrides).find(entry => entry.id === id);
  assert.ok(item, `missing control ${id}`);
  return item;
}

test('the control list is in the lane order', () => {
  assert.deepEqual(items().map(item => item.id), [
    'scale',
    'detail',
    'visualStyle',
    'shadows',
    'crop',
    'hide',
    'isolate',
    'unhide',
  ]);
  assert.deepEqual([...VIEWBAR_ORDER], [
    'scale',
    'detail',
    'visualStyle',
    'shadows',
    'crop',
    'hide',
    'isolate',
    'unhide',
  ]);
});

test('every item carries at most one of command, action and pendingKey', () => {
  const states = [
    items(),
    items({ detailLevel: 'medium' }),
    items({ detailLevel: 'coarse' }),
    items({ detailLevel: 'fine' }),
    items({ scale: undefined }),
    items({ scale: { scales: SCALES } }),
    items({ visualStyle: 'SKETCHY' }),
    items({ visualStyle: null }),
    items({ shadows: { phase: 'loading', enabled: null } }),
    items({ shadows: { phase: 'error', enabled: null } }),
    items({ documentOpen: false }),
  ];
  for (const list of states) {
    for (const item of list) {
      const tokens = [item.command, item.action, item.pendingKey]
        .filter(value => value !== null);
      assert.ok(
        tokens.length <= 1,
        `${item.id} must not carry two dispatch tokens or a dispatch and a pending key`,
      );
      if (item.id !== 'scale' && item.select !== 'detail' && item.select !== 'visualStyle') {
        assert.equal(
          tokens.length,
          1,
          `${item.id} must carry exactly one dispatch, action or pending key`,
        );
      }
      if (item.select === 'detail') {
        assert.equal(tokens.length, 0, 'a live detail selector carries no dispatch token');
        assert.ok(item.detailToken !== null && item.detailToken !== undefined);
      }
      if (item.select === 'visualStyle') {
        assert.equal(tokens.length, 0, 'a live style selector carries no dispatch token');
        assert.ok(item.visualStyleToken !== null && item.visualStyleToken !== undefined);
      }
    }
  }
});

test('an unknown visual style is never guessed', () => {
  assert.deepEqual(visualStyleReadout('SHADED'), { token: 'SHADED', raw: 'SHADED' });
  assert.deepEqual(visualStyleReadout('XRAY'), { token: 'XRAY', raw: 'XRAY' });
  assert.deepEqual(visualStyleReadout('X-RAY'), { token: 'XRAY', raw: 'X-RAY' });
  assert.deepEqual(visualStyleReadout('SKETCHY'), { token: null, raw: 'SKETCHY' });
  assert.deepEqual(visualStyleReadout('  '), { token: null, raw: null });
  assert.deepEqual(visualStyleReadout(null), { token: null, raw: null });

  const unknown = byId('visualStyle', { visualStyle: 'SKETCHY' });
  assert.equal(unknown.command, null);
  assert.equal(unknown.pendingKey, 'bim.viewbar.visual_style.unreadable');
  assert.equal(unknown.select, null);
  assert.equal(unknown.visualStyleToken, null);
  const alias = byId('visualStyle', { visualStyle: 'X-RAY' });
  assert.equal(alias.command, null);
  assert.equal(alias.pendingKey, null);
  assert.equal(alias.select, 'visualStyle');
  assert.equal(alias.visualStyleToken, 'XRAY');
});

test('pending rows are disabled even when every command is admitted', () => {
  const pending = items({ visualStyle: 'SKETCHY', shadows: { phase: 'error', enabled: null } })
    .filter(item => item.pendingKey !== null);
  assert.deepEqual(pending.map(item => item.id), [
    'detail',
    'visualStyle',
    'shadows',
  ]);
  for (const item of pending) {
    assert.equal(itemEnabled(item, () => true), false, `${item.id} must stay disabled`);
    assert.equal(viewBarDisabledReason(item, () => true), 'pending');
  }

  // Without a reported open document the crop row stays pending too.
  const noDocument = byId('crop', { documentOpen: false });
  assert.equal(noDocument.action, null);
  assert.equal(noDocument.pendingKey, 'bim.viewbar.crop.panel');
  assert.equal(itemEnabled(noDocument, () => true), false);
  assert.equal(viewBarDisabledReason(noDocument, () => true), 'pending');

  // The scale row joins the pending run only when no scale data is reported.
  const noScaleData = byId('scale', { scale: undefined });
  assert.equal(noScaleData.pendingKey, 'bim.viewbar.scale.pending');
  assert.equal(itemEnabled(noScaleData, () => true), false);
});

test('a live row follows the shell admission', () => {
  const hide = byId('hide');
  assert.equal(itemEnabled(hide, command => command === 'HIDEOBJECTS'), true);
  assert.equal(itemEnabled(hide, () => false), false);
  assert.equal(viewBarDisabledReason(hide, () => false), 'unavailable');

  const scale = byId('scale');
  assert.equal(itemEnabled(scale, command => command === 'CANNOSCALE 1:100'), true);
  assert.equal(itemEnabled(scale, () => false), false);
  assert.equal(viewBarDisabledReason(scale, () => false), 'unavailable');
});

test('the scale row is live over the drawing scale list, not unconditionally pending', () => {
  const scale = byId('scale');
  assert.equal(scale.pendingKey, null);
  assert.equal(scale.command, 'CANNOSCALE 1:100');
  assert.equal(byId('scale', { scale: { scales: SCALES, activeScale: { name: '1:50', value: 0.02, named: true } } }).command, 'CANNOSCALE 1:50');
  // A reported list with no active scale has no command and no pending key.
  const unset = byId('scale', { scale: { scales: SCALES } });
  assert.equal(unset.pendingKey, null);
  assert.equal(unset.command, null);
  // No list and no active scale is the only pending state.
  assert.equal(byId('scale', { scale: { scales: [] } }).pendingKey, null);
  assert.equal(byId('scale', { scale: { scales: [] } }).command, null);
  assert.equal(byId('scale', { scale: null }).pendingKey, 'bim.viewbar.scale.pending');
});

test('the dispatch lines are exact', () => {
  // The visual-style row is a live selector: it carries no cycle command and
  // exposes the host's current token for the option list in `visualStyleOptions`.
  assert.equal(byId('visualStyle', { visualStyle: 'WIREFRAME' }).command, null);
  assert.equal(byId('visualStyle', { visualStyle: 'WIREFRAME' }).visualStyleToken, 'WIREFRAME');
  assert.equal(byId('visualStyle', { visualStyle: 'SHADED' }).visualStyleToken, 'SHADED');
  assert.equal(byId('visualStyle', { visualStyle: 'XRAY' }).visualStyleToken, 'XRAY');
  assert.equal(byId('visualStyle', { visualStyle: 'XRAY' }).select, 'visualStyle');

  assert.equal(byId('shadows', { shadows: SHADOWS_ON }).command, 'SHADOWS OFF');
  assert.equal(byId('shadows', { shadows: SHADOWS_OFF }).command, 'SHADOWS ON');
  assert.equal(shadowsToggleCommand(SHADOWS_ON), 'SHADOWS OFF');
  assert.equal(shadowsToggleCommand(SHADOWS_OFF), 'SHADOWS ON');

  assert.equal(byId('hide').command, 'HIDEOBJECTS');
  assert.equal(byId('isolate').command, 'ISOLATEOBJECTS');
  assert.equal(byId('unhide').command, 'UNISOLATEOBJECTS');
  // The section plane belongs to the View tab's Create panel, not this bar:
  // the reference view control bar has no section-box button.
  assert.equal(items().some(entry => entry.command === 'SECTIONPLANE'), false);
});

test('an unreadable shadow record has no toggle and names the state', () => {
  for (const shadows of [
    { phase: 'loading', enabled: null },
    { phase: 'error', enabled: null },
  ] as const) {
    assert.equal(shadowsToggleCommand(shadows), null);
    const item = byId('shadows', { shadows });
    assert.equal(item.command, null);
    assert.ok(item.pendingKey?.startsWith('bim.viewbar.shadows.'));
    assert.equal(itemEnabled(item, () => true), false);
  }
});

test('the rows with no host data still name their own pending key', () => {
  assert.equal(byId('detail').pendingKey, 'bim.viewbar.detail.pending');
  assert.equal(byId('detail').command, null);
  assert.ok(byId('detail').pendingKey?.startsWith('bim.viewbar.'));
  // Crop is a live panel action while a document is open, not a pending row.
  assert.equal(byId('crop').pendingKey, null);
  assert.equal(byId('crop').command, null);
  assert.equal(byId('crop').action, SHELL_ACTIONS.viewRange);
  assert.equal(byId('crop', { documentOpen: false }).pendingKey, 'bim.viewbar.crop.panel');
  assert.equal(byId('scale').pendingKey, null);
  assert.equal(byId('scale').command, 'CANNOSCALE 1:100');
});

test('the detail row is a live selector with detail data and pending without it', () => {
  const live = byId('detail', { detailLevel: 'medium' });
  assert.equal(live.labelKey, 'bim.viewbar.detail');
  assert.equal(live.command, null);
  assert.equal(live.action, null);
  assert.equal(live.pendingKey, null);
  assert.equal(live.select, 'detail');
  assert.equal(live.detailToken, 'medium');
  assert.equal(byId('detail', { detailLevel: 'coarse' }).detailToken, 'coarse');
  assert.equal(byId('detail', { detailLevel: 'fine' }).detailToken, 'fine');
  assert.equal(itemEnabled(live, command => command === 'DETAIL COARSE'), true);
  assert.equal(itemEnabled(live, command => command === 'DETAIL'), false);
  assert.equal(viewBarDisabledReason(live, () => false), 'unavailable');

  // No readable host token keeps the existing pending row, disabled.
  for (const detailLevel of [undefined, null, '', 'ultra', 3, {}]) {
    const pending = byId('detail', { detailLevel });
    assert.equal(pending.pendingKey, 'bim.viewbar.detail.pending');
    assert.equal(pending.command, null);
    assert.equal(pending.action, null);
    assert.equal(pending.select, null);
    assert.equal(pending.detailToken, null);
    assert.equal(itemEnabled(pending, () => true), false);
    assert.equal(viewBarDisabledReason(pending, () => true), 'pending');
  }
});
