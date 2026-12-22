// Contract tests for the XREF Attach source-unit/path read
// (`cad_xref_attach_info` / `kind: "xrefAttachInfo"`): the exact request shape,
// answer validation and host-refusal passthrough, the honest Block Unit
// display (real token/factor, unknown unit never guesses, old host/failure
// disables), the host-first Found in / Saved path display with lexical
// fallback, and the dialog's official Name + Browse top row / Saved path input
// / disabled-placeholder fallbacks.
import test from 'node:test';
import assert from 'node:assert/strict';
import { attachPathInfo } from '../src/references/xref-attach.ts';
import {
  XREF_ATTACH_INFO_COMMAND, XREF_ATTACH_INFO_DEBOUNCE_MS, XREF_ATTACH_INFO_KIND,
  XREF_ATTACH_UNIT_TOKENS, attachBlockUnitDisplay, attachInfoForInput, attachInfoMatches,
  attachPathInfoDisplay, attachUnitLabelKey, formatAttachFactor, parseXrefAttachInfoAnswer,
  readXrefAttachInfo, XREF_ATTACH_PREVIEW_MAX_PATHS, XREF_ATTACH_PREVIEW_MAX_POINTS,
} from '../src/references/xref-attach-info.ts';
import { readCatalog, readModule } from './helpers.ts';

function recordingInvoke(handler) {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    const answer = typeof handler === 'function' ? handler(command, args, calls.length) : handler;
    if (answer instanceof Error) throw answer;
    return answer;
  };
  return { invoke, calls };
}

const ready = (overrides = {}) => ({
  readOnly: true,
  path: 'refs/inch.dxf',
  pathType: 'relative',
  resolvedPath: '/drawings/refs/inch.dxf',
  foundIn: '/drawings/refs',
  savedPath: 'refs/inch.dxf',
  format: 'dxf',
  sourceUnit: 'in',
  hostUnit: 'mm',
  factor: 25.4,
  factorKnown: true,
  ...overrides,
});

const stateWith = (answer, phase = 'ready') => ({ phase, answer });

const preview = (overrides = {}) => ({
  entityCount: 2,
  segmentCount: 5,
  truncated: false,
  bounds: [0, 0, 22, 10],
  paths: [
    { closed: false, points: [[0, 0], [1, 0.5]] },
    { closed: true, points: [[0, 0], [1, 0], [1, 1], [0, 1]] },
  ],
  ...overrides,
});

test('the helper speaks cad_xref_attach_info with exactly path and pathType', async () => {
  assert.equal(XREF_ATTACH_INFO_COMMAND, 'cad_xref_attach_info');
  assert.equal(XREF_ATTACH_INFO_KIND, 'xrefAttachInfo');
  assert.ok(XREF_ATTACH_INFO_DEBOUNCE_MS > 0);
  assert.deepEqual([...XREF_ATTACH_UNIT_TOKENS], ['mm', 'cm', 'm', 'in', 'ft', 'unknown']);
  const host = recordingInvoke(ready());
  const answer = await readXrefAttachInfo(host.invoke, 'refs/inch.dxf', 'relative');
  assert.deepEqual(host.calls, [{
    command: 'cad_xref_attach_info',
    args: { path: 'refs/inch.dxf', pathType: 'relative' },
  }]);
  assert.equal(answer.sourceUnit, 'in');
  assert.equal(answer.hostUnit, 'mm');
  assert.equal(answer.factor, 25.4);
  assert.equal(answer.factorKnown, true);
});

test('a host refusal is thrown verbatim and a malformed answer is refused', async () => {
  for (const message of [
    'unsupported-runtime: xrefAttachInfo (this host has no external-reference file source; no referenced drawing was read)',
    'xref.attach_info_missing: refs/site.dxf: missing',
    'xref.attach_info_unsupported_format: notes.txt: not a .dxf or .dwg drawing path',
  ]) {
    const refused = recordingInvoke(() => new Error(message));
    await assert.rejects(() => readXrefAttachInfo(refused.invoke, 'refs/site.dxf', 'relative'),
      error => {
        assert.equal(error, message, 'the host sentence is preserved verbatim');
        return true;
      });
  }
  for (const bad of [
    null,
    { ...ready(), readOnly: false },
    { ...ready(), pathType: 'bogus' },
    { ...ready(), sourceUnit: 'metres' },
    { ...ready(), factorKnown: false, factor: 25.4 },
    { ...ready(), factorKnown: true, factor: null },
    { ...ready(), factorKnown: true, factor: 0 },
    { ...ready(), factorKnown: true, factor: -1 },
    { ...ready({ sourceUnit: 'unknown' }), factorKnown: true, factor: 1 },
    { ...ready({ hostUnit: 'unknown' }), factorKnown: true, factor: 1 },
    { ...ready(), resolvedPath: null },
    { ...ready(), savedPath: null },
    { ...ready(), format: 'dgn' },
    { ...ready(), pathType: 'none', resolvedPath: '/drawings/refs/inch.dxf' },
    { ...ready(), pathType: 'none', sourceUnit: 'unknown', factor: null, factorKnown: false },
  ]) {
    assert.equal(parseXrefAttachInfoAnswer(bad), null, JSON.stringify(bad));
  }
  const malformed = recordingInvoke({ ...ready(), readOnly: false });
  await assert.rejects(
    () => readXrefAttachInfo(malformed.invoke, 'refs/inch.dxf', 'relative'),
    /xref\.attach_info_invalid_answer/,
  );
});

