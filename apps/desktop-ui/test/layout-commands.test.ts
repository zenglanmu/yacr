import test from 'node:test';
import assert from 'node:assert/strict';
import {
  ARGUMENT_COMMANDS,
  DOCUMENT_SCOPED_COMMANDS,
} from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { isSupportedCommand, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readCatalog } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

test('the layout/viewport batch is catalogued, admitted and document-scoped', () => {
  for (const id of [
    'LAYOUT', 'LAYOUTMERGE', 'LAYOUTWIZARD', 'VPORTS', 'VPMAX', 'VPMIN', 'VPCLIP',
    'VPSCALE', 'LAYVPI',
  ]) {
    assert.equal(isSupportedCommand(id), true, id);
    assert.equal(COMMAND_CATALOG.some(command => command.id === id), true, id);
    assert.equal(DOCUMENT_SCOPED_COMMANDS.includes(id), true, id);
  }
  assert.equal(isSupportedCommand('-VPORTS'), true, 'the alias is admitted');
});

test('the typed layout/viewport grammars mirror the host boundary', () => {
  const layout = ARGUMENT_COMMANDS.LAYOUT.parse;
  assert.equal(layout('LIST'), true);
  assert.equal(layout('NEW Sheet One'), true);
  assert.equal(layout('RENAME Old New'), true);
  assert.equal(layout('RENAME Old'), false);
  assert.equal(layout('BOGUS'), false);

  assert.equal(ARGUMENT_COMMANDS.LAYOUTMERGE.parse('One Two'), true);
  assert.equal(ARGUMENT_COMMANDS.LAYOUTMERGE.parse('One'), false);
  assert.equal(ARGUMENT_COMMANDS.LAYOUTWIZARD.parse('Sheet3'), true);
  assert.equal(ARGUMENT_COMMANDS.LAYOUTWIZARD.parse('Sheet3 A4 210 297'), true);
  assert.equal(ARGUMENT_COMMANDS.LAYOUTWIZARD.parse('Sheet3 A4 0 297'), false);

  const pagesetup = ARGUMENT_COMMANDS.PAGESETUP.parse;
  assert.equal(pagesetup('SheetOne A4 210 297'), true);
  assert.equal(pagesetup('SheetOne A4 210 297 1:2'), true);
  assert.equal(pagesetup('SheetOne A4 210 297 1:2 90'), true);
  assert.equal(pagesetup('SheetOne A4 210 297 270'), true);
  assert.equal(pagesetup('SheetOne A4 0 297'), false);
  assert.equal(pagesetup('SheetOne A4 210 297 1:0'), false);
  assert.equal(pagesetup('SheetOne A4 210 297 45'), false);
  assert.equal(pagesetup('SheetOne A4 210'), false);
  // Both names may be double-quoted when they contain spaces (a printed paper
  // name such as `ISO A4 (210.00 x 297.00 MM)` is a real stored value).
  assert.equal(pagesetup('"Sheet One" A4 210 297'), true);
  assert.equal(pagesetup('SheetOne "ISO A4" 210 297 1:2 90'), true);
  assert.equal(pagesetup('"Sheet One" "ISO A4" 210 297 1:2 90'), true);
  assert.equal(pagesetup('"Sheet One A4 210 297'), false, 'an unclosed quote is refused');
  assert.equal(pagesetup('SheetOne "ISO A4 210 297'), false, 'an unclosed quote is refused');
  assert.equal(pagesetup('"" A4 210 297'), false, 'an empty quoted name is refused');
  assert.equal(ARGUMENT_COMMANDS['-PAGESETUP'].parse('SheetOne A4 210 297'), true);

  assert.equal(ARGUMENT_COMMANDS.PSETUPIN.parse('Source Target'), true);
  assert.equal(ARGUMENT_COMMANDS.PSETUPIN.parse('Source'), false);
  assert.equal(ARGUMENT_COMMANDS.PSETUPIN.parse('Source Target Extra'), false);
  assert.equal(ARGUMENT_COMMANDS['-PSETUPIN'].parse('Source Target'), true);

  const mview = ARGUMENT_COMMANDS.MVIEW.parse;
  assert.equal(mview('10 20 60 80'), true);
  assert.equal(mview('-10 -20 60.5 80'), true);
  assert.equal(mview('10 20 10 80'), false);
  assert.equal(mview('10 20 60 20'), false);
  assert.equal(mview('10 20 60'), false);
  assert.equal(mview('10 20 NaN 80'), false);
  // Viewport P1: polygon creation and the stored state options.
  assert.equal(mview('POLY 0 0 10 0 10 10'), true);
  assert.equal(mview('POLYGONAL 0,0 10,0 10,10'), true);
  assert.equal(mview('POLY 0 0 x 0 10 10'), false);
  assert.equal(mview('POLY'), true, 'an empty polygon tail reaches the host refusal');
  assert.equal(mview('LOCK'), true);
  assert.equal(mview('UNLOCK 2'), true);
  assert.equal(mview('LOCK -1'), false);
  assert.equal(mview('LOCK 1 2'), false);
  assert.equal(mview('HIDEPLOT ON'), true);
  assert.equal(mview('HIDEPLOT OFF 0'), true);
  assert.equal(mview('HIDEPLOT ON OFF'), false);
  assert.equal(mview('HIDEPLOT'), false);
  // Viewport P2: ON/OFF target the row's display on/off flag (optional index).
  assert.equal(mview('ON'), true);
  assert.equal(mview('OFF 2'), true);
  assert.equal(mview('ON x'), false);
  assert.equal(mview('OFF 1 2'), false);
  // Options with no backing field are admitted by word so the host's own
  // `mview.*_not_implemented` refusal can speak.
  for (const option of ['SHADEPLOT', 'FIT', 'RESTORE', 'LAYER', 'OBJECT']) {
    assert.equal(mview(option), true, `${option} is admitted for the host refusal`);
  }
  assert.equal(mview('BOGUS'), false);

  const vports = ARGUMENT_COMMANDS.VPORTS.parse;
  assert.equal(vports('2 3'), true);
  assert.equal(vports('0 3'), false);
  assert.equal(vports('2'), false);
  assert.equal(vports('SINGLE'), true);
  assert.equal(vports('2 vertical'), true);
  assert.equal(vports('two:horizontal'), true);
  assert.equal(vports('3 HORIZONTAL'), true);
  assert.equal(vports('4'), true);
  assert.equal(vports('four:equal'), true);
  // Asymmetric and named forms are admitted so the host's stable refusal can speak.
  assert.equal(vports('three:left'), true);
  assert.equal(vports('RESTORE MyView'), true);
  assert.equal(ARGUMENT_COMMANDS['-VPORTS'].parse('2 3'), true, 'the alias shares the grammar');

  const vpclip = ARGUMENT_COMMANDS.VPCLIP.parse;
  assert.equal(vpclip('RECT 0 0 100 50'), true);
  // Polygonal boundaries, the selected-object subset and the Delete refusal
  // are admitted so the host's own stable answers speak.
  assert.equal(vpclip('POLY 0 0 100 50'), true);
  assert.equal(vpclip('POLY 0 0 10 0 10 10'), true);
  assert.equal(vpclip('POLY 0,0 10,0 10,10'), true);
  assert.equal(vpclip('POLY 0 0 x 0 10 10'), false);
  assert.equal(vpclip('OBJECT'), true);
  assert.equal(vpclip('DELETE'), true);
  assert.equal(vpclip('OBJECT 0'), false);
  assert.equal(vpclip('DELETE now'), false);
  assert.equal(vpclip('BOGUS 0 0 100 50'), true, 'unknown option reaches the host refusal');
  assert.equal(vpclip('RECT 0 0'), false);

  assert.equal(ARGUMENT_COMMANDS.VPSCALE.parse('1:100'), true);
  assert.equal(ARGUMENT_COMMANDS.VPSCALE.parse('NOPE'), true);
  assert.equal(ARGUMENT_COMMANDS.VPSCALE.parse('1 2'), false);

  const layvpi = ARGUMENT_COMMANDS.LAYVPI.parse;
  assert.equal(layvpi('WALLS,HIDDEN'), true);
  assert.equal(layvpi('WALLS,'), false);
});

