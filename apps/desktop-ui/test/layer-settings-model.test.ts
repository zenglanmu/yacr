// Layer Settings pure model: sysvar names, strict status parsing without
// fabricated defaults, draft semantics (last eval mode / last notify mask and
// the six events), only-changed SETVAR commands in fixed order and the live
// SHOWLAYERUSAGE gate. No DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  LAYER_NOTIFY_BITS,
  LAYER_SETTINGS_COMMAND_ORDER,
  LAYER_SETTINGS_SYSVARS,
  VISRETAIN_MODE_BITS,
  layerSettingsDraft,
  layerSettingsFromStatus,
  layerSettingsSetCommands,
  setEvalCtl,
  setEvalEnabled,
  setEvalMode,
  setNotifyEnabled,
  setRetain,
  setShowUsage,
  setVisRetainReloadEnabled,
  setXrefOverride,
  showLayerUsageEnabled,
  toggleNotifyBit,
  toggleVisRetainModeBit,
  visRetainReloadEnabled,
} from '../src/layers/layer-settings.ts';

function row(name, value, extra = {}) {
  return { name, value, kind: 'integer', absent: null, watched: false, ...extra };
}

function rowsFor(overrides = {}) {
  const defaults = {
    LAYEREVALCTL: '1',
    LAYEREVAL: '2',
    LAYERNOTIFY: '63',
    VISRETAIN: '1',
    VISRETAINMODE: '0',
    XREFOVERRIDE: '0',
    SHOWLAYERUSAGE: '1',
  };
  return Object.entries({ ...defaults, ...overrides }).map(([name, value]) => row(name, value));
}

const parsedOf = overrides => layerSettingsFromStatus({ systemVariables: rowsFor(overrides) });

test('the sysvar name table and notify bits match the host contract', () => {
  assert.deepEqual(LAYER_SETTINGS_SYSVARS, {
    evalCtl: 'LAYEREVALCTL',
    eval: 'LAYEREVAL',
    notify: 'LAYERNOTIFY',
    retain: 'VISRETAIN',
    visRetainMode: 'VISRETAINMODE',
    xrefOverride: 'XREFOVERRIDE',
    showUsage: 'SHOWLAYERUSAGE',
  });
  assert.deepEqual(
    [...LAYER_SETTINGS_COMMAND_ORDER],
    ['evalCtl', 'eval', 'notify', 'retain', 'visRetainMode', 'xrefOverride', 'showUsage'],
  );
  assert.deepEqual(VISRETAIN_MODE_BITS, {
    onOff: 1,
    freezeThaw: 2,
    lockUnlock: 4,
    plotNoPlot: 8,
    color: 16,
    linetype: 32,
    lineweight: 64,
    transparency: 128,
    plotStyle: 256,
    newVpFreeze: 512,
    description: 1024,
  });
  assert.deepEqual(LAYER_NOTIFY_BITS, {
    plot: 1,
    open: 2,
    attachReloadXrefs: 4,
    restoreLayerState: 8,
    save: 16,
    insert: 32,
  });
});

test('status parsing reads live rows and never invents a missing default', () => {
  const full = parsedOf({});
  assert.ok(full);
  assert.deepEqual(full.missing, []);
  assert.deepEqual(full.live, {
    evalCtl: true,
    eval: 2,
    notify: 63,
    retain: true,
    visRetainMode: 0,
    xrefOverride: false,
    showUsage: true,
  });
  assert.deepEqual(full.values, {
    evalCtl: true,
    eval: 2,
    notify: 63,
    retain: true,
    visRetainMode: 0,
    xrefOverride: false,
    showUsage: true,
  });

  // One omitted row stays missing and leaves the complete view null.
  const partialRows = rowsFor({}).filter(item => item.name !== 'LAYERNOTIFY');
  const partial = layerSettingsFromStatus({ systemVariables: partialRows });
  assert.ok(partial);
  assert.deepEqual(partial.missing, ['LAYERNOTIFY']);
  assert.equal(partial.live.notify, null);
  assert.equal(partial.live.eval, 2);
  assert.equal(partial.live.retain, true);
  assert.equal(partial.values, null);

  // No default is filled in for the rows the host did not send.
  const onlyOne = layerSettingsFromStatus({ systemVariables: [row('SHOWLAYERUSAGE', '0')] });
  assert.ok(onlyOne);
  assert.deepEqual(onlyOne.missing, [
    'LAYEREVALCTL', 'LAYEREVAL', 'LAYERNOTIFY', 'VISRETAIN', 'VISRETAINMODE', 'XREFOVERRIDE',
  ]);
  assert.equal(onlyOne.live.evalCtl, null);
  assert.equal(onlyOne.live.eval, null);
  assert.equal(onlyOne.live.notify, null);
  assert.equal(onlyOne.live.retain, null);
  assert.equal(onlyOne.live.visRetainMode, null);
  assert.equal(onlyOne.live.xrefOverride, null);
  assert.equal(onlyOne.live.showUsage, false);
  assert.equal(onlyOne.values, null);

  // All missing or all unusable yields null.
  assert.equal(layerSettingsFromStatus(null), null);
  assert.equal(layerSettingsFromStatus(undefined), null);
  assert.equal(layerSettingsFromStatus({}), null);
  assert.equal(layerSettingsFromStatus({ systemVariables: [] }), null);
  assert.equal(
    layerSettingsFromStatus({
      systemVariables: [row('LAYEREVAL', '9'), row('SHOWLAYERUSAGE', 'true')],
    }),
    null,
  );
});

