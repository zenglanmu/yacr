// Edge/corner contract for the ViewCube: projection, visibility, picking, view
// mapping, hover paint and the component wiring.
//
// Geometric/structural only, not pixel tests: the cube's edges and corners are
// projected from the host camera basis, only parts incident to a visible face
// can be picked, and every edge/corner click resolves to one of the seven
// existing standard views (an edge or corner never invents a view name).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  CUBE_CORNERS,
  CUBE_EDGES,
  drawCube,
  facePart,
  partStandardView,
  pickCube,
  pickCubePart,
  projectCube,
  projectCubeCorners,
  projectCubeEdges,
} from '../src/cad/viewcube-canvas.ts';
import { viewCubeBasis } from '../src/cad/viewcube.ts';
import { STANDARD_VIEW_KEYS } from '../src/cad/view3d.ts';

const SIZE = 128;
const CENTRE = { x: SIZE / 2, y: SIZE / 2 };
const camera = overrides => ({
  mode: '3d',
  projection: 'orthographic',
  eye: [0, 0, 10],
  target: [0, 0, 0],
  up: [0, 1, 0],
  ...overrides,
});
// Canonical view bases (already covered as bases by viewcube.test.ts): FRONT is
// the identity basis, ISO is the exact (1,-1,1) diagonal that shows front, right
// and top with the shared corner at the box centre.
const FRONT = viewCubeBasis(camera({ eye: [0, -10, 0], up: [0, 0, 1] }));
const ISO = viewCubeBasis(camera({ eye: [1, -1, 1], up: [0, 0, 1] }));
const ISO_VISIBLE = ['front', 'right', 'top'];
const cubePalette = {
  face: '#cube-face', faceTop: '#cube-face-top', faceSide: '#cube-face-side',
  faceHover: '#cube-face-hover', bevel: '#cube-bevel', edge: '#cube-edge',
  text: '#cube-text', textDisabled: '#cube-text-disabled', accent: '#accent',
  compass: '#cube-compass', compassLabel: '#cube-compass-label',
};

const edgeById = id => {
  const hit = CUBE_EDGES.find(candidate => candidate.id === id);
  assert.ok(hit, `${id} exists`);
  return hit;
};
const cornerById = id => {
  const hit = CUBE_CORNERS.find(candidate => candidate.id === id);
  assert.ok(hit, `${id} exists`);
  return hit;
};
const projectedEdge = (basis, id) => {
  const hit = projectCubeEdges(basis, SIZE).find(candidate => candidate.part.id === id);
  assert.ok(hit, `${id} projects`);
  return hit;
};
const projectedCorner = (basis, id) => {
  const hit = projectCubeCorners(basis, SIZE).find(candidate => candidate.part.id === id);
  assert.ok(hit, `${id} projects`);
  return hit;
};

/** A recording 2D context: fills, strokes, arcs and labels. */
function recorder() {
  const fills = [];
  const strokes = [];
  const arcs = [];
  let stack = [];
  let fill = null;
  let stroke = null;
  let lineWidth = 1;
  const ctx = {
    save() { stack.push({ fill, stroke, lineWidth }); },
    restore() { ({ fill, stroke, lineWidth } = stack.pop() ?? { fill: null, stroke: null, lineWidth: 1 }); },
    translate() {},
    transform() {},
    beginPath() {},
    moveTo() {},
    lineTo() {},
    quadraticCurveTo() {},
    closePath() {},
    arc(x, y, radius) { arcs.push({ x, y, radius }); },
    clip() {},
    createRadialGradient() { return { addColorStop() {} }; },
    setLineDash() {},
    setTransform() {},
    clearRect() {},
    fill() { fills.push(fill); },
    stroke() { strokes.push({ stroke, lineWidth }); },
    fillText() {},
    measureText(text) { return { width: text.length * 6 }; },
    set fillStyle(value) { fill = value; },
    set strokeStyle(value) { stroke = value; },
    set lineWidth(value) { lineWidth = value; },
    set globalAlpha(value) {},
    set font(value) {},
    set textAlign(value) {},
    set textBaseline(value) {},
  };
  return { ctx, fills, strokes, arcs };
}

