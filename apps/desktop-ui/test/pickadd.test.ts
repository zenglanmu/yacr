// PICKADD control model + strict status parsing of its modelled row.
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import {
  PICKADD_DEFAULT,
  pickAddAdds,
  pickAddStatus,
  pickAddToggleCommand,
} from '../src/properties/pickadd.ts';

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true,
  canFit: true, backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const live = (value, overrides = {}) => ({
  name: 'PICKADD', value, kind: 'integer', absent: null, watched: false, ...overrides,
});

const parseWith = row => parseCadStatus({ ...baseStatus, systemVariables: [row] });

test('PICKADD initial value is the documented 2', () => {
  assert.equal(PICKADD_DEFAULT, 2);
});

test('pickAddStatus reads the live strict integer row and refuses anything else', () => {
  for (const value of [0, 1, 2, 3]) {
    const status = parseWith(live(String(value)));
    assert.equal(pickAddStatus(status), value);
  }
  // Absent/older-host/absent-value forms are an explicit "cannot report".
  assert.equal(pickAddStatus(null), null);
  assert.equal(pickAddStatus(undefined), null);
  assert.equal(pickAddStatus({}), null);
  assert.equal(pickAddStatus({ systemVariables: [] }), null);
  assert.equal(pickAddStatus(parseWith({
    name: 'PICKADD', value: null, kind: null,
    absent: 'setvar.not_stored: no stored value', watched: false,
  })), null);
  // A raw malformed row never coerces into a guessed mode.
  assert.equal(pickAddStatus({ systemVariables: [live('4')] }), null);
  assert.equal(pickAddStatus({ systemVariables: [live('-1')] }), null);
  assert.equal(pickAddStatus({ systemVariables: [live('2.0')] }), null);
  assert.equal(pickAddStatus({ systemVariables: [live('on')] }), null);
  assert.equal(pickAddStatus({ systemVariables: [live('2', { kind: 'real' })] }), null);
  assert.equal(pickAddStatus({
    systemVariables: [live('2', { absent: 'stale absent reason' })],
  }), null);
});

test('parseCadStatus strictly validates a PICKADD row', () => {
  for (const value of ['0', '1', '2', '3']) {
    assert.doesNotThrow(() => parseWith(live(value)));
  }
  assert.doesNotThrow(() => parseWith({
    name: 'PICKADD', value: null, kind: null,
    absent: 'setvar.not_stored: no stored value', watched: false,
  }));
  for (const value of ['4', '-1', '01', '1.5', '1e0', 'on', '2x', '', '  ']) {
    assert.throws(() => parseWith(live(value)), /CAD_STATUS_INVALID/, value);
  }
  assert.throws(() => parseWith(live('2', { kind: 'real' })), /CAD_STATUS_INVALID/);
  assert.throws(() => parseWith(live('2', { kind: null })), /CAD_STATUS_INVALID/);
});

test('pickAddAdds maps 1/2 to add mode and 0/3 to replace mode', () => {
  assert.equal(pickAddAdds(0), false);
  assert.equal(pickAddAdds(1), true);
  assert.equal(pickAddAdds(2), true);
  assert.equal(pickAddAdds(3), false);
});

test('pickAddToggleCommand writes the documented on(1)/off(0) toggle', () => {
  // Add mode -> off (0), replace mode -> on (1).
  assert.equal(pickAddToggleCommand(0), 'SETVAR PICKADD 1');
  assert.equal(pickAddToggleCommand(1), 'SETVAR PICKADD 0');
  assert.equal(pickAddToggleCommand(2), 'SETVAR PICKADD 0');
  assert.equal(pickAddToggleCommand(3), 'SETVAR PICKADD 1');
  for (const bad of [null, -1, 4, 1.5, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.equal(pickAddToggleCommand(bad), null, String(bad));
  }
});