test('parse accepts a real known answer and a truthful unknown/no-path answer', () => {
  const known = parseXrefAttachInfoAnswer(ready());
  assert.ok(known);
  assert.equal(known.factorKnown, true);
  assert.equal(known.factor, 25.4);

  const unknown = parseXrefAttachInfoAnswer(ready({
    sourceUnit: 'unknown',
    factor: null,
    factorKnown: false,
  }));
  assert.ok(unknown);
  assert.equal(unknown.sourceUnit, 'unknown');
  assert.equal(unknown.factor, null);
  assert.equal(unknown.factorKnown, false);

  const none = parseXrefAttachInfoAnswer(ready({
    pathType: 'none',
    resolvedPath: null,
    foundIn: null,
    savedPath: null,
    format: null,
    sourceUnit: 'unknown',
    hostUnit: 'unknown',
    factor: null,
    factorKnown: false,
  }));
  assert.ok(none);
  assert.equal(none.pathType, 'none');
  assert.equal(none.resolvedPath, null);
  assert.equal(none.savedPath, null);
  assert.equal(none.foundIn, null);
  assert.equal(none.format, null);
});

test('a real preview parses strictly; absent/null is honest and malformed preview refuses the answer', async () => {
  const withPreview = parseXrefAttachInfoAnswer(ready({ preview: preview() }));
  assert.ok(withPreview);
  assert.equal(withPreview.preview.entityCount, 2);
  assert.equal(withPreview.preview.segmentCount, 5);
  assert.equal(withPreview.preview.truncated, false);
  assert.deepEqual([...withPreview.preview.bounds], [0, 0, 22, 10]);
  assert.deepEqual(
    withPreview.preview.paths.map(path => [path.closed, path.points.length]),
    [[false, 2], [true, 4]],
  );

  // An old host omits the field; an explicit null is the same no-preview state.
  assert.equal(parseXrefAttachInfoAnswer(ready()).preview, null);
  assert.equal(parseXrefAttachInfoAnswer(ready({ preview: null })).preview, null);

  const tooManyPaths = Array.from({ length: XREF_ATTACH_PREVIEW_MAX_PATHS + 1 }, () => (
    { closed: false, points: [[0, 0], [1, 1]] }
  ));
  const longPath = {
    closed: false,
    points: Array.from({ length: 4097 }, (_, index) => [0, 0]),
  };
  assert.equal(XREF_ATTACH_PREVIEW_MAX_POINTS, 4096);
  for (const bad of [
    { ...ready(), preview: 'sketch' },
    { ...ready(), preview: preview({ entityCount: -1 }) },
    { ...ready(), preview: preview({ entityCount: 1.5 }) },
    { ...ready(), preview: preview({ entityCount: 1 }) },
    { ...ready(), preview: preview({ segmentCount: 4 }) },
    { ...ready(), preview: preview({ segmentCount: '5' }) },
    { ...ready(), preview: preview({ truncated: 1 }) },
    { ...ready(), preview: preview({ bounds: [0, 0, 10] }) },
    { ...ready(), preview: preview({ bounds: [0, 0, Infinity, 10] }) },
    { ...ready(), preview: preview({ bounds: [10, 0, 0, 10] }) },
    { ...ready(), preview: preview({ bounds: [0, 10, 10, 0] }) },
    { ...ready(), preview: preview({ bounds: [-1e308, 0, 1e308, 10] }) },
    { ...ready(), preview: preview({ paths: [] }) },
    { ...ready(), preview: preview({ paths: [{ closed: false, points: [[0, 0]] }] }) },
    { ...ready(), preview: preview({ paths: [{ closed: 'no', points: [[0, 0], [1, 1]] }] }) },
    { ...ready(), preview: preview({ paths: [{ closed: false, points: [[0, 0], [1.2, 1]] }] }) },
    { ...ready(), preview: preview({ paths: [{ closed: false, points: [[0, 0], [1, NaN]] }] }) },
    { ...ready(), preview: preview({ paths: [{ closed: false, points: [[0, 0], [1, 1, 1]] }] }) },
    { ...ready(), preview: preview({ entityCount: 1, segmentCount: 1, paths: [
      { closed: false, points: [[0, 0], [1, 1]] }, { closed: false, points: [[0, 0], [1, 1]] },
    ] }) },
    { ...ready(), preview: preview({ paths: tooManyPaths }) },
    { ...ready(), preview: preview({ entityCount: 1, segmentCount: 4096, paths: [longPath] }) },
    { ...ready({ pathType: 'none', resolvedPath: null, foundIn: null, savedPath: null, format: null,
      sourceUnit: 'unknown', hostUnit: 'unknown', factor: null, factorKnown: false }), preview: preview() },
  ]) {
    assert.equal(parseXrefAttachInfoAnswer(bad), null, JSON.stringify(bad));
  }
  const malformed = recordingInvoke({ ...ready(), preview: preview({ bounds: [0, 0, 'x', 10] }) });
  await assert.rejects(
    () => readXrefAttachInfo(malformed.invoke, 'refs/inch.dxf', 'relative'),
    /xref\.attach_info_invalid_answer/,
  );
});

