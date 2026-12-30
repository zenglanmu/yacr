// Application-domain command ownership: the frontend admission table and the
// wiring that makes the command line, suggestions, ribbon and the one IPC lane
// agree on it.
//
// The host vocabulary stays global; this suite pins the chrome rule the user
// asked for: in the drafting profile only the shared/AutoCAD base runs, while
// BIM/concept/mechanical add their own commands and keep the base.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  DOMAIN_COMMANDS,
  commandAllowedInDomain,
  commandOwnerDomains,
} from '../src/commands/command-domains.ts';
import {
  admitCommandText,
  filterCommandSuggestions,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import { setCommandAliases } from '../src/commands/command-aliases.ts';

const DOC = {
  documentLabel: 'untitled',
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: null,
};

const SELECTED_DOC = {
  ...DOC,
  selection: { count: 1, empty: false, rows: [], mixedKeys: [] },
};

test('the domain tables name the reference-profile additions, and DATUMPLANE overlaps', () => {
  // Drafting keeps the shared base: LINE is not owned by any profile.
  assert.deepEqual(commandOwnerDomains('LINE'), []);
  assert.equal(commandAllowedInDomain('LINE', 'cad2d'), true);
  assert.equal(commandAllowedInDomain('LINE', 'bim'), true);
  assert.equal(commandAllowedInDomain('LINE', 'mechanical'), true);
  // BIM building commands are BIM-only.
  assert.deepEqual(commandOwnerDomains('WALL'), ['bim']);
  assert.equal(commandAllowedInDomain('WALL', 'cad2d'), false);
  assert.equal(commandAllowedInDomain('wall', 'bim'), true, 'case-insensitive');
  assert.equal(commandAllowedInDomain('WALL', 'mechanical'), false);
  // Mechanical and concept additions.
  assert.deepEqual(commandOwnerDomains('MAKEDRAWING'), ['mechanical']);
  assert.equal(commandAllowedInDomain('MAKEDRAWING', 'cad2d'), false);
  assert.equal(commandAllowedInDomain('MAKEDRAWING', 'mechanical'), true);
  // The shared drawing sheet/title commands are base: mechanical's Drawing tab
  // and the BIM dock render the same panels, so all four profiles admit them.
  for (const command of ['NEWSHEET', 'SHEETFORMAT', 'DRAWTITLE', 'DRAWDIM']) {
    assert.deepEqual(commandOwnerDomains(command), [], `${command} is shared base`);
    assert.deepEqual(commandOwnerDomains(command.toLowerCase()), [], `${command} case-insensitive`);
    for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
      assert.equal(commandAllowedInDomain(command, domain), true, `${command} in ${domain}`);
    }
  }
  assert.deepEqual(commandOwnerDomains('FOLLOWME'), ['concept']);
  assert.equal(commandAllowedInDomain('FOLLOWME', 'cad2d'), false);
  assert.equal(commandAllowedInDomain('FOLLOWME', 'concept'), true);
  // PAINT is shared base: the concept and BIM Materials panels both dispatch
  // `PAINT <name>` for the current selection.
  assert.deepEqual(commandOwnerDomains('PAINT'), []);
  for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
    assert.equal(commandAllowedInDomain('PAINT', domain), true, `PAINT in ${domain}`);
  }
  // A real overlap: both reference profiles expose reference planes.
  assert.deepEqual(commandOwnerDomains('DATUMPLANE'), ['bim', 'mechanical']);
  assert.equal(commandAllowedInDomain('DATUMPLANE', 'cad2d'), false);
  assert.equal(commandAllowedInDomain('DATUMPLANE', 'concept'), false);
  assert.equal(commandAllowedInDomain('DATUMPLANE', 'bim'), true);
  assert.equal(commandAllowedInDomain('DATUMPLANE', 'mechanical'), true);
  // A second real overlap: replacing a selected component with a named block
  // definition is shared by the concept Components panel and the mechanical
  // Replace Component panel.
  assert.deepEqual(commandOwnerDomains('REPLACECOMPONENT'), ['concept', 'mechanical']);
  assert.equal(commandAllowedInDomain('REPLACECOMPONENT', 'cad2d'), false);
  assert.equal(commandAllowedInDomain('REPLACECOMPONENT', 'bim'), false);
  assert.equal(commandAllowedInDomain('REPLACECOMPONENT', 'concept'), true);
  assert.equal(commandAllowedInDomain('REPLACECOMPONENT', 'mechanical'), true);
  // The mechanical DisplayManager's Scenes page reuses the concept scene panel
  // and its real SCENE commands; both profiles admit them, the others refuse.
  assert.deepEqual(commandOwnerDomains('SCENE'), ['concept', 'mechanical']);
  assert.equal(commandAllowedInDomain('SCENE', 'concept'), true);
  assert.equal(commandAllowedInDomain('SCENE', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('SCENE', 'cad2d'), false);
  assert.equal(commandAllowedInDomain('SCENE', 'bim'), false);
  // The mechanical DisplayManager's Shadows/Fog pages reuse the concept
  // display bodies and their real commands; concept keeps its ownership.
  for (const command of ['SHADOWS', 'FOG']) {
    assert.deepEqual(commandOwnerDomains(command), ['concept', 'mechanical'], command);
    assert.equal(commandAllowedInDomain(command, 'concept'), true, command);
    assert.equal(commandAllowedInDomain(command, 'mechanical'), true, command);
    assert.equal(commandAllowedInDomain(command, 'cad2d'), false, `${command} must not run in cad2d`);
    assert.equal(commandAllowedInDomain(command, 'bim'), false, `${command} must not run in bim`);
  }
  assert.deepEqual(commandOwnerDomains('SHADOWS ON'), ['concept', 'mechanical']);
  assert.deepEqual(commandOwnerDomains('SHADOWS CAST ON'), ['concept', 'mechanical']);
  assert.deepEqual(commandOwnerDomains('FOG RANGE 100 1000'), ['concept', 'mechanical']);
  assert.deepEqual(commandOwnerDomains('FOG COLOR 200 210 220'), ['concept', 'mechanical']);
  // BIM's walkthrough and the concept Walk tool are the same selector.
  assert.deepEqual(commandOwnerDomains('WALK'), ['bim', 'concept']);
  // Multi-word forms resolve by their base name; a shared base stays shared.
  assert.deepEqual(commandOwnerDomains('MATE COINCIDENT'), ['mechanical']);
  assert.deepEqual(commandOwnerDomains('DRAWVIEW FRONT'), ['mechanical']);
  assert.deepEqual(commandOwnerDomains('CAMERA'), []);
  assert.deepEqual(commandOwnerDomains('CAMERA TWO-POINT'), ['concept']);
  // Every owned table is frozen data, not a per-call rebuild.
  assert.ok(Object.isFrozen(DOMAIN_COMMANDS));
});

