// DSETTINGS deep-links Options to the Drafting tab while plain OPTIONS opens normally.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';

test('DSETTINGS carries the drafting tab and OPTIONS carries no tab', () => {
  assert.deepEqual(localSelectorFor('DSETTINGS', 'desktop'), { kind: 'options', tab: 'drafting' });
  assert.deepEqual(localSelectorFor('dsettings', 'mobile'), { kind: 'options', tab: 'drafting' });
  assert.deepEqual(localSelectorFor('OPTIONS', 'desktop'), { kind: 'options', tab: null });
  assert.deepEqual(localSelectorFor('options', 'mobile'), { kind: 'options', tab: null });
});

test('the local selector forwards the requested tab through the one Options opener', async () => {
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes('requestOptions(result.tab)'));
  assert.ok(selectors.includes('readonly requestOptions: (tab: string | null) => void'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('requestOptions: tab => openOptionsDialog(requestOpenPopup, tab)'));
  const opener = await readModule('options/open-options.ts');
  assert.ok(opener.includes('requestOptionsTab(tab);'));
  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes('takeOptionsTab()'));
});
