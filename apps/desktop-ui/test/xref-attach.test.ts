// Contract tests for the real XREF Attach action: availability, per-axis field
// validation, path-stem name default, the Uniform Scale link, the exact
// `-XREF ATTACH "<name>" "<path>" ...` line (one uniform SCALE, per-axis
// SCALE sx sy sz, two-dimension INSERT x y and three-dimension INSERT x y z),
// the `-XREF` ATTACH/A/BIND/B grammar, host-only success and refusal
// reporting, both panels' wiring, and the bilingual dialog copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CLASSIC_XREF_DISABLED_ACTIONS, REFERENCE_ACTIONS, REFERENCE_DISABLED_ACTIONS,
  referenceRows,
} from '../src/references/references.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  ATTACH_DEFAULT_PATH_TYPE, applyAttachScaleValue, applyAttachUniformScale,
  attachPathInfo,
  attachExistingNames, attachInputRefusals, attachNameRefusalKey, attachPathRefusalKey,
  attachXrefCommand, firstAttachInputRefusal, isAttachFiniteNumber, pathStemDefault,
  parseXrefPathType, statusRefPathType, xrefAttachRefusalKey, xrefAttachTransition,
  XREF_PATH_TYPES,
} from '../src/references/xref-attach.ts';
import { readCatalog, readModule } from './helpers.ts';
import { attachInput, base, reference, status } from "./needs-open.ts";