test('the cube exposes twelve edges and eight corners with stable ids', () => {
  assert.equal(CUBE_EDGES.length, 12, 'a cube has twelve edges');
  assert.equal(CUBE_CORNERS.length, 8, 'a cube has eight corners');
  assert.equal(new Set(CUBE_EDGES.map(edge => edge.id)).size, 12, 'edge ids are unique');
  assert.equal(new Set(CUBE_CORNERS.map(corner => corner.id)).size, 8, 'corner ids are unique');
  for (const edge of CUBE_EDGES) {
    assert.equal(edge.kind, 'edge');
    assert.equal(edge.faces.length, 2, `${edge.id} joins two faces`);
    assert.equal(new Set(edge.faces).size, 2);
    assert.equal(edge.corners.length, 2);
    assert.ok(edge.id.startsWith('edge:'), `${edge.id} is a stable edge id`);
  }
  for (const corner of CUBE_CORNERS) {
    assert.equal(corner.kind, 'corner');
    assert.equal(corner.faces.length, 3, `${corner.id} joins three faces`);
    assert.equal(new Set(corner.faces).size, 3);
    assert.ok(corner.id.startsWith('corner:'), `${corner.id} is a stable corner id`);
  }
  // Every face owns four edges and four corners; opposite faces share no part.
  for (const face of ['front', 'back', 'left', 'right', 'top', 'bottom']) {
    assert.equal(CUBE_EDGES.filter(edge => edge.faces.includes(face)).length, 4, `${face} edges`);
    assert.equal(CUBE_CORNERS.filter(corner => corner.faces.includes(face)).length, 4, `${face} corners`);
    assert.equal(facePart(face).faces[0], face);
  }
  for (const [a, b] of [['front', 'back'], ['left', 'right'], ['top', 'bottom']]) {
    assert.equal(CUBE_EDGES.some(edge => edge.faces.includes(a) && edge.faces.includes(b)), false);
    assert.equal(CUBE_CORNERS.some(corner => corner.faces.includes(a) && corner.faces.includes(b)), false);
  }
});

test('projected edges and corners are culled with the faces they touch', () => {
  const edges = projectCubeEdges(ISO, SIZE);
  const corners = projectCubeCorners(ISO, SIZE);
  assert.equal(edges.length, 12);
  assert.equal(corners.length, 8);
  assert.deepEqual(
    edges.filter(edge => edge.visible).map(edge => edge.part.id).sort(),
    [
      'edge:back+right', 'edge:back+top', 'edge:front+bottom', 'edge:front+left',
      'edge:front+right', 'edge:front+top', 'edge:left+top', 'edge:right+bottom',
      'edge:right+top',
    ],
    'the isometric view sees the nine edges incident to front, right or top',
  );
  assert.equal(corners.filter(corner => corner.visible).length, 7);
  assert.equal(projectedEdge(ISO, 'edge:back+left').visible, false, 'the edge between two hidden faces is culled');
  assert.equal(projectedCorner(ISO, 'corner:back+left+bottom').visible, false, 'the hidden corner is culled');

  // The front view sees the four front edges and the four front corners only.
  assert.deepEqual(
    projectCubeEdges(FRONT, SIZE).filter(edge => edge.visible).map(edge => edge.part.id).sort(),
    ['edge:front+bottom', 'edge:front+left', 'edge:front+right', 'edge:front+top'],
  );
  assert.equal(projectCubeCorners(FRONT, SIZE).filter(corner => corner.visible).length, 4);

  // An invalid box invents no coordinates.
  assert.deepEqual(projectCubeEdges(ISO, 0), []);
  assert.deepEqual(projectCubeCorners(ISO, 0), []);
});