test('every new catalog label resolves in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of [
    'draw.kind.layout', 'draw.kind.layoutmerge', 'draw.kind.layoutwizard',
    'draw.kind.vports', 'draw.kind.vpmax', 'draw.kind.vpmin', 'draw.kind.vpclip',
    'draw.kind.vpscale', 'draw.kind.layvpi',
  ]) {
    assert.equal(typeof zh[key], 'string', `${key} (zh-CN)`);
    assert.equal(typeof en[key], 'string', `${key} (en)`);
  }
});

test('ARRAYPATH is a real typed path-array command, not a refusal', () => {
  const row = COMMAND_CATALOG.find(command => command.id === 'ARRAYPATH');
  assert.ok(row, 'ARRAYPATH is catalogued');
  assert.equal(row.labelKey, 'draw.kind.arraypath');
  assert.equal(COMMAND_CATALOG.filter(command => command.id === 'ARRAYPATH').length, 1);
  assert.equal(isSupportedCommand('ARRAYPATH'), true);
  assert.equal(DOCUMENT_SCOPED_COMMANDS.includes('ARRAYPATH'), true);

  const parse = ARGUMENT_COMMANDS.ARRAYPATH.parse;
  assert.equal(parse('4'), true);
  assert.equal(parse('1'), true);
  assert.equal(parse('4 ALIGN'), true);
  assert.equal(parse('4 align'), true);
  assert.equal(parse('100000'), true);
  assert.equal(parse('100001'), false);
  assert.equal(parse('0'), false);
  assert.equal(parse('-1'), false);
  assert.equal(parse('+3'), false);
  assert.equal(parse('2.5'), false);
  assert.equal(parse('1e3'), false);
  assert.equal(parse(''), false);
  assert.equal(parse('4 ROTATE'), false);
  assert.equal(parse('4 ALIGN EXTRA'), false);
});
