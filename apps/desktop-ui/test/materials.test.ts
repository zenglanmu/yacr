// The Materials tray: the document read and the built-in palette.
//
// The document list comes from `cad_materials`; the palette is a frozen
// frontend constant. Both dispatch the ordinary `PAINT <name>` command, and a
// malformed row is dropped rather than guessed.

import assert from 'node:assert/strict';
import test from 'node:test';

import {
  BUILTIN_MATERIALS,
  MATERIALS_COMMAND,
  materialDeleteCommand,
  materialEditCommands,
  paintCommand,
  parseMaterialsAnswer,
} from '../src/domains/concept/materials.ts';
import {
  builtinMaterialCategories,
  builtinMaterialRows,
  materialSphereStyle,
} from '../src/cad/materials-browser.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 1, empty: false, rows: [], mixedKeys: [] },
};

test('the document read normalises name, colour, transparency and assignments', () => {
  const answer = parseMaterialsAnswer({
    materials: [
      { name: 'Red', color: [178, 34, 34], transparency: 0, texture: null, entities: [], faces: [] },
      { name: 'Glass', color: [170, 220, 240], transparency: 0.6 },
    ],
    total: 2,
    truncated: false,
  });
  assert.deepEqual(answer.materials, [
    { name: 'Red', color: '#b22222', transparency: 0, texture: null, entities: [], faces: [] },
    { name: 'Glass', color: '#aadcf0', transparency: 0.6, texture: null, entities: [], faces: [] },
  ]);
  assert.equal(answer.total, 2);
  assert.equal(MATERIALS_COMMAND, 'cad_materials');
});

test('malformed rows are dropped instead of fabricated', () => {
  const answer = parseMaterialsAnswer({
    materials: [
      { name: '', color: [1, 2, 3], transparency: 0 },
      { name: 'NoColor', transparency: 0 },
      { name: 'BadColor', color: [1, 2], transparency: 0 },
      { name: 'OutOfRange', color: [1, 2, 300], transparency: 0 },
      { name: 'BadAlpha', color: [1, 2, 3], transparency: 2 },
      { name: 'Red', color: [178, 34, 34], transparency: 0 },
      { name: 'Red', color: [1, 2, 3], transparency: 0 },
    ],
    total: 7,
    truncated: true,
  });
  assert.deepEqual(answer.materials, [
    { name: 'Red', color: '#b22222', transparency: 0, texture: null, entities: [], faces: [] },
  ]);
  assert.equal(answer.total, 7);
  assert.equal(answer.truncated, true);
});

test('a canonical texture is preserved and assignments keep rows rather than dropping them', () => {
  const key = '4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png';
  const answer = parseMaterialsAnswer({
    materials: [
      {
        name: 'Textured',
        color: [160, 110, 60],
        transparency: 0,
        texture: key,
        entities: [7],
        faces: [{ entity: 7, face: 'face-a' }],
      },
      {
        name: 'BadTexture',
        color: [1, 2, 3],
        transparency: 0,
        texture: 'not-a-key.png',
        entities: [7, -1, 2.5, 'x'],
        faces: [{ entity: 'x', face: 1 }, { entity: 8, face: 'face-b' }, { entity: 9 }],
      },
      {
        name: 'WrongShape',
        color: [1, 2, 3],
        transparency: 0,
        texture: '/tmp/4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png',
        entities: 'nope',
        faces: { entity: 1, face: 'face-a' },
      },
    ],
    total: 3,
    truncated: false,
  });
  assert.deepEqual(answer.materials, [
    {
      name: 'Textured',
      color: '#a06e3c',
      transparency: 0,
      texture: key,
      entities: [7],
      faces: [{ entity: 7, face: 'face-a' }],
    },
    {
      name: 'BadTexture',
      color: '#010203',
      transparency: 0,
      texture: null,
      entities: [7],
      faces: [{ entity: 8, face: 'face-b' }],
    },
    {
      name: 'WrongShape',
      color: '#010203',
      transparency: 0,
      texture: null,
      entities: [],
      faces: [],
    },
  ]);
});

test('both lists dispatch the same PAINT selector', () => {
  assert.equal(paintCommand('Red'), 'PAINT Red');
  assert.equal(paintCommand('Glass'), 'PAINT Glass');
  assert.ok(BUILTIN_MATERIALS.length >= 12);
  assert.equal(BUILTIN_MATERIALS[0].name, 'Red');
});