test('the BIM expansion selectors are BIM-owned while AREA/SPACE stay shared', () => {
  const bim = [
    'CEILING', 'STAIR', 'RAMP', 'FOOTING', 'DUCT', 'CABLETRAY', 'PIPE', 'CONDUIT',
    'BIMAREA', 'BIMSPACE',
    'RAILING', 'TRUSS', 'WALLFOUNDATION', 'PILEFOUNDATION', 'REBAR', 'REBARSET',
    'MECHANICALEQUIPMENT', 'PLUMBINGFIXTURE', 'ELECTRICALEQUIPMENT', 'LIGHTINGFIXTURE',
    'DUCTFITTING', 'PIPEFITTING', 'TAG', 'SYMBOL',
    'CALLOUT', 'DUPLICATEVIEW', 'TOPOSURFACE', 'BUILDINGPAD', 'BIMZONE',
    'HVACZONE', 'MASSINSITU', 'MATERIALTAG', 'COLORFILLLEGEND',
  ];
  for (const command of bim) {
    assert.deepEqual(commandOwnerDomains(command), ['bim'], command);
    assert.equal(commandAllowedInDomain(command, 'bim'), true, command);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      assert.equal(commandAllowedInDomain(command, other), false, `${command} must not run in ${other}`);
    }
  }
  // The AutoCAD measurement/switch selectors keep their shared base meaning.
  for (const shared of ['AREA', 'SPACE']) {
    assert.deepEqual(commandOwnerDomains(shared), [], shared);
    for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
      assert.equal(commandAllowedInDomain(shared, domain), true, `${shared} in ${domain}`);
    }
  }
});