test('missing, absent and malformed rows are rejected field by field', () => {
  const fields = {
    LAYEREVALCTL: 'evalCtl',
    LAYEREVAL: 'eval',
    LAYERNOTIFY: 'notify',
    VISRETAIN: 'retain',
    VISRETAINMODE: 'visRetainMode',
    XREFOVERRIDE: 'xrefOverride',
    SHOWLAYERUSAGE: 'showUsage',
  };
  for (const [name, value] of [
    ['LAYEREVALCTL', '2'],
    ['LAYEREVALCTL', 'true'],
    ['LAYEREVAL', '3'],
    ['LAYEREVAL', '01'],
    ['LAYEREVAL', 'x'],
    ['LAYERNOTIFY', '64'],
    ['LAYERNOTIFY', '-1'],
    ['LAYERNOTIFY', '1.0'],
    ['LAYERNOTIFY', '07'],
    ['VISRETAIN', '2'],
    ['VISRETAINMODE', '2048'],
    ['VISRETAINMODE', '-1'],
    ['VISRETAINMODE', '1.0'],
    ['VISRETAINMODE', '016'],
    ['VISRETAINMODE', 'ON'],
    ['XREFOVERRIDE', 'true'],
    ['SHOWLAYERUSAGE', ''],
  ]) {
    const parsed = parsedOf({ [name]: value });
    assert.ok(parsed, `${name}=${value}`);
    assert.ok(parsed.missing.includes(name), `${name}=${value} is missing`);
    assert.equal(parsed.live[fields[name]], null, `${name}=${value} has no value`);
    assert.equal(parsed.values, null, `${name}=${value} leaves values incomplete`);
  }
  for (const badRow of [
    row('LAYEREVAL', '2', { absent: 'setvar.not_stored: reason' }),
    row('VISRETAIN', '1', { kind: 'string' }),
    row('VISRETAINMODE', '16', { kind: 'string' }),
    row('SHOWLAYERUSAGE', null),
  ]) {
    const parsed = layerSettingsFromStatus({
      systemVariables: rowsFor({}).map(item => (item.name === badRow.name ? badRow : item)),
    });
    assert.ok(parsed, badRow.name);
    assert.deepEqual(parsed.missing, [badRow.name], `${badRow.name} is missing`);
    assert.equal(parsed.live[{
      LAYEREVAL: 'eval',
      VISRETAIN: 'retain',
      VISRETAINMODE: 'visRetainMode',
      SHOWLAYERUSAGE: 'showUsage',
    }[badRow.name]], null, `${badRow.name} has no parsed value`);
    assert.equal(parsed.values, null, `${badRow.name} leaves values incomplete`);
  }
});

test('evaluation draft: disable to 0, enable restores the last mode or 1', () => {
  const offDraft = layerSettingsDraft(parsedOf({ LAYEREVAL: '0' }));
  assert.equal(offDraft.eval, 0);
  assert.equal(offDraft.lastEval, 1);
  const enabled = setEvalEnabled(offDraft, true);
  assert.equal(enabled.eval, 1);
  const all = setEvalMode(enabled, 2);
  assert.equal(all.eval, 2);
  assert.equal(all.lastEval, 2);
  const disabled = setEvalEnabled(all, false);
  assert.equal(disabled.eval, 0);
  assert.equal(disabled.lastEval, 2);
  assert.equal(setEvalEnabled(disabled, true).eval, 2, 're-enabling restores mode 2');

  const liveMode = layerSettingsDraft(parsedOf({ LAYEREVAL: '1' }));
  assert.equal(liveMode.lastEval, 1);
  assert.equal(setEvalMode(liveMode, 2).eval, 2);

  // Mode is only selectable while evaluation is enabled.
  assert.equal(setEvalMode(offDraft, 2), offDraft);
  // Missing rows never change.
  const missing = layerSettingsDraft(parsedOf({ LAYEREVAL: '9' }));
  assert.equal(setEvalEnabled(missing, true), missing);
  assert.equal(setEvalMode(missing, 2), missing);
});