test('the built-in palette categories cover the frozen palette exactly, with no invented rows', () => {
  const rows = builtinMaterialRows();
  assert.equal(rows.length, BUILTIN_MATERIALS.length);
  for (const material of BUILTIN_MATERIALS) {
    assert.match(material.color, /^#[0-9a-f]{6}$/);
    const transparency = material.transparency ?? 0;
    assert.ok(transparency >= 0 && transparency <= 1, material.name);
  }
  assert.equal(new Set(rows.map(row => row.name)).size, rows.length, 'palette names are unique');

  const categories = builtinMaterialCategories(rows);
  assert.deepEqual(categories.map(category => category.id), ['opaque', 'transparent']);
  const covered = categories.flatMap(category => category.rows.map(row => row.name));
  assert.deepEqual(
    [...covered].sort(),
    BUILTIN_MATERIALS.map(material => material.name).sort(),
    'every real row is listed and nothing else is',
  );
  assert.equal(new Set(covered).size, covered.length, 'a row appears in exactly one category');
  for (const category of categories) {
    for (const row of category.rows) {
      if (category.id === 'opaque') assert.equal(row.transparency, 0, row.name);
      else assert.ok(row.transparency > 0, row.name);
    }
  }
});

test('the browser/editor sphere style is a CSS gradient of the real colour, never a bitmap', () => {
  for (const material of BUILTIN_MATERIALS) {
    const style = materialSphereStyle(material.color, material.transparency ?? 0);
    assert.match(style.backgroundImage, /^radial-gradient\(/);
    assert.doesNotMatch(style.backgroundImage, /url\(|data:image/i);
    assert.equal(style.opacity, 1 - (material.transparency ?? 0));
  }
});

test('the palette and material edits pass chrome admission as typed', () => {
  assert.deepEqual(admitCommandText(paintCommand('Red'), { status: LOADED }), {
    kind: 'admitted',
    command: 'PAINT Red',
    reasonKey: null,
  });
  // A name with a space is still one material name (the host parser takes the
  // rest of the line); the whole tail must stay as typed.
  assert.deepEqual(admitCommandText('PAINT Dark Wood', { status: LOADED }), {
    kind: 'admitted',
    command: 'PAINT Dark Wood',
    reasonKey: null,
  });
  const key = '4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png';
  for (const line of [
    'MATERIAL "Red" COLOR 10 20 30',
    'MATERIAL "Red" TRANSPARENCY 0.5',
    `MATERIAL "Red" TEXTURE ${key}`,
    'MATERIAL "Red" TEXTURE NONE',
    'MATERIAL "Red" RENAME "Dark Red"',
    'MATERIAL "Red" DELETE',
    'MATERIAL "Steel" NEW 10 20 30',
    'MATERIAL "Glass" NEW 10 20 30 0.5',
    'MATERIAL "Red" COPY "Dark Red"',
  ]) {
    const admission = admitCommandText(line, { status: LOADED });
    assert.equal(admission.kind, 'admitted', line);
    // The texture key is a drawing-owned lower-case entry: case preservation is
    // what makes the gate a pass-through rather than a mangler.
    assert.equal(admission.command, line, line);
  }
});

test('a document material delete uses the quoted MATERIAL grammar', () => {
  assert.equal(materialDeleteCommand('Red'), 'MATERIAL "Red" DELETE');
  assert.equal(materialDeleteCommand('  Dark Wood  '), 'MATERIAL "Dark Wood" DELETE');
  for (const name of ['', 'a"b', 'a\nb', null, 3]) {
    assert.equal(materialDeleteCommand(name), null, String(name));
  }
});

test('an edited material emits rename then value commands against the new name', () => {
  const current = { name: 'Red', color: '#b22222', transparency: 0, texture: null };
  assert.deepEqual(
    materialEditCommands(current, {
      name: '  Dark Red  ',
      color: '#0a141e',
      transparency: 0.5,
      texture: null,
    }),
    [
      'MATERIAL "Red" RENAME "Dark Red"',
      'MATERIAL "Dark Red" COLOR 10 20 30',
      'MATERIAL "Dark Red" TRANSPARENCY 0.5',
    ],
  );
  assert.deepEqual(
    materialEditCommands(current, current),
    [],
    'no fields changed means no commands',
  );
});

test('a texture edit emits TEXTURE or TEXTURE NONE against the new name', () => {
  const key = '4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png';
  const current = { name: 'Red', color: '#b22222', transparency: 0, texture: null };
  assert.deepEqual(
    materialEditCommands(current, { ...current, texture: key }),
    [`MATERIAL "Red" TEXTURE ${key}`],
  );
  assert.deepEqual(
    materialEditCommands({ ...current, texture: key }, { ...current, texture: null }),
    ['MATERIAL "Red" TEXTURE NONE'],
  );
  assert.deepEqual(
    materialEditCommands(current, {
      ...current,
      name: 'Wood',
      texture: '0f9e8d7c6b5a4938271605f4e3d2c1b0.jpg',
    }),
    ['MATERIAL "Red" RENAME "Wood"', 'MATERIAL "Wood" TEXTURE 0f9e8d7c6b5a4938271605f4e3d2c1b0.jpg'],
  );
});

test('an edited material rejects unsafe names, colours, transparency and texture keys', () => {
  const current = { name: 'Red', color: '#b22222', transparency: 0, texture: null };
  assert.equal(materialEditCommands(current, { ...current, name: 'a"b' }), null);
  assert.equal(materialEditCommands(current, { ...current, name: '  ' }), null);
  assert.equal(materialEditCommands(current, { ...current, color: '#12345' }), null);
  assert.equal(materialEditCommands(current, { ...current, transparency: 2 }), null);
  assert.equal(materialEditCommands(current, { ...current, transparency: Number.NaN }), null);
  for (const texture of [
    'not-a-key.png',
    '/tmp/4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png',
    '4C2F2E0A5F3D9B7C1E8A6D4B2C0F9E71.png',
    '4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.jpeg',
  ]) {
    assert.equal(materialEditCommands(current, { ...current, texture }), null, texture);
  }
});

test('the Materials panel dispatches palette, edits, delete and the report', async () => {
  const source = await readModule('domains/concept/MaterialsPanel.tsx');
  // Every swatch paints a name through the builder; edits and deletes use theirs.
  assert.match(source, /paintCommand\(entry\.name\)/);
  assert.match(source, /paintCommand\(selectedEntry\.name\)/);
  assert.match(source, /materialEditCommands\(material, editDraft\)/);
  assert.match(source, /materialDeleteCommand\(material\.name\)/);
  assert.match(source, /shell\.runCommand\('MATERIALS'\)/);
  // The document palette asks the shared gates.
  assert.match(source, /shell\.canCommand\('PAINT'\)/);
  assert.match(source, /shell\.canCommand\('MATERIAL'\)/);
  assert.match(source, /shell\.canCommand\('MATERIALS'\)/);
  // The document rows come from the host read, never a local copy.
  assert.match(source, /readMaterials\(invoke\)/);
});

test('every materialEditCommands output passes chrome admission verbatim', () => {
  const current = { name: 'Red', color: '#b22222', transparency: 0, texture: null };
  const texture = '4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png';
  // A canonical lower-case key whose digits/letters look mixed-case but are
  // what the document table actually names.
  const mixedLooking = 'a1b2c3d4e5f60718293a4b5c6d7e8f90.png';
  const batches = [
    // rename + colour + transparency, emitted against the new name.
    materialEditCommands(current, { ...current, name: 'Dark Red', color: '#0a141e', transparency: 0.5 }),
    materialEditCommands(current, { ...current, texture }),
    materialEditCommands({ ...current, texture }, { ...current, texture: null }),
    materialEditCommands(current, { ...current, texture: mixedLooking }),
  ];
  for (const commands of batches) {
    assert.ok(commands !== null && commands.length > 0);
    for (const line of commands) {
      assert.deepEqual(admitCommandText(line, { status: LOADED }), {
        kind: 'admitted',
        command: line,
        reasonKey: null,
      });
    }
  }
  // The mixed batch stays the exact rename-then-value order.
  assert.deepEqual(batches[0], [
    'MATERIAL "Red" RENAME "Dark Red"',
    'MATERIAL "Dark Red" COLOR 10 20 30',
    'MATERIAL "Dark Red" TRANSPARENCY 0.5',
  ]);
});