test('picking prefers a visible corner, then a visible edge, and leaves face centres to pickCube', () => {
  // In the exact isometric view the shared corner of the three visible faces
  // sits at the box centre.
  assert.equal(pickCubePart(ISO, CENTRE, SIZE)?.id, 'corner:front+right+top');

  // Every visible edge is picked at its midpoint.
  for (const edge of projectCubeEdges(ISO, SIZE).filter(candidate => candidate.visible)) {
    const midpoint = {
      x: (edge.start.x + edge.end.x) / 2,
      y: (edge.start.y + edge.end.y) / 2,
    };
    assert.equal(pickCubePart(ISO, midpoint, SIZE)?.id, edge.part.id, `${edge.part.id} midpoint`);
  }

  // The middle of each visible face is still a face click: the part picker
  // returns null there and the face picker owns it.
  for (const id of ['front', 'right', 'top']) {
    const face = projectCube(ISO, SIZE).find(candidate => candidate.id === id);
    assert.ok(face);
    assert.equal(pickCubePart(ISO, face.center, SIZE), null, `${id} centre is not a part`);
    assert.equal(pickCube(ISO, face.center, SIZE), id, `${id} centre picks the face`);
  }

  // Hidden parts are never targets, even at their projected position.
  const hiddenEdge = projectedEdge(ISO, 'edge:back+left');
  const hiddenMidpoint = {
    x: (hiddenEdge.start.x + hiddenEdge.end.x) / 2,
    y: (hiddenEdge.start.y + hiddenEdge.end.y) / 2,
  };
  assert.notEqual(pickCubePart(ISO, hiddenMidpoint, SIZE)?.id, 'edge:back+left');
  const hiddenCorner = projectedCorner(ISO, 'corner:back+left+bottom');
  assert.notEqual(pickCubePart(ISO, hiddenCorner.point, SIZE)?.id, 'corner:back+left+bottom');

  // A face-on view still exposes its outline: the four front edges and four
  // corners are targets, while the face centre remains the face view.
  const front = projectCube(FRONT, SIZE).find(candidate => candidate.id === 'front');
  assert.equal(pickCubePart(FRONT, front.center, SIZE), null);
  assert.equal(pickCube(FRONT, front.center, SIZE), 'front');
  const topEdge = projectedEdge(FRONT, 'edge:front+top');
  assert.equal(pickCubePart(FRONT, { x: (topEdge.start.x + topEdge.end.x) / 2, y: (topEdge.start.y + topEdge.end.y) / 2 }, SIZE)?.id, 'edge:front+top');
  const frontCorner = projectedCorner(FRONT, 'corner:front+right+top');
  assert.equal(pickCubePart(FRONT, frontCorner.point, SIZE)?.id, 'corner:front+right+top');

  // Outside, non-finite and zero boxes are honestly nothing.
  assert.equal(pickCubePart(ISO, { x: 1, y: 1 }, SIZE), null);
  assert.equal(pickCubePart(ISO, { x: SIZE + 4, y: SIZE / 2 }, SIZE), null);
  assert.equal(pickCubePart(ISO, { x: Number.NaN, y: 10 }, SIZE), null);
  assert.equal(pickCubePart(ISO, CENTRE, 0), null);
});

test('edges and corners map only to the seven existing standard views', () => {
  for (const face of ['front', 'back', 'left', 'right', 'top', 'bottom']) {
    assert.equal(partStandardView(facePart(face)), face, `${face} keeps its own view`);
  }
  const parts = [...CUBE_EDGES, ...CUBE_CORNERS];
  for (const candidate of parts) {
    for (const visible of [ISO_VISIBLE, ['front'], ['top'], ['left', 'front'], []]) {
      const view = partStandardView(candidate, visible);
      assert.ok(STANDARD_VIEW_KEYS.includes(view), `${candidate.id} (${visible.join('+')}) -> ${view} is an existing view`);
    }
  }
  // The canonical isometric view: the three-face corner and the three edges
  // around it send the isometric view (the only supported multi-face view).
  assert.equal(partStandardView(cornerById('corner:front+right+top'), ISO_VISIBLE), 'isometric');
  for (const id of ['edge:front+right', 'edge:front+top', 'edge:right+top']) {
    assert.equal(partStandardView(edgeById(id), ISO_VISIBLE), 'isometric', id);
  }
  // A silhouette edge turns toward the adjacent face the user cannot see.
  assert.equal(partStandardView(edgeById('edge:front+left'), ISO_VISIBLE), 'left');
  assert.equal(partStandardView(edgeById('edge:front+bottom'), ISO_VISIBLE), 'bottom');
  assert.equal(partStandardView(edgeById('edge:back+right'), ISO_VISIBLE), 'back');
  // Hidden-side tie-break: without visibility the earlier view wins, with the
  // front visible the left side is preferred.
  assert.equal(partStandardView(edgeById('edge:front+left')), 'front');
  assert.equal(partStandardView(edgeById('edge:front+left'), ['front']), 'left');
  // From the front view the top/front edge still resolves to the combined
  // isometric view; the corner shared with the right face is the same view.
  assert.equal(partStandardView(edgeById('edge:front+top'), ['front']), 'isometric');
  assert.equal(partStandardView(cornerById('corner:front+right+top'), ['front']), 'isometric');
});

