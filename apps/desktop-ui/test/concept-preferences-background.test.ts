// Preferences > Workspace real model/paper background colours.
//
// `backgroundModel` and `backgroundPaper` are real root settings shared with
// Options > Display. They are read from `cad_settings` under the Options hex
// rule (strict `#RRGGBB`, canonical lowercase), staged in the Preferences draft
// with an editable hex text plus a native colour picker, and written only when
// changed through the single `cad_set_setting` seam. The pure helper contracts
// are exercised directly; the React wiring is source-checked because these
// suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  BACKGROUND_MODEL_SETTING,
  BACKGROUND_PAPER_SETTING,
  THEME_SETTING,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  resetConceptWorkspace,
  withConceptPreferencesBackgroundModelText,
  withConceptPreferencesBackgroundPaperText,
  withConceptPreferencesGrid,
  withConceptPreferencesTheme,
} from '../src/domains/concept/preferences-draft.ts';
import {
  backgroundColourSettingFrom,
  backgroundPreferenceWriteVisible,
  canonicalBackgroundColour,
} from '../src/domains/concept/preferences-draft-background.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';
import { OPTIONS_FIELDS } from '../src/options/options-tables.ts';
import {
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
} from '../src/domains/concept/toolbar-prefs.ts';
import { BANNED, TOOLBAR, draftOf, restoreDefaults, settingsOf, snapshot } from "./keys-reuse.ts";

test('background labels reuse the bilingual Options keys and the new errors stay neutral', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of [
    'options.field.backgroundModel',
    'options.field.backgroundPaper',
    'options.help.backgroundModel',
    'options.help.backgroundPaper',
    'concept.preferences.error.invalid_background_model',
    'concept.preferences.error.invalid_background_paper',
  ]) {
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses forbidden wording`);
  }
  assert.equal(
    zh['concept.preferences.error.invalid_background_model'],
    '模型背景色必须是 #RRGGBB 形式的十六进制颜色',
  );
  assert.equal(
    en['concept.preferences.error.invalid_background_model'],
    'Model background must be a hex color in the form #RRGGBB',
  );
  assert.equal(
    zh['concept.preferences.error.invalid_background_paper'],
    '图纸背景色必须是 #RRGGBB 形式的十六进制颜色',
  );
  assert.equal(
    en['concept.preferences.error.invalid_background_paper'],
    'Paper background must be a hex color in the form #RRGGBB',
  );
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'the two catalogs keep the same key set');
});