test('Block Unit shows only the real answer for this exact path/pathType; unknown or old host stays blank', () => {
  const answer = parseXrefAttachInfoAnswer(ready());
  assert.ok(answer);
  const input = { path: 'refs/inch.dxf', pathType: 'relative' };
  assert.equal(attachInfoMatches(answer, input), true);
  assert.equal(attachInfoMatches(answer, { ...input, path: ' refs/inch.dxf ' }), true);
  assert.equal(attachInfoMatches(answer, { ...input, pathType: 'full' }), false);
  assert.equal(attachInfoForInput(stateWith(answer, 'loading'), input), null);
  assert.equal(attachInfoForInput(stateWith(answer, 'error'), input), null);

  assert.deepEqual(attachBlockUnitDisplay(stateWith(answer), input),
    { available: true, unit: 'in', factor: 25.4 });
  const unknownAnswer = parseXrefAttachInfoAnswer(ready({
    sourceUnit: 'unknown', factor: null, factorKnown: false,
  }));
  assert.deepEqual(attachBlockUnitDisplay(stateWith(unknownAnswer), input),
    { available: true, unit: 'unknown', factor: null },
    'an unknown source unit is available as unknown, with no guessed factor');
  const knownUnitUnknownHost = parseXrefAttachInfoAnswer(ready({
    hostUnit: 'unknown', factor: null, factorKnown: false,
  }));
  assert.deepEqual(attachBlockUnitDisplay(stateWith(knownUnitUnknownHost), input),
    { available: true, unit: 'in', factor: null },
    'a known source unit with an unknown host unit still shows the unit and no factor');
  assert.deepEqual(attachBlockUnitDisplay(stateWith(answer, 'loading'), input),
    { available: false, unit: 'unknown', factor: null });
  assert.deepEqual(attachBlockUnitDisplay(stateWith(null, 'error'), input),
    { available: false, unit: 'unknown', factor: null },
    'old host/failure keeps the Block Unit fields disabled and blank');
  assert.deepEqual(attachBlockUnitDisplay(stateWith(answer), { ...input, pathType: 'full' }),
    { available: false, unit: 'unknown', factor: null },
    'a stale answer for another path type is never displayed');
});

