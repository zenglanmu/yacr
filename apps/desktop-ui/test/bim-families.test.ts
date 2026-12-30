// Imported BIM families: the `bimFamilies` status projection, the stair-style
// selection helper over `cad_bim_query` + `cad_select_entities`, the pure tray
// model and the tray/body/parser registration contracts.
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { bimFamiliesOf } from '../src/cad/cad-status-shape.ts';
import {
  FAMILY_NO_INSTANCES,
  FAMILY_QUERY_LIMIT,
  FAMILY_QUERY_MAX_PAGES,
  FAMILY_SELECTION_TRUNCATED,
  selectBimFamilyType,
} from '../src/bim/family-select.ts';
import {
  FAMILY_PARAMETER_LIMIT,
  familySelectErrorText,
  familyViews,
} from '../src/domains/bim/family-model.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { readModule } from './helpers.ts';

const base = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const goodFamily = () => ({
  name: 'Door Family',
  category: 'Doors',
  source: 'rvt',
  types: [
    {
      id: 'type-1',
      name: '900 mm',
      category: 'Doors',
      class: 'FamilySymbol',
      source: 'rvt',
      instanceCount: 3,
      parameterCount: 2,
      parameters: [
        { group: 'Dimensions', name: 'Width', value: '900' },
        { group: 'Identity', name: 'Type', value: '900 mm' },
      ],
    },
  ],
});

function row(entityId, entityIds) {
  return {
    object: { kind: 'entity', entityId },
    entityIds,
    category: null,
    name: null,
    levelName: null,
    typeName: null,
    materialName: null,
    source: null,
    evidence: null,
    propertySummary: [],
  };
}

function answer({ total, rows, offset = 0 }) {
  return {
    databaseId: 1,
    revision: 1,
    total,
    offset,
    limit: FAMILY_QUERY_LIMIT,
    stale: false,
    rows,
    summary: { total, byCategory: [], byLevel: [], byType: [], byMaterial: [] },
  };
}

test('bimFamiliesOf treats an older host omission as empty', () => {
  assert.deepEqual(bimFamiliesOf(null), []);
  assert.deepEqual(bimFamiliesOf({}), []);
  const families = [goodFamily()];
  assert.deepEqual(bimFamiliesOf({ bimFamilies: families }), families);
});

test('the status parser validates bimFamilies strictly', () => {
  const status = overrides => ({ ...base, ...overrides });
  const good = status({ bimFamilies: [goodFamily()] });
  assert.equal(parseCadStatus(good), good);
  assert.equal(parseCadStatus(status()).bimFamilies, undefined);

  const badFamily = overrides => ({
    ...goodFamily(),
    ...overrides,
  });
  const badType = overrides => ({
    ...goodFamily(),
    types: [{ ...goodFamily().types[0], ...overrides }],
  });
  const bad = [
    { bimFamilies: {} },
    { bimFamilies: [badFamily({ name: '' })] },
    { bimFamilies: [badFamily({ name: '   ' })] },
    { bimFamilies: [badFamily({ category: 3 })] },
    { bimFamilies: [badFamily({ source: '' })] },
    { bimFamilies: [badFamily({ types: {} })] },
    { bimFamilies: [badType({ id: '' })] },
    { bimFamilies: [badType({ name: '' })] },
    { bimFamilies: [badType({ category: 1 })] },
    { bimFamilies: [badType({ class: 1 })] },
    { bimFamilies: [badType({ source: '  ' })] },
    { bimFamilies: [badType({ instanceCount: -1 })] },
    { bimFamilies: [badType({ parameterCount: 1.5 })] },
    { bimFamilies: [badType({ parameters: {} })] },
    { bimFamilies: [badType({ parameters: [{ group: 'G', name: 'N', value: 4 }] })] },
  ];
  for (const block of bad) {
    assert.throws(() => parseCadStatus(status(block)), /CAD_STATUS_INVALID/, JSON.stringify(block));
  }
  // Null category/class are real wire values, not malformed ones.
  const nullable = status({
    bimFamilies: [badType({ category: null, class: null })],
  });
  assert.equal(parseCadStatus(nullable), nullable);
});

test('selectBimFamilyType paginates, dedups entity ids and sends one selection', async () => {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    if (command === 'cad_bim_query') {
      if (args.offset === 0) {
        assert.deepEqual(args.filter.types, ['type-1']);
        assert.equal(args.limit, FAMILY_QUERY_LIMIT);
        return answer({ total: 3, rows: [row(1, [10]), row(2, [20])], offset: 0 });
      }
      assert.equal(args.offset, 2);
      return answer({ total: 3, rows: [row(3, [20, 30])], offset: 2 });
    }
    assert.equal(command, 'cad_select_entities');
    assert.deepEqual(args, { entityIds: [10, 20, 30] });
    return { accepted: true };
  };
  assert.deepEqual(await selectBimFamilyType(invoke, ' type-1 '), { kind: 'ok', count: 3 });
  assert.equal(calls.length, 3);
});

