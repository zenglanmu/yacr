// User-facing status-bar, tool-prompt, annotation-scale, selection-cycling and
// reference-plane copy must state the real behaviour and limits without
// development wording (internal hosts, wire names, "not implemented" phrasing).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const KEYS = [
  'status.pick_unwired',
  'tool.options.unavailable',
  'status.tool_parameter.mtext_attachment.hint',
  'tool.prompt.insertblock.type_name',
  'tool.prompt.blockdefine.type_name',
  'status.tool_parameter.scale_text_factor.hint',
  'status.annotation_scale.title',
  'status.selection_cycling.dialog_hint',
  'status.tool_parameter.polyline_width.hint',
  'mechanical.item.datum_plane.hint',
] as const;

const DEV_COPY =
  /尚未实现|未实现|未建模|未接线|宿主|ADR-|ADR\b|\bstub\b|not implemented|not modelled|not modeled|\bhost\b|cad_status|命令漏斗|command funnel|画布→世界|canvas→world|not wired/i;

test('the ten copy keys exist in both catalogs and never expose development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key} must exist`);
    assert.equal(typeof en[key], 'string', `en ${key} must exist`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} must not be empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} must not be empty`);
    assert.doesNotMatch(zh[key], DEV_COPY, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], DEV_COPY, `en ${key} uses development wording`);
  }
});

test('both catalogs declare the same keys and matching placeholders', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of KEYS) {
    const a = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
  }
});

test('picking and tool-option copy state the real unavailability without wire names', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['status.pick_unwired'], /取点/);
  assert.match(zh['status.pick_unwired'], /无法/);
  assert.match(zh['status.pick_unwired'], /画布/);
  assert.match(zh['status.pick_unwired'], /模型坐标/);
  assert.match(en['status.pick_unwired'], /pick/i);
  assert.match(en['status.pick_unwired'], /unavailable/i);
  assert.match(en['status.pick_unwired'], /canvas/i);
  assert.match(en['status.pick_unwired'], /model coordinates/i);
  assert.match(zh['tool.options.unavailable'], /当前命令/);
  assert.match(zh['tool.options.unavailable'], /没有可调参数/);
  assert.match(en['tool.options.unavailable'], /current command/i);
  assert.match(en['tool.options.unavailable'], /no adjustable parameters/i);
});

test('MTEXT attachment copy keeps the MTEXT-only scope and the unsupported options', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const term of ['MTEXT', 'TEXT', '单行', '插入点', '左上', '不支持', '行距', '分栏', '背景', '方向']) {
    assert.ok(zh['status.tool_parameter.mtext_attachment.hint'].includes(term), `zh-CN mtext hint names ${term}`);
  }
  for (const term of ['MTEXT only', 'TEXT', 'single-line', 'insertion point', 'top left', 'not supported', 'Line spacing', 'columns', 'background', 'drawing direction']) {
    assert.ok(en['status.tool_parameter.mtext_attachment.hint'].includes(term), `en mtext hint names ${term}`);
  }
});

test('block prompts keep the missing pickers and options in user language', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['tool.prompt.insertblock.type_name'], /已有块的名称/);
  assert.match(zh['tool.prompt.insertblock.type_name'], /没有可选的块列表/);
  assert.match(en['tool.prompt.insertblock.type_name'], /existing block/i);
  assert.match(en['tool.prompt.insertblock.type_name'], /no block list/i);
  assert.match(zh['tool.prompt.blockdefine.type_name'], /新块的名称/);
  assert.match(zh['tool.prompt.blockdefine.type_name'], /不提供属性/);
  assert.match(zh['tool.prompt.blockdefine.type_name'], /动态块/);
  assert.match(zh['tool.prompt.blockdefine.type_name'], /保留或删除/);
  assert.match(en['tool.prompt.blockdefine.type_name'], /new block/i);
  assert.match(en['tool.prompt.blockdefine.type_name'], /attributes/i);
  assert.match(en['tool.prompt.blockdefine.type_name'], /dynamic-block/i);
  assert.match(en['tool.prompt.blockdefine.type_name'], /retain\/delete/i);
  assert.match(en['tool.prompt.blockdefine.type_name'], /not available/i);
});

test('scale, annotation-scale, cycling and polyline copy keep the real interaction rules', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const term of ['大于 0', '字高', '换行宽度', '1.0', '不会被接受']) {
    assert.ok(zh['status.tool_parameter.scale_text_factor.hint'].includes(term), `zh-CN scale hint names ${term}`);
  }
  for (const term of ['greater than 0', 'glyph height', 'wrap width', '1.0', 'no change', 'not accepted']) {
    assert.ok(en['status.tool_parameter.scale_text_factor.hint'].includes(term), `en scale hint names ${term}`);
  }
  for (const term of ['CANNOSCALE', '模型空间', '注释性', 'TEXT/MTEXT', '纸空间', 'ANNOALLVISIBLE', 'ANNOAUTOSCALE', 'SCALELISTEDIT', '不支持']) {
    assert.ok(zh['status.annotation_scale.title'].includes(term), `zh-CN annotation-scale title names ${term}`);
  }
  for (const term of ['CANNOSCALE', 'model-space', 'annotative', 'TEXT/MTEXT', 'Paper space', 'ANNOALLVISIBLE', 'ANNOAUTOSCALE', 'SCALELISTEDIT', 'not supported']) {
    assert.ok(en['status.annotation_scale.title'].includes(term), `en annotation-scale title names ${term}`);
  }
  assert.doesNotMatch(zh['status.annotation_scale.title'], /只读/);
  assert.doesNotMatch(en['status.annotation_scale.title'], /read-only/i);
  for (const text of [zh['status.selection_cycling.dialog_hint'], en['status.selection_cycling.dialog_hint']]) {
    assert.ok(text.includes('Shift+Space'), 'cycling hint names the shared cycle key');
    assert.ok(text.includes('Enter'), 'cycling hint names Enter');
    assert.ok(text.includes('Esc'), 'cycling hint names Escape');
  }
  assert.match(zh['status.selection_cycling.dialog_hint'], /循环/);
  assert.match(zh['status.selection_cycling.dialog_hint'], /不能直接跳到指定候选/);
  assert.match(zh['status.selection_cycling.dialog_hint'], /不改变当前选择/);
  assert.match(en['status.selection_cycling.dialog_hint'], /cycles/i);
  assert.match(en['status.selection_cycling.dialog_hint'], /cannot jump straight/i);
  assert.match(en['status.selection_cycling.dialog_hint'], /without changing the current selection/i);
  assert.match(zh['status.tool_parameter.polyline_width.hint'], /均匀宽度/);
  assert.match(zh['status.tool_parameter.polyline_width.hint'], /以顶点为中心/);
  assert.match(zh['status.tool_parameter.polyline_width.hint'], /0/);
  assert.match(zh['status.tool_parameter.polyline_width.hint'], /不支持逐段变宽/);
  assert.match(en['status.tool_parameter.polyline_width.hint'], /Uniform width/i);
  assert.match(en['status.tool_parameter.polyline_width.hint'], /centred on the vertices/i);
  assert.match(en['status.tool_parameter.polyline_width.hint'], /0/);
  assert.match(en['status.tool_parameter.polyline_width.hint'], /taper is not supported/i);
});

test('datum-plane copy stays reference geometry only and cannot start a sketch', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const term of ['参考平面', 'X/Y/Z', '100×100', 'DATUM_<name>', '一步撤销', '仅作参考几何', '不支持在其上建草图']) {
    assert.ok(zh['mechanical.item.datum_plane.hint'].includes(term), `zh-CN datum-plane hint names ${term}`);
  }
  for (const term of ['reference plane', 'X/Y/Z', '100x100', 'DATUM_<name>', 'one undo step', 'Reference geometry only', 'sketching on it is not supported']) {
    assert.ok(en['mechanical.item.datum_plane.hint'].includes(term), `en datum-plane hint names ${term}`);
  }
});