test('the painter highlights a hovered/focused edge or corner with the accent, never a hidden one', () => {
  const plain = recorder();
  drawCube(plain.ctx, ISO, SIZE, cubePalette, {});
  assert.equal(plain.strokes.some(stroke => stroke.stroke === cubePalette.accent), false, 'no accent without hover');

  // Edge: a soft halo plus the crisp accent line.
  const edge = edgeById('edge:front+top');
  const hoveredEdge = recorder();
  drawCube(hoveredEdge.ctx, ISO, SIZE, cubePalette, { hoverPart: edge });
  const accentStrokes = hoveredEdge.strokes.filter(stroke => stroke.stroke === cubePalette.accent);
  assert.ok(accentStrokes.length >= 2, 'the edge highlight paints a halo and a line');
  assert.ok(accentStrokes.some(stroke => stroke.lineWidth > 2), 'the accent line is thicker than a face edge');

  // Corner: an accent dot.
  const corner = cornerById('corner:front+right+top');
  const focusedCorner = recorder();
  drawCube(focusedCorner.ctx, ISO, SIZE, cubePalette, { focusPart: corner });
  assert.ok(focusedCorner.fills.includes(cubePalette.accent), 'the focused corner paints an accent dot');

  // A hidden edge/corner is never painted even if a stale state names it.
  const hidden = recorder();
  drawCube(hidden.ctx, ISO, SIZE, cubePalette, { hoverPart: edgeById('edge:back+left') });
  assert.equal(hidden.strokes.some(stroke => stroke.stroke === cubePalette.accent), false);
  assert.equal(hidden.fills.includes(cubePalette.accent), false);
});

test('the component wires edge/corner hover, clicks, keyboard and the small menu to existing actions', async () => {
  const view = await readModule('components/ViewCube.tsx');
  assert.ok(view.includes('CUBE_EDGES') && view.includes('CUBE_CORNERS'));
  assert.ok(view.includes('pickCubePart('), 'edges/corners are hit-tested');
  assert.ok(view.includes('partStandardView('), 'the target view is resolved from the existing seven');
  assert.ok(view.includes('const runPart = (part: CubeEdge | CubeCorner): void => {'));
  assert.ok(view.includes('const view = partStandardView(part, visibleFaces);'));
  assert.ok(view.includes('if (!standardViewAvailable(shell, view)) return;'));
  assert.ok(view.includes('shell.runStandardView(view);'));

  // Edge/corner picking runs after the drag branch and before the face pick.
  const upStart = view.indexOf('const handlePointerUp =');
  const upEnd = view.indexOf('const endGesture', upStart);
  assert.ok(upStart >= 0 && upEnd > upStart);
  const pointerUp = view.slice(upStart, upEnd);
  assert.ok(pointerUp.indexOf('if (gesture.dragging)') < pointerUp.indexOf('pickCubePart(basis'));
  assert.ok(pointerUp.indexOf('pickCubePart(basis') < pointerUp.indexOf('pickCube(basis'));
  assert.ok(pointerUp.includes('const direction = DIRECTION_BY_ID.get(id);'));
  assert.ok(pointerUp.includes('shell.runStandardView(direction.view);'));

  // Hover only changes the highlight state; it never dispatches a view.
  const moveStart = view.indexOf('const handlePointerMove =');
  const moveEnd = view.indexOf('const handlePointerUp =', moveStart);
  assert.ok(moveStart >= 0 && moveEnd > moveStart);
  const pointerMove = view.slice(moveStart, moveEnd);
  assert.ok(pointerMove.includes('setHoverPart('));
  assert.equal(pointerMove.includes('runStandardView'), false);
  assert.equal(pointerMove.includes('runPart('), false);

  // Keyboard: every edge/corner is a real hidden button with an accessible
  // name assembled from the existing face keys (no new catalog key).
  assert.ok(view.includes('ADJACENT_PARTS.map(part => {'));
  assert.ok(view.includes('onFocus={() => setFocusPart(part)}'));
  assert.ok(view.includes('onClick={() => runPart(part)}'));
  assert.ok(view.includes("const partLabel = part.faces.map(face => t(DIRECTION_LABEL_KEYS[face])).join(' / ');"));
  assert.ok(view.includes('aria-label={partLabel}'));
  assert.ok(view.includes('disabled={!partEnabled}'));
  assert.ok(view.includes('hoverPart,') && view.includes('focusPart,'), 'the part highlight reaches the painter');

  // The small upper-right button opens the same context menu as right click.
  assert.ok(view.includes('className="viewcube__menu"'));
  assert.ok(view.includes('aria-haspopup="menu"'));
  assert.ok(view.includes('onClick={onOpen}'));
  assert.ok(view.includes('<MenuButton onOpen={menu.onMenuClick} />'));
  assert.ok(view.includes('<MenuButton onOpen={cubeMenu.onMenuClick} />'));

  const hook = await readModule('components/ViewCubeContextMenu.tsx');
  assert.ok(hook.includes('const onMenuClick ='));
  assert.ok(hook.includes('return { onContextMenu, onKeyDown, onMenuClick, menu };'));
});

