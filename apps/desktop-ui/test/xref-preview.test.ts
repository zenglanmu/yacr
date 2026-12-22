// Contract tests for the pure XREF Attach preview helpers: aspect-preserving
// viewBox, normalized point mapping with the documented Y flip (wire Y is CAD
// Y up; SVG Y runs down), path data, and the display selector that only shows a
// real preview for the current path/path type.
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseXrefAttachInfoAnswer } from '../src/references/xref-attach-info.ts';
import {
  XREF_PREVIEW_ARIA_KEY, XREF_PREVIEW_EMPTY_KEY, XREF_PREVIEW_LOADING_KEY,
  XREF_PREVIEW_TRUNCATED_KEY, attachPreviewDisplay, buildPreviewSvgModel,
  previewPathData, previewPointToViewBox, previewViewBox,
} from '../src/references/xref-preview.ts';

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

const readyAnswer = (previewValue) => parseXrefAttachInfoAnswer({
  readOnly: true,
  path: 'refs/site.dxf',
  pathType: 'relative',
  resolvedPath: '/drawings/refs/site.dxf',
  foundIn: '/drawings/refs',
  savedPath: 'refs/site.dxf',
  format: 'dxf',
  sourceUnit: 'mm',
  hostUnit: 'mm',
  factor: 1,
  factorKnown: true,
  preview: previewValue,
});

test('the viewBox keeps the real bounds aspect and centers a degenerate axis', () => {
  assert.deepEqual(previewViewBox(preview()), { width: 1000, height: 454.545, viewBox: '0 0 1000 454.545' });
  assert.deepEqual(
    previewViewBox(preview({ bounds: [0, 0, 10, 22] })),
    { width: 454.545, height: 1000, viewBox: '0 0 454.545 1000' },
  );
  assert.deepEqual(
    previewViewBox(preview({ bounds: [0, 0, 10, 0] })),
    { width: 1000, height: 1000, viewBox: '0 0 1000 1000' },
    'a zero-height source uses a square and centers its linework',
  );
  assert.deepEqual(
    previewViewBox(preview({ bounds: [0, 0, 0, 22] })),
    { width: 1000, height: 1000, viewBox: '0 0 1000 1000' },
  );
});

test('normalized points flip Y for SVG while X stays left to right', () => {
  const p = preview();
  const box = previewViewBox(p);
  // Wire (0,0) is the bottom-left corner of the bounds; SVG y is at the bottom.
  assert.deepEqual(previewPointToViewBox([0, 0], p, box), [0, 454.545]);
  // Wire (1,1) is the top-right corner; SVG y = 0.
  assert.deepEqual(previewPointToViewBox([1, 1], p, box), [1000, 0]);
  assert.deepEqual(previewPointToViewBox([1, 0.5], p, box), [1000, 227.273]);

  const flat = preview({ bounds: [0, 0, 10, 0] });
  const flatBox = previewViewBox(flat);
  assert.deepEqual(
    previewPointToViewBox([0.25, 0.75], flat, flatBox),
    [250, 500],
    'a zero-span Y axis maps to the vertical center, not an invented height',
  );
});

test('path data uses the real points, closes closed paths and carries no invented shape', () => {
  const p = preview();
  const box = previewViewBox(p);
  assert.equal(
    previewPathData(p.paths[0], p, box),
    'M 0 454.545 L 1000 227.273',
    'open path: move then line through the real normalized points',
  );
  assert.equal(
    previewPathData(p.paths[1], p, box),
    'M 0 454.545 L 1000 454.545 L 1000 0 L 0 0 Z',
    'closed path adds the closing command',
  );
  assert.equal(previewPathData({ closed: false, points: [] }, p, box), '');
});

test('the SVG model carries the preview counts, paths and truncation faithfully', () => {
  const model = buildPreviewSvgModel(preview({ truncated: true }));
  assert.equal(model.viewBox, '0 0 1000 454.545');
  assert.equal(model.width, 1000);
  assert.equal(model.height, 454.545);
  assert.equal(model.paths.length, 2);
  assert.equal(model.paths[0].d, 'M 0 454.545 L 1000 227.273');
  assert.equal(model.paths[0].closed, false);
  assert.equal(model.paths[1].closed, true);
  assert.equal(model.paths[1].pointCount, 4);
  assert.equal(model.entityCount, 2);
  assert.equal(model.segmentCount, 5);
  assert.equal(model.truncated, true);
});

test('the display selector shows a preview only for a real answer to this exact input', () => {
  const input = { path: 'refs/site.dxf', pathType: 'relative' };
  const answer = readyAnswer(preview());
  assert.ok(answer, 'valid answer parses');

  const shown = attachPreviewDisplay({ phase: 'ready', answer }, input);
  assert.equal(shown.kind, 'preview');
  assert.equal(shown.model.paths.length, 2);
  assert.equal(shown.truncated, false);
  assert.equal(shown.truncatedKey, null);
  assert.equal(shown.ariaLabelKey, XREF_PREVIEW_ARIA_KEY);

  const cut = attachPreviewDisplay(
    { phase: 'ready', answer: readyAnswer(preview({ truncated: true })) },
    input,
  );
  assert.equal(cut.kind, 'preview');
  assert.equal(cut.truncatedKey, XREF_PREVIEW_TRUNCATED_KEY);

  assert.deepEqual(
    attachPreviewDisplay({ phase: 'loading', answer: null }, input),
    { kind: 'loading', messageKey: XREF_PREVIEW_LOADING_KEY },
  );
  assert.deepEqual(
    attachPreviewDisplay({ phase: 'ready', answer: readyAnswer(null) }, input),
    { kind: 'empty', messageKey: XREF_PREVIEW_EMPTY_KEY },
  );
  assert.deepEqual(
    attachPreviewDisplay({ phase: 'ready', answer: readyAnswer(undefined) }, input),
    { kind: 'empty', messageKey: XREF_PREVIEW_EMPTY_KEY },
    'an old host without the preview field shows the neutral no-preview sentence',
  );
  assert.deepEqual(
    attachPreviewDisplay({ phase: 'error', answer: null }, input),
    { kind: 'empty', messageKey: XREF_PREVIEW_EMPTY_KEY },
  );
  assert.deepEqual(
    attachPreviewDisplay({ phase: 'ready', answer }, { ...input, pathType: 'full' }),
    { kind: 'empty', messageKey: XREF_PREVIEW_EMPTY_KEY },
    'a stale preview for another path type never leaks',
  );
});