test('OPENING is a BIM-only hosted-opening command', () => {
  assert.deepEqual(commandOwnerDomains('OPENING'), ['bim']);
  assert.equal(commandAllowedInDomain('OPENING', 'bim'), true);
  for (const other of ['cad2d', 'concept', 'mechanical']) {
    assert.equal(commandAllowedInDomain('OPENING', other), false, `OPENING must not run in ${other}`);
  }
});

test('the mechanical BOM row edits, THICKEN and table CSV exports are mechanical-only', () => {
  const mechanicalOnly = [
    'BOMINSERT', 'BOMCOPY', 'BOMMOVEUP', 'BOMMOVEDOWN', 'BOMSORT', 'BOMCLEAR', 'BOMRENUMBER',
    'THICKEN', 'MATLISTEXPORT', 'SHEETLISTEXPORT', 'REVISIONTABLEEXPORT',
  ];
  for (const command of mechanicalOnly) {
    assert.ok(DOMAIN_COMMANDS.mechanical.has(command), command);
    assert.deepEqual(commandOwnerDomains(command), ['mechanical'], command);
    assert.equal(commandAllowedInDomain(command, 'mechanical'), true, command);
    assert.equal(commandAllowedInDomain(command.toLowerCase(), 'mechanical'), true, `${command} case-insensitive`);
    for (const other of ['cad2d', 'bim', 'concept']) {
      assert.equal(commandAllowedInDomain(command, other), false, `${command} must not run in ${other}`);
    }
    assert.equal(commandAllowedInDomain(command, null), true, `${command} without a domain`);
    assert.equal(commandAllowedInDomain(command, undefined), true, `${command} with an undefined domain`);
  }
  // Selector forms resolve by their base name to the same mechanical owner.
  for (const line of [
    'BOMINSERT PART_A 3', 'BOMCOPY 2', 'BOMMOVEUP 1', 'BOMMOVEDOWN 2', 'BOMSORT QTY',
    'THICKEN 10', 'MATLISTEXPORT out.csv', 'SHEETLISTEXPORT out.csv', 'REVISIONTABLEEXPORT out.csv',
  ]) {
    assert.deepEqual(commandOwnerDomains(line), ['mechanical'], line);
  }
});