test('notification draft: last mask, enable/disable and the six event bits', () => {
  const offDraft = layerSettingsDraft(parsedOf({ LAYERNOTIFY: '0' }));
  assert.equal(offDraft.notify, 0);
  assert.equal(offDraft.lastNotifyMask, 63);
  const on = setNotifyEnabled(offDraft, true);
  assert.equal(on.notify, 63);
  const offAgain = setNotifyEnabled(on, false);
  assert.equal(offAgain.notify, 0);
  assert.equal(offAgain.lastNotifyMask, 63);

  const partial = layerSettingsDraft(parsedOf({ LAYERNOTIFY: '5' }));
  assert.equal(partial.lastNotifyMask, 5);
  assert.equal(setNotifyEnabled(setNotifyEnabled(partial, false), true).notify, 5);

  for (const [bit, expected] of [
    [1, 62],
    [2, 61],
    [4, 59],
    [8, 55],
    [16, 47],
    [32, 31],
  ]) {
    const start = layerSettingsDraft(parsedOf({ LAYERNOTIFY: '63' }));
    const next = toggleNotifyBit(start, bit);
    assert.equal(next.notify, expected, `bit ${bit}`);
    assert.equal(next.lastNotifyMask, expected, `bit ${bit} remembered`);
  }
  // Unchecking the last bit turns notifications off but keeps the mask for
  // re-checking the group.
  const onlyPlot = layerSettingsDraft(parsedOf({ LAYERNOTIFY: '1' }));
  const none = toggleNotifyBit(onlyPlot, 1);
  assert.equal(none.notify, 0);
  assert.equal(none.lastNotifyMask, 1);
  assert.equal(setNotifyEnabled(none, true).notify, 1);

  // While notifications are off the bits do nothing.
  assert.equal(toggleNotifyBit(offDraft, 2), offDraft);
  const missing = layerSettingsDraft(parsedOf({ LAYERNOTIFY: '64' }));
  assert.equal(setNotifyEnabled(missing, true), missing);
  assert.equal(toggleNotifyBit(missing, 2), missing);
});

test('retain, xref override, dialog usage and eval control setters keep nulls untouched', () => {
  const draft = layerSettingsDraft(parsedOf({}));
  assert.equal(setEvalCtl(draft, false).evalCtl, false);
  assert.equal(setRetain(draft, false).retain, false);
  assert.equal(setXrefOverride(draft, true).xrefOverride, true);
  assert.equal(setShowUsage(draft, false).showUsage, false);

  const withoutOne = layerSettingsFromStatus({
    systemVariables: rowsFor({}).filter(item => item.name !== 'SHOWLAYERUSAGE'),
  });
  const partial = layerSettingsDraft(withoutOne);
  assert.equal(partial.showUsage, null);
  assert.equal(setShowUsage(partial, true), partial);
});

test('commands cover only changed rows in the fixed SETVAR order', () => {
  const live = {
    evalCtl: true,
    eval: 2,
    notify: 63,
    retain: true,
    visRetainMode: 0,
    xrefOverride: false,
    showUsage: true,
  };
  const draft = layerSettingsDraft(parsedOf({}));
  assert.deepEqual(layerSettingsSetCommands(live, draft), []);

  const changed = {
    ...draft,
    evalCtl: false,
    eval: 0,
    notify: 0,
    retain: false,
    visRetainMode: 16,
    xrefOverride: true,
    showUsage: false,
  };
  assert.deepEqual(layerSettingsSetCommands(live, changed), [
    'SETVAR LAYEREVALCTL 0',
    'SETVAR LAYEREVAL 0',
    'SETVAR LAYERNOTIFY 0',
    'SETVAR VISRETAIN 0',
    'SETVAR VISRETAINMODE 16',
    'SETVAR XREFOVERRIDE 1',
    'SETVAR SHOWLAYERUSAGE 0',
  ]);

  const some = { ...draft, notify: 5, showUsage: false };
  assert.deepEqual(layerSettingsSetCommands(live, some), [
    'SETVAR LAYERNOTIFY 5',
    'SETVAR SHOWLAYERUSAGE 0',
  ]);
  const evalOnly = { ...draft, eval: 1 };
  assert.deepEqual(layerSettingsSetCommands(live, evalOnly), ['SETVAR LAYEREVAL 1']);

  // Missing rows never produce a command, even when the draft holds a value.
  const liveWithNull = { ...live, notify: null, showUsage: null };
  const draftWithNull = {
    ...changed,
    notify: null,
    showUsage: null,
    visRetainMode: null,
  };
  assert.deepEqual(layerSettingsSetCommands(liveWithNull, draftWithNull), [
    'SETVAR LAYEREVALCTL 0',
    'SETVAR LAYEREVAL 0',
    'SETVAR VISRETAIN 0',
    'SETVAR XREFOVERRIDE 1',
  ]);
});