test('Found in / Saved path prefer the host answer (including null) and fall back to lexical text', () => {
  const answer = parseXrefAttachInfoAnswer(ready({
    path: '/drawings/refs/New Plan/Base.DWG',
    resolvedPath: '/drawings/refs/New Plan/Base.DWG',
    foundIn: '/drawings/refs/New Plan',
    savedPath: 'refs/New Plan/Base.DWG',
  }));
  const input = { path: '/drawings/refs/New Plan/Base.DWG', pathType: 'relative' };
  assert.deepEqual(attachPathInfoDisplay(stateWith(answer), input), {
    foundIn: '/drawings/refs/New Plan',
    savedPath: 'refs/New Plan/Base.DWG',
  }, 'the absolute typed path still shows the host stored relative spelling');
  assert.deepEqual(attachPathInfoDisplay(stateWith(answer, 'loading'), input),
    attachPathInfo(input), 'loading falls back to the lexical derivation');
  assert.deepEqual(attachPathInfoDisplay(stateWith(null, 'error'), input),
    attachPathInfo(input), 'old host/failure falls back to the lexical derivation');

  const noneAnswer = parseXrefAttachInfoAnswer(ready({
    path: 'refs/inch.dxf',
    pathType: 'none',
    resolvedPath: null,
    foundIn: null,
    savedPath: null,
    format: null,
    sourceUnit: 'unknown',
    hostUnit: 'unknown',
    factor: null,
    factorKnown: false,
  }));
  assert.deepEqual(attachPathInfoDisplay(stateWith(noneAnswer), {
    path: 'refs/inch.dxf', pathType: 'none',
  }), { foundIn: null, savedPath: null },
  'No path shows <None> for both details from the host answer');
});

test('unit labels reuse the catalog tokens and factors display their real number', () => {
  assert.equal(attachUnitLabelKey('mm'), 'units_dialog.unit.mm');
  assert.equal(attachUnitLabelKey('cm'), 'units_dialog.unit.cm');
  assert.equal(attachUnitLabelKey('m'), 'units_dialog.unit.m');
  assert.equal(attachUnitLabelKey('in'), 'units_dialog.unit.in');
  assert.equal(attachUnitLabelKey('ft'), 'units_dialog.unit.ft');
  assert.equal(attachUnitLabelKey('unknown'), null, 'unknown renders a dash, not a guessed name');
  assert.equal(formatAttachFactor(25.4), '25.4');
  assert.equal(formatAttachFactor(0.001), '0.001');
  assert.equal(formatAttachFactor(null), '');
});

test('the dialog debounces the host read, renders real Block Unit values and keeps the official shape', async () => {
  const dialog = await readModule('references/XrefAttachDialog.tsx');
  const helper = await readModule('references/xref-attach-info.ts');
  assert.ok(dialog.includes("import React, { useEffect, useRef, useState } from 'react';"));
  assert.ok(dialog.includes('readXrefAttachInfo(invoke, trimmed, pathType)'),
    'the dialog calls the shared read helper through the one transport seam');
  assert.ok(dialog.includes('setTimeout'), 'the host read is debounced, not per keystroke');
  assert.ok(dialog.includes('XREF_ATTACH_INFO_DEBOUNCE_MS'));
  assert.ok(dialog.includes('clearTimeout(timer)'), 'a new path/type cancels the pending read');
  assert.ok(dialog.includes('infoSeq.current !== seq'), 'stale answers are ignored');
  assert.ok(dialog.includes('attachPathRefusalKey(path) !== null'),
    'locally invalid paths never reach the host');
  assert.ok(dialog.includes('attachPathInfoDisplay(infoState, { path, pathType })'));
  assert.ok(dialog.includes('attachBlockUnitDisplay(infoState, { path, pathType })'));
  assert.ok(dialog.includes('value={unitText}'));
  assert.ok(dialog.includes('value={factorText}'));
  assert.equal(dialog.includes('value="—"'), false,
    'Block Unit is no longer a hard-coded placeholder');
  assert.ok(dialog.includes('disabled={!blockUnit.available}'),
    'Block Unit is disabled only without a real host answer');
  assert.ok(dialog.includes('readOnly'));
  assert.ok(dialog.includes('attachUnitLabelKey(blockUnit.unit)'));
  assert.ok(dialog.includes('formatAttachFactor(blockUnit.factor)'));
  assert.ok(dialog.includes("t('references.attach.unit_loading')"));
  assert.ok(dialog.includes("t('references.attach.unit_unavailable')"));
  assert.equal(dialog.includes("t('references.attach.block_unit_reason')"), false);
  assert.equal(dialog.includes("t('references.attach.path_label')"), false,
    'the independent Path row is gone');
  assert.equal(dialog.includes('xref-attach__path-line'), false,
    'the old Path-line grid class is gone');

  // Official top row: Name input + arrow + Browse button, no separate Path row.
  const nameLineStart = dialog.indexOf('className="xref-attach__name-line"');
  const browseAt = dialog.indexOf('className="xref-attach__browse"');
  assert.ok(nameLineStart > 0 && browseAt > nameLineStart,
    'Browse... sits on the Name row');
  assert.ok(dialog.includes("t('references.attach.name_label')"));
  assert.ok(dialog.includes('onPathChange(picked)'), 'Browse still fills the path');
  assert.ok(dialog.includes('pickFile(invoke, {'));

  // Saved path is both the real host/lexical display and the editable path input.
  assert.ok(dialog.includes('id="xref-attach-path"'));
  assert.ok(dialog.includes('value={path}'));
  assert.ok(dialog.includes('onPathChange(event.target.value)'));
  assert.ok(dialog.includes('aria-label={t(\'references.attach.saved_path_label\')}'));
  assert.ok(dialog.includes('pathInfo.foundIn ?? noneValue'));
  assert.ok(dialog.includes('pathInfo.savedPath ?? noneValue'));
  assert.ok(dialog.includes('pathInfo.savedPath !== path.trim()'));

  // Preview renders the real linework as inline SVG or a short neutral state:
  // no thumbnail, no image/canvas, no invented placeholder dash.
  assert.ok(dialog.includes('className="xref-attach__preview xref-attach__preview--drawing"'));
  assert.ok(dialog.includes('attachPreviewDisplay(infoState, { path, pathType })'));
  assert.ok(dialog.includes("previewDisplay.kind === 'preview'"));
  assert.ok(dialog.includes('<svg'));
  assert.ok(dialog.includes('viewBox={previewDisplay.model.viewBox}'));
  assert.ok(dialog.includes('preserveAspectRatio="xMidYMid meet"'));
  assert.ok(dialog.includes('role="img"'));
  assert.ok(dialog.includes('aria-label={t(previewDisplay.ariaLabelKey)}'));
  assert.ok(dialog.includes('previewDisplay.model.paths.map'));
  assert.ok(dialog.includes('d={shape.d}'));
  assert.ok(dialog.includes('fill="none"'));
  assert.ok(dialog.includes('stroke="currentColor"'));
  assert.ok(dialog.includes("t(previewDisplay.messageKey)"));
  assert.ok(dialog.includes("t(previewDisplay.truncatedKey)"));
  assert.equal(dialog.includes('aria-disabled="true"'), false);
  assert.equal(dialog.includes("t('references.attach.preview_reason')"), false);
  assert.equal(dialog.includes("t('references.attach.preview_placeholder')"), false);
  assert.equal(dialog.includes('<img'), false);
  assert.equal(dialog.includes('<canvas'), false);

  // The helper validates and uses only strippable relative-import syntax.
  assert.ok(helper.includes("from './xref-attach.ts'"));
  assert.ok(helper.includes("from '../host/invoke.ts'"));
  assert.equal(helper.includes('enum '), false);
  assert.equal(helper.includes('namespace '), false);
});