test('the Attach dialog copy is bilingual, grounded, has no developer note, and names no product', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'references.action.attach', 'references.action.bind',
    'references.attach.title',
    'references.attach.name_label', 'references.attach.name_hint',
    'references.attach.path_hint',
    'references.attach.browse_label', 'references.attach.browse_title',
    'references.attach.browse_unavailable',
    'references.attach.preview_group', 'references.attach.preview_aria',
    'references.attach.preview_loading', 'references.attach.preview_no_preview',
    'references.attach.preview_truncated',
    'references.attach.type_label', 'references.attach.type_attachment',
    'references.attach.type_overlay', 'references.attach.locate_geographic',
    'references.attach.geographic_reason',
    'references.attach.scale_label', 'references.attach.scale_x_label',
    'references.attach.scale_y_label', 'references.attach.scale_z_label',
    'references.attach.scale_uniform_label',
    'references.attach.specify_onscreen', 'references.attach.onscreen_reason',
    'references.attach.insert_label', 'references.attach.insert_x_label',
    'references.attach.insert_y_label', 'references.attach.insert_z_label',
    'references.attach.path_type_group', 'references.attach.path_type_full',
    'references.attach.path_type_relative', 'references.attach.path_type_none',
    'references.attach.path_type_hint',
    'references.attach.rotation_label', 'references.attach.angle_label',
    'references.attach.block_unit_group', 'references.attach.unit_label',
    'references.attach.factor_label',
    'references.attach.unit_loading', 'references.attach.unit_unavailable',
    'references.attach.found_in_label', 'references.attach.saved_path_label',
    'references.attach.none_value',
    'references.attach.hide_details', 'references.attach.show_details',
    'references.attach.help_label', 'references.attach.help_reason',
    'references.attach.submitting', 'references.attach.submitting_button',
    'references.attach.retry', 'references.attach.confirm_button',
    'references.attach.cancel', 'references.attach.close',
    'references.attach.refusal.no_document', 'references.attach.refusal.busy',
    'references.attach.refusal.name_required', 'references.attach.refusal.name_control',
    'references.attach.refusal.name_unquotable', 'references.attach.refusal.path_required',
    'references.attach.refusal.path_control', 'references.attach.refusal.path_unquotable',
    'references.attach.refusal.scale_x_invalid', 'references.attach.refusal.scale_y_invalid',
    'references.attach.refusal.scale_z_invalid',
    'references.attach.refusal.rotation_invalid',
    'references.attach.refusal.insert_x_invalid', 'references.attach.refusal.insert_y_invalid',
    'references.attach.refusal.insert_z_invalid',
    'references.attach.refusal.invalid_input',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].length > 0, `${key} is non-empty`);
    assert.ok(zh[key].length > 0, `${key} is non-empty`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
    assert.doesNotMatch(en[key], /not modeled|not modelled|in this build|this build|development|host/i, key);
    assert.doesNotMatch(zh[key], /本构建|未建模|开发|宿主/, key);
  }
  for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
    assert.equal(catalog['references.refusal.attach'], undefined,
      `${locale} no longer claims Attach is unavailable`);
    assert.equal(catalog['classicxref.refusal.attach'], undefined,
      `${locale} no longer claims classic Attach is unavailable`);
    assert.equal(catalog['classicxref.action.attach'], undefined,
      `${locale} no longer keeps the classic-only attach label`);
    assert.equal(catalog['references.attach.confirm'], undefined,
      `${locale} no longer keeps the retired confirm paragraph`);
    assert.equal(catalog['references.attach.scale_hint'], undefined,
      `${locale} no longer keeps the uniform-only scale hint`);
    assert.equal(catalog['references.attach.browse_reason'], undefined,
      `${locale} no longer keeps the disabled-browse reason`);
    assert.equal(catalog['references.attach.path_type_reason'], undefined,
      `${locale} no longer keeps the disabled-path-type reason`);
    assert.equal(catalog['references.attach.details_reason'], undefined,
      `${locale} no longer keeps the disabled-details reason`);
    assert.equal(catalog['references.attach.command_label'], undefined,
      `${locale} no longer keeps the command preview label`);
    assert.equal(catalog['references.attach.preview_placeholder'], undefined,
      `${locale} no longer keeps the placeholder dash for Preview`);
    assert.equal(catalog['references.attach.preview_reason'], undefined,
      `${locale} no longer claims Preview is unavailable`);
    assert.equal(catalog['references.attach.refusal.scale_invalid'], undefined,
      `${locale} no longer keeps the retired single-scale refusal`);
    assert.equal(catalog['references.refusal.bind'], undefined,
      `${locale} no longer claims panel Bind is unavailable`);
    assert.equal(catalog['classicxref.refusal.bind'], undefined,
      `${locale} no longer claims classic Bind is unavailable`);
    assert.equal(catalog['classicxref.action.bind'], undefined,
      `${locale} no longer keeps the classic-only bind label`);
  }
  assert.match(en['references.attach.submitting'], /\{name\}/);
  assert.match(zh['references.attach.submitting'], /\{name\}/);
  assert.match(en['references.attach.name_hint'], /case/i);
  assert.match(en['references.attach.name_hint'], /spaces/i);
  assert.match(en['references.attach.name_hint'], /double quote/i);
  assert.match(en['references.attach.name_hint'], /control character/i);
  assert.match(zh['references.attach.name_hint'], /大小写/);
  assert.match(zh['references.attach.name_hint'], /空格/);
  assert.match(zh['references.attach.name_hint'], /双引号/);
  assert.match(zh['references.attach.name_hint'], /控制字符/);
  assert.match(en['references.attach.path_hint'], /must not be empty/i);
  assert.match(en['references.attach.path_hint'], /double quote/i);
  assert.match(en['references.attach.path_hint'], /control character/i);
  assert.match(zh['references.attach.path_hint'], /不能为空/);
  assert.match(zh['references.attach.path_hint'], /双引号/);
  assert.match(zh['references.attach.path_hint'], /控制字符/);
  assert.match(en['references.attach.refusal.name_required'], /blank/i);
  assert.match(en['references.attach.refusal.name_unquotable'], /double quote/i);
  assert.match(en['references.attach.refusal.path_required'], /blank/i);
  assert.match(en['references.attach.refusal.path_control'], /control characters/i);
  assert.match(en['references.attach.refusal.path_unquotable'], /double quote/i);
  for (const key of [
    'scale_x_invalid', 'scale_y_invalid', 'scale_z_invalid',
    'rotation_invalid', 'insert_x_invalid', 'insert_y_invalid', 'insert_z_invalid',
  ]) {
    assert.match(en[`references.attach.refusal.${key}`], /valid number/i, key);
    assert.match(zh[`references.attach.refusal.${key}`], /有效/, key);
  }
  assert.match(en['references.attach.refusal.no_document'], /open a drawing/i);
  assert.match(zh['references.attach.refusal.no_document'], /先打开图纸/);
  assert.match(en['references.attach.refusal.busy'], /current command/i);
  assert.match(zh['references.attach.refusal.busy'], /当前命令/);
  assert.match(en['references.attach.refusal.invalid_input'], /check the attach settings/i);
  assert.match(zh['references.attach.refusal.invalid_input'], /检查附着设置/);
  assert.match(en['references.attach.path_type_relative'], /Relative path/);
  assert.match(en['references.attach.path_type_none'], /No path/);
  assert.match(zh['references.attach.path_type_relative'], /相对路径/);
  assert.match(zh['references.attach.path_type_none'], /无路径/);
  assert.match(en['references.attach.none_value'], /None/);
  assert.match(zh['references.attach.none_value'], /无/);
  assert.match(en['references.attach.browse_title'], /file/i);
  assert.match(zh['references.attach.browse_title'], /文件/);
  assert.match(en['references.attach.browse_unavailable'], /unavailable/i);
  assert.match(zh['references.attach.browse_unavailable'], /无法浏览/);

  const noteKeys = [
    'references.actions.note', 'classicxref.subtitle', 'classicxref.refusal.note',
    'draw.kind.xref.hint', 'draw.kind.externalreferences.hint',
    'draw.kind.classicxref.hint', 'draw.kind.dashxref.hint',
  ];
  for (const key of noteKeys) {
    assert.match(en[key], /-XREF ATTACH/, `${key} names the real attach command`);
    assert.match(zh[key], /-XREF ATTACH/, `${key} zh names the real attach command`);
    assert.match(en[key], /BIND/i, `${key} names bind`);
    assert.match(zh[key], /绑定/, `${key} zh names bind`);
    assert.doesNotMatch(en[key], /Bind.*disabled/i, `${key} no longer keeps bind disabled`);
    assert.doesNotMatch(en[key], /no write API/i, `${key} no longer says bind has no write API`);
    assert.doesNotMatch(en[key], /-XREF BIND <name>` command is available/i,
      `${key} no longer treats bind as command-line only`);
    assert.doesNotMatch(zh[key], /绑定.*禁用/, `${key} zh no longer keeps bind disabled`);
    assert.doesNotMatch(zh[key], /写 API/, `${key} zh no longer says bind has no write API`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
    assert.doesNotMatch(en[key], /not wired/i, `${key} no longer calls attach unwired`);
    assert.doesNotMatch(zh[key], /尚未接入/, `${key} no longer calls attach unwired`);
    assert.doesNotMatch(en[key], /not modeled|in this build/i, `${key} has no developer note`);
    assert.doesNotMatch(zh[key], /本构建|未建模/, `${key} has no developer note`);
  }
  for (const key of ['draw.kind.dashxref.hint']) {
    for (const catalog of [en, zh]) {
      assert.match(catalog[key], /ATTACH\|OVERLAY/, `${key} names the overlay option`);
      assert.match(catalog[key], /SCALE s \| SCALE sx sy sz/, `${key} names both scale forms`);
      assert.match(catalog[key], /ROTATE deg/, `${key} names the rotation option`);
      assert.match(catalog[key], /INSERT x y \[z\]/, `${key} names the insertion point option`);
      assert.match(catalog[key], /BIND/, `${key} names the bind action`);
    }
  }
});
