// DSETTINGS opens its own Drafting Settings dialog; plain OPTIONS still opens
// the Options dialog with no preselected tab.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';

test('DSETTINGS routes to draftingSettings while OPTIONS carries no tab', () => {
  assert.deepEqual(localSelectorFor('DSETTINGS', 'desktop'), { kind: 'draftingSettings' });
  assert.deepEqual(localSelectorFor('dsettings', 'mobile'), { kind: 'draftingSettings' });
  assert.deepEqual(localSelectorFor('OPTIONS', 'desktop'), { kind: 'options', tab: null });
  assert.deepEqual(localSelectorFor('options', 'mobile'), { kind: 'options', tab: null });
});

test('each word keeps its own opener path', async () => {
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'draftingSettings': openDraftingSettings(); break;"));
  assert.ok(selectors.includes('requestOptions(result.tab)'));
  assert.ok(selectors.includes('readonly requestOptions: (tab: string | null) => void'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openDraftingSettings,'));
  assert.ok(app.includes('requestOptions: tab => openOptionsDialog(requestOpenPopup, tab)'));
  const opener = await readModule('options/open-options.ts');
  assert.ok(opener.includes('requestOptionsTab(tab);'));
  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes('takeOptionsTab()'));
});