test('VISRETAINMODE draft: bit toggles, group checkbox and unsupported description', () => {
  const start = layerSettingsDraft(parsedOf({ VISRETAINMODE: '16' }));
  assert.equal(start.visRetainMode, 16);
  assert.equal(visRetainReloadEnabled(start.visRetainMode), true);
  assert.equal(toggleVisRetainModeBit(start, 16).visRetainMode, 0);
  assert.equal(toggleVisRetainModeBit(start, 32).visRetainMode, 48);
  assert.equal(visRetainReloadEnabled(0), false);
  assert.equal(visRetainReloadEnabled(null), false);
  // The group checkbox sets every modelled bit and clears only those bits.
  assert.equal(setVisRetainReloadEnabled(start, true).visRetainMode, 1023);
  assert.equal(setVisRetainReloadEnabled(start, false).visRetainMode, 0);
  // Description (1024) is accepted in the host value, never offered by a
  // control, and stays in the mask when the group checkbox toggles.
  const description = layerSettingsDraft(parsedOf({ VISRETAINMODE: '1024' }));
  assert.equal(visRetainReloadEnabled(description.visRetainMode), false);
  assert.equal(
    setVisRetainReloadEnabled(description, true).visRetainMode,
    2047,
  );
  assert.equal(
    setVisRetainReloadEnabled(description, false).visRetainMode,
    1024,
  );
  assert.equal(toggleVisRetainModeBit(description, 16).visRetainMode, 1040);
  // A mask toggled beyond the valid domain is left untouched.
  const max = layerSettingsDraft(parsedOf({ VISRETAINMODE: '2047' }));
  assert.equal(toggleVisRetainModeBit(max, 16).visRetainMode, 2031);
  // Missing rows never change.
  const missing = layerSettingsDraft(parsedOf({ VISRETAINMODE: '2048' }));
  assert.equal(missing.visRetainMode, null);
  assert.equal(setVisRetainReloadEnabled(missing, true), missing);
  assert.equal(toggleVisRetainModeBit(missing, 16), missing);
  // An unchanged mask emits no command.
  const live = {
    evalCtl: true,
    eval: 2,
    notify: 63,
    retain: true,
    visRetainMode: 48,
    xrefOverride: false,
    showUsage: true,
  };
  assert.deepEqual(layerSettingsSetCommands(live, { ...live, lastEval: 2, lastNotifyMask: 63 }), []);
});

test('showLayerUsageEnabled is true only for a live integer "1" row', () => {
  assert.equal(showLayerUsageEnabled({ systemVariables: [row('SHOWLAYERUSAGE', '1')] }), true);
  assert.equal(showLayerUsageEnabled({ systemVariables: [row('SHOWLAYERUSAGE', '0')] }), false);
  assert.equal(showLayerUsageEnabled({ systemVariables: [row('SHOWLAYERUSAGE', '01')] }), false);
  assert.equal(showLayerUsageEnabled({ systemVariables: [row('SHOWLAYERUSAGE', 'true')] }), false);
  assert.equal(
    showLayerUsageEnabled({ systemVariables: [row('SHOWLAYERUSAGE', '1', { absent: 'reason' })] }),
    false,
  );
  assert.equal(
    showLayerUsageEnabled({ systemVariables: [row('SHOWLAYERUSAGE', '1', { kind: 'string' })] }),
    false,
  );
  assert.equal(showLayerUsageEnabled({ systemVariables: [] }), false);
  assert.equal(showLayerUsageEnabled({}), false);
  assert.equal(showLayerUsageEnabled(null), false);
  assert.equal(showLayerUsageEnabled(undefined), false);
});