test('every concept-owned selector is concept-only (WALK, REPLACECOMPONENT, SCENE, SHADOWS and FOG are the overlaps)', () => {  // The table itself is the list; iterating it means a newly appended concept
  // command cannot ship without the domain gate noticing. `WALK` (BIM's
  // walkthrough and SketchUp's Walk are the same selector) and
  // `REPLACECOMPONENT`, `SCENE`, `SHADOWS` and `FOG` (shared with mechanical)
  // are the documented overlaps, so they are the only rows allowed to resolve
  // into another profile.
  const overlaps = new Set(['WALK', 'REPLACECOMPONENT', 'SCENE', 'SHADOWS', 'FOG']);
  const concept = DOMAIN_COMMANDS.concept;
  assert.ok(concept.size >= 20, `the concept table lost rows: ${concept.size}`);
  for (const command of concept) {
    assert.ok(commandOwnerDomains(command).includes('concept'), command);
    assert.equal(commandAllowedInDomain(command, 'concept'), true, command);
    assert.equal(commandAllowedInDomain(command, 'cad2d'), false, `${command} must not run in cad2d`);
    if (!overlaps.has(command)) {
      assert.equal(commandAllowedInDomain(command, 'bim'), false, `${command} must not run in bim`);
      assert.equal(commandAllowedInDomain(command, 'mechanical'), false, `${command} must not run in mechanical`);
      assert.deepEqual(commandOwnerDomains(command), ['concept'], command);
    }
  }
  assert.deepEqual(commandOwnerDomains('WALK'), ['bim', 'concept']);
  assert.deepEqual(commandOwnerDomains('REPLACECOMPONENT'), ['concept', 'mechanical']);
  assert.equal(commandAllowedInDomain('REPLACECOMPONENT', 'bim'), false);
  assert.equal(commandAllowedInDomain('REPLACECOMPONENT', 'mechanical'), true);
  assert.deepEqual(commandOwnerDomains('SCENE'), ['concept', 'mechanical']);
  assert.equal(commandAllowedInDomain('SCENE', 'concept'), true);
  assert.equal(commandAllowedInDomain('SCENE', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('SCENE', 'bim'), false);
  assert.equal(commandAllowedInDomain('SCENE', 'cad2d'), false);
  for (const command of ['SHADOWS', 'FOG']) {
    assert.deepEqual(commandOwnerDomains(command), ['concept', 'mechanical'], command);
    assert.equal(commandAllowedInDomain(command, 'concept'), true, command);
    assert.equal(commandAllowedInDomain(command, 'mechanical'), true, command);
    assert.equal(commandAllowedInDomain(command, 'bim'), false, command);
    assert.equal(commandAllowedInDomain(command, 'cad2d'), false, command);
  }
  // The multi-word concept selectors keep their exact key rather than being
  // split into a shared base (`CAMERA` stays shared; only `CAMERA TWO-POINT`
  // is concept-owned).
  for (const command of ['CAMERA TWO-POINT', 'CAMERA WALK', 'DIST GUIDE', 'PROTRACTOR GUIDE']) {
    assert.deepEqual(commandOwnerDomains(command), ['concept'], command);
  }
  assert.deepEqual(commandOwnerDomains('CAMERA'), []);
  assert.deepEqual(commandOwnerDomains('DIST'), []);
  assert.deepEqual(commandOwnerDomains('PROTRACTOR'), ['concept']);
});

test('an alias inherits its target domain', () => {
  setCommandAliases([{ alias: 'ZZWALL', command: 'WALL' }]);
  assert.deepEqual(commandOwnerDomains('ZZWALL'), ['bim']);
  assert.equal(commandAllowedInDomain('ZZWALL', 'cad2d'), false);
  assert.equal(commandAllowedInDomain('ZZWALL', 'bim'), true);
  setCommandAliases([]);
});

test('admission refuses another domain command and keeps the shared base', () => {
  setCommandCatalog([
    'LINE', 'WALL', 'MAKEDRAWING', 'FOLLOWME', 'DATUMPLANE', 'REPLACECOMPONENT',
    'SHADOWS', 'FOG', 'NEWSHEET', 'SHEETFORMAT', 'DRAWTITLE', 'DRAWDIM', 'PAINT',
  ]);
  assert.deepEqual(admitCommandText('LINE', { status: DOC, domain: 'cad2d' }), {
    kind: 'admitted', command: 'LINE', reasonKey: null,
  });
  assert.deepEqual(admitCommandText('WALL', { status: DOC, domain: 'cad2d' }), {
    kind: 'unsupported', command: 'WALL', reasonKey: 'command.domain',
  });
  assert.equal(admitCommandText('WALL', { status: DOC, domain: 'bim' }).kind, 'admitted');
  assert.equal(admitCommandText('MAKEDRAWING', { status: DOC, domain: 'mechanical' }).kind, 'admitted');
  assert.equal(admitCommandText('MAKEDRAWING', { status: DOC, domain: 'cad2d' }).reasonKey, 'command.domain');
  // The shared sheet/title commands are admitted from every profile, including
  // BIM's command line (the panels and their host lines are shared).
  for (const line of ['NEWSHEET A3', 'SHEETFORMAT A3 ALL', 'DRAWTITLE TITLE MAIN', 'DRAWDIM 0 0 10 0']) {
    for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
      assert.deepEqual(
        admitCommandText(line, { status: DOC, domain }),
        { kind: 'admitted', command: line, reasonKey: null },
        `${line} in ${domain}`,
      );
    }
  }
  assert.equal(admitCommandText('DATUMPLANE', { status: DOC, domain: 'bim' }).kind, 'admitted');
  assert.equal(admitCommandText('DATUMPLANE', { status: DOC, domain: 'mechanical' }).kind, 'admitted');
  assert.equal(admitCommandText('DATUMPLANE', { status: DOC, domain: 'concept' }).reasonKey, 'command.domain');
  assert.equal(admitCommandText('REPLACECOMPONENT Widget', { status: DOC, domain: 'concept' }).kind, 'admitted');
  assert.equal(admitCommandText('REPLACECOMPONENT Widget', { status: DOC, domain: 'mechanical' }).kind, 'admitted');
  assert.equal(admitCommandText('REPLACECOMPONENT Widget', { status: DOC, domain: 'cad2d' }).reasonKey, 'command.domain');
  assert.equal(admitCommandText('REPLACECOMPONENT Widget', { status: DOC, domain: 'bim' }).reasonKey, 'command.domain');
  // The mechanical DisplayManager's Shadows/Fog pages dispatch the same real
  // commands the concept panels do; both profiles admit them, others refuse.
  for (const line of ['SHADOWS ON', 'FOG ON']) {
    assert.equal(admitCommandText(line, { status: DOC, domain: 'concept' }).kind, 'admitted', line);
    assert.equal(admitCommandText(line, { status: DOC, domain: 'mechanical' }).kind, 'admitted', line);
    assert.equal(admitCommandText(line, { status: DOC, domain: 'cad2d' }).reasonKey, 'command.domain', line);
    assert.equal(admitCommandText(line, { status: DOC, domain: 'bim' }).reasonKey, 'command.domain', line);
  }
  // PAINT is admitted from every profile now that the BIM Materials panel
  // dispatches it too; without a single selection it stays selection-gated,
  // never domain-refused.
  for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
    assert.deepEqual(
      admitCommandText('PAINT Red', { status: SELECTED_DOC, domain }),
      { kind: 'admitted', command: 'PAINT Red', reasonKey: null },
      `PAINT Red in ${domain}`,
    );
  }
  for (const domain of ['bim', 'concept']) {
    assert.equal(
      admitCommandText('PAINT', { status: DOC, domain }).reasonKey,
      'draw.kind.paint.hint',
      `PAINT selection gate in ${domain}`,
    );
  }
  // No domain keeps the historical host-only admission (the pure helper path).
  assert.equal(admitCommandText('WALL', { status: DOC }).kind, 'admitted');
});