test('the menu button and highlight paint use component-scoped CSS and existing tokens only', async () => {
  const css = await readModule('components/viewcube.css');
  const start = css.indexOf('.viewcube__menu {');
  assert.ok(start >= 0, 'the menu button has a rule');
  const rule = css.slice(start, css.indexOf('}', start));
  for (const declaration of [
    'position: absolute', 'top: 2px', 'right: 2px', 'width: 20px', 'height: 20px',
    'background: transparent', 'pointer-events: auto', 'border-radius: 999px',
  ]) {
    assert.ok(rule.includes(declaration), `.viewcube__menu declares ${declaration}`);
  }
  assert.ok(css.includes('.viewcube__menu:hover'));
  assert.ok(css.includes('.viewcube__menu:focus-visible'));
  assert.ok(css.includes('.viewcube__menu:focus-visible { outline: 2px solid var(--focus)'));
  // The highlight colours are the same palette tokens the face hover uses, so
  // both themes follow the existing palette block.
  assert.ok(css.includes('--cube-face-hover:'));
  assert.ok(css.includes('--accent'));
});

test('the ViewCube sources carry no product name and no external resource', async () => {
  const files = [
    'components/ViewCube.tsx',
    'components/ViewCubeContextMenu.tsx',
    'components/viewcube.css',
    'cad/half-ratio.ts',
    'cad/viewcube-cube.ts',
  ];
  for (const name of files) {
    const source = await readModule(name);
    assert.equal(/AutoCAD/i.test(source), false, `${name}: no product name`);
    assert.equal(/\b(?:2026|2027)\b/.test(source), false, `${name}: no year tag`);
    assert.equal(/https?:\/\//.test(source), false, `${name}: no external URL`);
    assert.equal(/data:/.test(source), false, `${name}: no embedded data resource`);
    assert.equal(/<image\b|<img\b/i.test(source), false, `${name}: no image element`);
    assert.equal(/\bhref\b/i.test(source), false, `${name}: no link target`);
  }
  const css = await readModule('components/viewcube.css');
  assert.equal(/url\s*\(/.test(css), false, 'no url() asset in the ViewCube sheet');
  assert.equal(/content:\s*['"]/.test(css), false, 'no text content in the ViewCube sheet');
  const view = await readModule('components/ViewCube.tsx');
  assert.equal(/url\s*\(/.test(view), false, 'no url() asset in the component');
});
