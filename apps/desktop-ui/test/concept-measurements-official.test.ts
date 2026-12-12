// The concept Measurements box, per tool, checked against the official
// SketchUp Help contract.
//
// SketchUp documents one Measurements box whose meaning follows the active tool:
// lengths for Line/Rectangle/Circle, a distance for Push/Pull/Offset/Move, an
// angle for Rotate and a factor for Scale. The reference pages are recorded on
// each row below. This suite pins the **implemented** mapping table
// (`TOOL_PARAMETERS`) and the host-mirrored acceptance domain
// (`TOOL_PARAMETER_SPECS.offered`) so a tool cannot silently gain, lose or
// accept a value the official box would not.
//
// It is not a claim of full SketchUp parity: the rows below are the parameters
// this build actually projects. Circle sides, comma-separated rectangle
// dimensions, per-axis scale and array suffixes are documented SketchUp forms
// that this build does not model; they are absent here rather than faked.

import test from 'node:test';
import assert from 'node:assert/strict';

import {
  TOOL_PARAMETER_SPECS,
  TOOL_PARAMETERS,
} from '../src/tools/tool-parameter-specs.ts';

const HELP = {
  measurements: 'https://help.sketchup.com/en/using-measurements-box',
  line: 'https://help.sketchup.com/en/sketchup/introducing-drawing-basics-and-concepts',
  shapes: 'https://help.sketchup.com/en/sketchup/drawing-basic-shapes',
  pushPull: 'https://help.sketchup.com/en/sketchup/pushing-and-pulling-shapes-3d',
  offset: 'https://help.sketchup.com/en/sketchup/offsetting-line-existing-geometry',
  move: 'https://help.sketchup.com/en/sketchup/moving-entities-around',
  rotate: 'https://help.sketchup.com/en/sketchup/flipping-mirroring-rotating-and-arrays',
  scale: 'https://help.sketchup.com/en/sketchup/scaling-your-model-or-parts-your-model',
};

// One row per official measurement-bearing tool. `accepted` values must be
// offered (a real typed target); `refused` values must not be offered (the host
// refuses them, and the control must never present them as reachable).
const ROWS = [
  {
    tool: 'draw.line', command: 'LINE', url: HELP.line,
    keys: ['lineLength', 'lineAngle'],
    accepted: { lineLength: [0, 12.5], lineAngle: [0, -30, 30] },
    refused: { lineLength: [-1, NaN, Infinity], lineAngle: [NaN, Infinity] },
  },
  {
    tool: 'draw.rectang', command: 'RECTANG', url: HELP.shapes,
    keys: ['rectWidth', 'rectHeight'],
    // Signed extents: a negative value is the documented opposite-direction
    // form, so it is offered; NaN/infinity are not.
    accepted: { rectWidth: [0, 20, -20], rectHeight: [0, 5, -5] },
    refused: { rectWidth: [NaN, Infinity], rectHeight: [NaN, Infinity] },
  },
  {
    tool: 'draw.circle', command: 'CIRCLE', url: HELP.shapes,
    keys: ['circleRadius', 'circleSides'],
    accepted: { circleRadius: [0, 5], circleSides: [0, 3, 24, 1024] },
    refused: { circleRadius: [-1, NaN, Infinity], circleSides: [1, 2, 1025, 3.5] },
  },
  {
    tool: 'draw.rotate', command: 'ROTATE', url: HELP.rotate,
    keys: ['rotateAngle'],
    // SketchUp's Rotate box takes a signed angle; no implicit wrap/clamp.
    accepted: { rotateAngle: [0, -30, 30, 360] },
    refused: { rotateAngle: [NaN, Infinity] },
  },
  {
    tool: 'draw.move', command: 'MOVE', url: HELP.move,
    // The distance plus the official `3x`/`3*`/`3/` array suffix (count + mode).
    keys: ['moveDistance', 'moveArrayCount', 'moveArrayMode'],
    accepted: {
      moveDistance: [0, 12.5],
      moveArrayCount: [0, 1, 3, 1024],
      moveArrayMode: [0, 1],
    },
    refused: {
      moveDistance: [-1, NaN, Infinity],
      moveArrayCount: [-1, 1.5, 1025, NaN],
      moveArrayMode: [-1, 2, 0.5],
    },
  },
  {
    tool: 'draw.scale', command: 'SCALE', url: HELP.scale,
    keys: ['scaleFactor'],
    // A factor is a magnitude; the cursor/base point owns the direction.
    accepted: { scaleFactor: [0, 2.5, 0.5] },
    refused: { scaleFactor: [-1, NaN, Infinity] },
  },
  {
    tool: 'draw.offset', command: 'OFFSET', url: HELP.offset,
    keys: ['offsetDistance'],
    accepted: { offsetDistance: [0, 4] },
    refused: { offsetDistance: [-1, NaN, Infinity] },
  },
  {
    tool: 'draw.presspull', command: 'PRESSPULL', url: HELP.pushPull,
    keys: ['pressPullDistance'],
    // The signed distance is the documented pull (+) / push (-); 0 is the unset
    // sentinel the command refuses only at execute, so the control can clear it.
    accepted: { pressPullDistance: [0, 2.5, -2.5, 1_000_000] },
    refused: { pressPullDistance: [1_000_001, -1_000_001, NaN, Infinity] },
  },
];

test('every official measurement tool keeps its exact parameter set and gating command', () => {
  for (const row of ROWS) {
    assert.ok(row.url.startsWith('https://help.sketchup.com/'), `${row.tool} needs an official URL`);
    assert.deepEqual(
      TOOL_PARAMETERS[row.tool],
      { command: row.command, keys: row.keys },
      `${row.tool} measurement contract drifted`,
    );
    assert.equal(TOOL_PARAMETER_SPECS[row.keys[0]]?.statusKey, row.keys[0]);
    for (const key of row.keys) {
      const spec = TOOL_PARAMETER_SPECS[key];
      assert.ok(spec, `${key} has no spec`);
      assert.equal(spec.kind, 'number', `${key} must be a numeric measurement`);
      assert.equal(spec.typed, true, `${key} must accept a typed value`);
    }
  }
});

test('the offered domain matches the host acceptance rule per parameter', () => {
  for (const row of ROWS) {
    for (const key of row.keys) {
      const offered = TOOL_PARAMETER_SPECS[key].offered;
      for (const value of row.accepted[key] ?? []) {
        assert.equal(offered(value), true, `${row.tool}/${key} must offer ${value}`);
      }
      for (const value of row.refused[key] ?? []) {
        assert.equal(offered(value), false, `${row.tool}/${key} must refuse ${value}`);
      }
    }
  }
});

test('a concept tool without a documented measurement row has no invented parameter', () => {
  // These are real concept tools whose official Measurements box is a readout or
  // has no typed target at all (Select, Orbit, Walk, Follow Me, Rotated
  // Rectangle, Pie, Freehand, Paint, Scenes, Styles, Shadows, Fog, Outliner).
  // A `draw.*` row for one of them would be a control with nowhere to go.
  for (const tool of [
    'draw.select', 'draw.orbit', 'draw.walk', 'draw.lookaround',
    'draw.followme', 'draw.rectangrotated', 'draw.pie', 'draw.sketch',
    'draw.union', 'draw.subtract', 'draw.intersect',
  ]) {
    assert.equal(TOOL_PARAMETERS[tool], undefined, `${tool} must not own a measurement row`);
  }
});