test('the new Attach copy is bilingual, neutral and has no stale keys or product names', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const key of [
    'references.attach.unit_loading', 'references.attach.unit_unavailable',
    'references.attach.preview_aria', 'references.attach.preview_loading',
    'references.attach.preview_no_preview', 'references.attach.preview_truncated',
    'units_dialog.unit.mm', 'units_dialog.unit.cm', 'units_dialog.unit.m',
    'units_dialog.unit.in', 'units_dialog.unit.ft',
  ]) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].length > 0);
    assert.ok(zh[key].length > 0);
    assert.doesNotMatch(en[key], /autocad|2024|development|host/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024|开发|宿主/, key);
  }
  assert.equal(en['references.attach.path_label'], undefined);
  assert.equal(zh['references.attach.path_label'], undefined);
  assert.equal(en['references.attach.block_unit_reason'], undefined);
  assert.equal(zh['references.attach.block_unit_reason'], undefined);
  assert.equal(en['references.attach.preview_placeholder'], undefined);
  assert.equal(zh['references.attach.preview_placeholder'], undefined);
  assert.equal(en['references.attach.preview_reason'], undefined);
  assert.equal(zh['references.attach.preview_reason'], undefined);
  assert.match(en['references.attach.name_label'], /Name:/);
  assert.match(zh['references.attach.name_label'], /名称：/);
  assert.match(en['references.attach.unit_loading'], /source units/i);
  assert.match(zh['references.attach.unit_loading'], /源单位/);
  assert.match(en['references.attach.unit_unavailable'], /unavailable/i);
  assert.match(zh['references.attach.unit_unavailable'], /无法获取/);
  assert.doesNotMatch(en['references.attach.unit_unavailable'], /not modeled|in this build/i);
  assert.doesNotMatch(zh['references.attach.unit_unavailable'], /未建模|本构建/);
  assert.doesNotMatch(en['references.attach.unit_loading'], /autocad|2024/i);
  assert.doesNotMatch(zh['references.attach.unit_loading'], /autocad|2024/i);
});
