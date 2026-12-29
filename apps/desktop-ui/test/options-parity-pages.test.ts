// Official grouped parity for the seven Options pages: Display, Open and Save,
// Plot and Publish, User Preferences, Drafting, 3D Modeling, Selection.
//
// Each page is two official group-box columns. Its existing real settings rows
// keep their read/write/validation path: the rows with an official home are
// placed back inside their official group through `real(...)` slots, and the
// product-specific rows sit in one Additional Settings group below the official
// layout. The remaining official rows are disabled controls with the shared
// short reason. No long development notice survives.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  PENDING_PAGES,
  PENDING_UNAVAILABLE_KEY,
  pageHasRealFields,
  pendingPageKeys,
  pendingTab,
} from '../src/options/options-pending.ts';
import { OPTIONS_FIELDS, fieldsForTab } from '../src/options/options.ts';
import { readCatalog, readModule } from './helpers.ts';
import { ADDITIONAL_SLOTS, COLUMNS, DEV_EN, DEV_ZH, GROUP_LABELS, PARITY_TABS, PLACEHOLDER_ORDER, REAL_SLOTS, effectiveFields, en, officialRealSlots, pageGroups, placeholders, realSlots, zh } from "./seven-column.ts";

test('every parity layout key exists in both catalogs, with neutral bilingual copy', () => {
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  const keys = new Set([PENDING_UNAVAILABLE_KEY]);
  for (const tab of PARITY_TABS) {
    for (const key of pendingPageKeys(tab)) keys.add(key);
  }
  assert.ok(keys.size > 210, `expected many parity keys, saw ${keys.size}`);
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(DEV_EN.test(en[key]), false, `en dev tone in ${key}: ${en[key]}`);
    assert.equal(DEV_ZH.test(zh[key]), false, `zh-CN dev tone in ${key}: ${zh[key]}`);
    assert.equal(/autocad|2024/i.test(en[key]), false, `en product in ${key}`);
    assert.equal(/autocad|2024/i.test(zh[key]), false, `zh product in ${key}`);
    assert.deepEqual(
      [...en[key].matchAll(placeholder)].map(match => match[1]).sort(),
      [...zh[key].matchAll(placeholder)].map(match => match[1]).sort(),
      `placeholders differ for ${key}`,
    );
  }
  // Spot-check official wording in both languages.
  assert.equal(en['options.pending.display.group.window_elements'], 'Window Elements');
  assert.equal(zh['options.pending.display.group.window_elements'], '窗口元素');
  assert.equal(en['options.pending.openSave.group.file_safety_precautions'], 'File Safety Precautions');
  assert.equal(zh['options.pending.openSave.group.file_safety_precautions'], '文件安全措施');
  assert.equal(en['options.pending.plot.group.plot_offset'], 'Specify Plot Offset Relative To');
  assert.equal(en['options.pending.user.group.insertion_scale'], 'Insertion Scale');
  assert.equal(en['options.pending.drafting.group.object_snap_options'], 'Object Snap Options');
  assert.equal(en['options.pending.modeling3d.group.navigation_3d'], '3D Navigation');
  assert.equal(zh['options.pending.modeling3d.group.navigation_3d'], '三维导航');
  assert.equal(en['options.pending.modeling3d.field.show_z_field_for_pointer_input'], 'Show Z Field for Pointer Input');
  assert.equal(en['options.pending.selection.group.selection_modes'], 'Selection modes');
  assert.equal(en['options.pending.selection.field.grip_colors'], 'Grip Colors...');
});

test('the dialog puts real rows inside grouped layouts through the shared controls', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  const pendingView = await readModule('components/OptionsPendingView.tsx');
  const model = await readModule('options/options-pending.ts');
  const primary = await readModule('options/options-pending-display-plot.ts');
  const modeling3d = await readModule('options/options-pending-modeling3d.ts');
  const secondary = await readModule('options/options-pending-preferences.ts');
  const css = await readModule('components/options.css');
  assert.ok(model.includes('pageHasRealFields'));
  assert.ok(model.includes('additionalGroups'));
  for (const source of [model, primary, modeling3d, secondary]) {
    for (const write of ['cad_set_setting', 'writeAll', 'applyPayload', 'onChange', 'onClick']) {
      assert.equal(source.includes(write), false, `parity model mentions ${write}`);
    }
  }
  assert.ok(model.includes("entry.kind === 'real'"));
  assert.ok(dialog.includes("from '../options/options-pending.ts'"));
  assert.ok(dialog.includes('pageHasRealFields'));
  assert.ok(dialog.includes('const renderRealField = (fieldId: string)'));
  assert.ok(dialog.includes('fieldById(fieldId)'));
  assert.ok(dialog.includes('!field || !draft || !fieldVisible(field, draft)'));
  assert.ok(dialog.includes('renderReal={pageHasRealFields(pendingEntry.page) ? renderRealField : undefined}'));
  assert.ok(dialog.includes('const groupedPage = pendingEntry ? pageHasRealFields(pendingEntry.page) : false;'));
  assert.ok(dialog.includes(') : groupedPage ? ('));
  // Real rows reuse the same row/control primitives as flat rows.
  assert.ok(dialog.includes('<OptionsRow field={field} error={error} first={false} t={t} helpKey={helpKey}>'));
  assert.ok(dialog.includes('<OptionControl'));
  assert.ok(dialog.includes('onUpdate={update}'));
  assert.ok(dialog.includes('onBrowse={browse}'));
  // The pending view handles real slots with a callback; it still never carries
  // a handler itself.
  assert.ok(pendingView.includes("export type RealFieldRenderer"));
  assert.ok(pendingView.includes("if (field.kind === 'real')"));
  assert.ok(pendingView.includes('data-real-field={field.fieldId}'));
  assert.ok(pendingView.includes('options-pending__field--real'));
  assert.ok(pendingView.includes('renderReal={renderReal}'));
  assert.ok(pendingView.includes('data-additional-groups'));
  assert.ok(pendingView.includes('data-additional-group={group.id}'));
  const start = pendingView.indexOf('const PENDING_ID_PREFIX');
  const end = pendingView.length;
  const pendingSource = pendingView.slice(start, end);
  for (const handler of ['onClick', 'onChange', 'onInput', 'onSubmit', 'onBlur', 'onFocus']) {
    assert.equal(pendingSource.includes(handler), false, `pending view carries ${handler}`);
  }
  // Real rows inside groups fill the group width; the mobile layout still
  // stacks the columns.
  assert.match(css, /\.options-pending__field--real\s*\{[^}]*display:\s*block/);
  assert.match(css, /\.options-pending__field--real \.options-row\s*\{[^}]*padding:/);
  assert.match(css, /\.options-pending__field--nested\s*\{[^}]*margin-left:/);
  assert.match(css, /:root\[data-layout="mobile"\] \.options-pending__columns\s*\{[^}]*flex-direction:\s*column/);
});