test('suggestions mark a cross-domain row with the domain reason', () => {
  setCommandCatalog(['LINE', 'WALL', 'ZZ']);
  const cad = filterCommandSuggestions('WALL', { domain: 'cad2d' }).find(row => row.id === 'WALL');
  assert.ok(cad);
  assert.equal(cad.supported, false);
  assert.equal(cad.reasonKey, 'command.domain');
  const bim = filterCommandSuggestions('WALL', { domain: 'bim' }).find(row => row.id === 'WALL');
  assert.ok(bim);
  assert.equal(bim.supported, true);
  assert.equal(bim.reasonKey, undefined);
  // Aliases follow their target, not the alias spelling.
  const aliasCad = filterCommandSuggestions('ZZ', {
    domain: 'cad2d',
    aliases: [{ alias: 'ZZ', target: 'WALL' }],
  }).find(row => row.id === 'ZZ');
  assert.ok(aliasCad);
  assert.equal(aliasCad.supported, false);
  assert.equal(aliasCad.reasonKey, 'command.domain');
});

test('the one funnel and the command line both read the rendered domain', async () => {
  const funnel = await readModule('shell/use-command-funnel.ts');
  const line = await readModule('commands/use-command-line.ts');
  const queue = await readModule('cad/cad-command.ts');
  assert.ok(funnel.includes('useRenderedDomain(status)'));
  assert.ok(funnel.includes('queueCadCommand(invoke, text, status, false,'));
  assert.ok(funnel.includes('domain,'));
  assert.ok(funnel.includes('admitCommandText(id, { status, pending, domain })'));
  assert.ok(line.includes('useRenderedDomain(shell.status)'));
  assert.ok(line.includes('domain,'));
  assert.ok(queue.includes('domain: DomainId | null = null'));
  assert.ok(queue.includes('{ status, pending, domain }'));
});
