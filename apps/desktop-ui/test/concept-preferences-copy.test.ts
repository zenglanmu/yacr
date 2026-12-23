import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

test('new Preferences setting copy is bilingual, placeholder-matched and unbranded', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'concept.preferences.loading',
    'concept.preferences.error.load_failed',
    'concept.preferences.error.invalid_interval',
    'concept.preferences.error.write_failed',
    'concept.preferences.error.confirm_failed',
    'concept.preferences.error.unconfirmed',
    'concept.preferences.general.auto_save_interval',
    'concept.preferences.general.auto_save_hint',
    'concept.preferences.general.format_notice',
    'concept.preferences.general.format_notice_hint',
    'concept.preferences.files.support_paths',
    'concept.preferences.files.support_paths_hint',
    'concept.preferences.files.support_paths_empty',
    'concept.preferences.files.support_path_placeholder',
    'concept.preferences.files.support_path_label',
    'concept.preferences.files.add',
    'concept.preferences.files.remove',
    'concept.preferences.files.move_up',
    'concept.preferences.files.move_down',
    'concept.preferences.files.duplicate_path',
    'concept.preferences.files.fonts',
    'concept.preferences.files.fonts_choose',
    'concept.preferences.files.fonts_clear',
    'concept.preferences.files.fonts_pick_failed',
    'concept.preferences.files.reference_path_type',
    'concept.preferences.files.ref_path_help',
    'concept.preferences.files.ref_path_full',
    'concept.preferences.files.ref_path_relative',
    'concept.preferences.files.ref_path_none',
    'concept.preferences.compatibility.invert_wheel_hint',
    'concept.preferences.graphics.backend',
    'concept.preferences.graphics.backend_hint',
  ];
  for (const key of keys) {
    assert.ok(zh[key], `zh-CN ${key} exists`);
    assert.ok(en[key], `en ${key} exists`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} has no forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} has no forbidden wording`);
    const zhSlots = [...zh[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    const enSlots = [...en[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(zhSlots, enSlots, `${key} uses the same placeholders`);
  }
  assert.equal(zh['concept.preferences.general.auto_save_interval'], '自动保存间隔（秒）');
  assert.equal(en['concept.preferences.general.auto_save_interval'], 'Auto-save interval (seconds)');
  assert.equal(zh['concept.preferences.general.format_notice'], '显示格式转换通知');
  assert.equal(en['concept.preferences.general.format_notice'], 'Show format conversion notices');
  assert.equal(zh['concept.preferences.files.support_paths'], '支持文件搜索路径');
  assert.equal(en['concept.preferences.files.support_paths'], 'Support File Search Paths');
  assert.equal(zh['concept.preferences.files.reference_path_type'], '引用路径类型');
  assert.equal(en['concept.preferences.files.reference_path_type'], 'Reference path type');
  assert.equal(zh['concept.preferences.unavailable'], '此设置不可用');
});