test('selectBimFamilyType returns the query and selection refusals verbatim', async () => {
  const unsupported = async () => {
    throw Error('unsupported-runtime: bimQuery');
  };
  assert.deepEqual(await selectBimFamilyType(unsupported, 'type-1'), {
    kind: 'error',
    reason: 'unsupported-runtime: bimQuery',
  });

  const refusal = async (command) => {
    if (command === 'cad_bim_query') return answer({ total: 1, rows: [row(1, [5])] });
    return { accepted: false, error: 'selection.refused' };
  };
  assert.deepEqual(await selectBimFamilyType(refusal, 'type-1'), {
    kind: 'error',
    reason: 'selection.refused',
  });

  const broken = async () => ({ nope: true });
  assert.deepEqual(await selectBimFamilyType(broken, 'type-1'), {
    kind: 'error',
    reason: 'bim.invalid_payload',
  });
});

test('selectBimFamilyType refuses empty types and over-cap results without selecting', async () => {
  let selected = false;
  const invoke = async (command) => {
    if (command === 'cad_select_entities') selected = true;
    return answer({ total: 0, rows: [] });
  };
  assert.deepEqual(await selectBimFamilyType(invoke, 'type-1'), {
    kind: 'error',
    reason: FAMILY_NO_INSTANCES,
  });
  assert.deepEqual(await selectBimFamilyType(invoke, '   '), {
    kind: 'error',
    reason: FAMILY_NO_INSTANCES,
  });
  assert.equal(selected, false);

  let pages = 0;
  const huge = async (command) => {
    if (command === 'cad_select_entities') selected = true;
    pages += 1;
    return answer({ total: 50, rows: [row(pages, [pages])], offset: pages - 1 });
  };
  assert.deepEqual(await selectBimFamilyType(huge, 'type-1'), {
    kind: 'error',
    reason: FAMILY_SELECTION_TRUNCATED,
  });
  assert.equal(pages, FAMILY_QUERY_MAX_PAGES);
  assert.equal(selected, false);
});

test('familyViews sorts families and types and caps parameter rows at 40', () => {
  const params = Array.from({ length: 45 }, (_, index) => ({
    group: 'G',
    name: `P${index}`,
    value: String(index),
  }));
  const families = [
    {
      name: 'Zeta',
      category: null,
      source: 'ifc',
      types: [],
    },
    {
      name: 'Alpha',
      category: 'Doors',
      source: 'rvt',
      types: [
        {
          id: 't2',
          name: 'B type',
          category: null,
          class: null,
          source: 'rvt',
          instanceCount: 0,
          parameterCount: 45,
          parameters: params,
        },
        {
          id: 't1',
          name: 'A type',
          category: null,
          class: null,
          source: 'rvt',
          instanceCount: 2,
          parameterCount: 200,
          parameters: params.slice(0, 128),
        },
      ],
    },
  ];
  const views = familyViews(families);
  assert.deepEqual(views.map(view => view.name), ['Alpha', 'Zeta']);
  assert.deepEqual(views[0].types.map(type => type.name), ['A type', 'B type']);
  assert.equal(views[0].types[0].shownParameters.length, FAMILY_PARAMETER_LIMIT);
  assert.equal(views[0].types[0].moreParameters, 160);
  assert.equal(views[0].types[1].shownParameters.length, FAMILY_PARAMETER_LIMIT);
  assert.equal(views[0].types[1].moreParameters, 5);
  assert.deepEqual(familyViews(null), []);
});

test('familySelectErrorText keeps host refusals verbatim and maps the local empty reason', () => {
  const t = (key, params) => {
    if (key === 'bim.families.select_failed') return `failed: ${params.reason}`;
    return key;
  };
  assert.equal(familySelectErrorText(t, 'bim.family.no_instances'), 'bim.families.no_instances');
  assert.equal(
    familySelectErrorText(t, 'unsupported-runtime: bimQuery'),
    'failed: unsupported-runtime: bimQuery',
  );
});

test('the Families panel is a real tray panel with a mounted body', async () => {
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.families');
  assert.ok(panel, 'the tray declares the Families panel');
  assert.equal(panel.kind, 'bimFamilies');
  assert.equal(panel.titleKey, 'bim.panel.families');
  assert.equal(panel.pendingKey, undefined);
  const ids = BIM_TRAY.map(entry => entry.id);
  assert.ok(ids.indexOf('bim.levels') < ids.indexOf('bim.families'));
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /case 'bimFamilies': return <BimFamiliesBody \/>;/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.ok(registry.includes("'bimFamilies'"));
  const source = await readModule('domains/bim/BimFamilies.tsx');
  assert.match(source, /bimFamiliesOf\(shell\.status\)/);
  assert.match(source, /selectBimFamilyType\(invoke, typeId\)/);
  assert.match(source, /type\.instanceCount === 0/);
  assert.match(source, /bim\.families\.more_parameters/);
  // The panel also carries the family type parameter edit section; a type name
  // is the pick button that fills it.
  assert.match(source, /className="bim-families__edit"/);
  assert.match(source, /familyTypeEditCommand\(/);
  assert.match(source, /shell\.runCommand\(editCommand\)/);
  assert.match(source, /className="bim-families__type-name bim-families__pick"/);
});

test('the Properties Type Selector reads bim_type and points to the Families panel', async () => {
  const source = await readModule('domains/bim/BimDock.tsx');
  assert.ok(source.includes("row.key === 'bim_type'"));
  assert.match(source, /selectBimFamilyType\(invoke, node\.bimTypeId\)/);
  assert.ok(source.includes("node.action === 'bimFamilyType'"));
});
