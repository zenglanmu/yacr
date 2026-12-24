// Collaborate (Share) and Express Tools tab contract.
//
// The 2024 About the Ribbon image places Collaborate after Add-ins, and the
// 2024 "To Work With Express Tools" page confirms the Express Tools tab, but
// 2024 Help gives no Express Tools ribbon screenshot or panel list. The Express
// panel grouping is therefore this build's own declaration; every clickable
// Express button must be a real, non-refusal router command the host vocabulary
// admits, while Shared Views is an explicit pending item with no dispatch token.
import test from 'node:test';
import assert from 'node:assert/strict';
import { RIBBON_TABS } from '../src/ribbon/tabs.ts';
import {
  ANNOTATE_TEXT_PANEL,
  COLLABORATE_SHARE_PANEL,
  HOME_MODIFY_PANEL,
} from '../src/ribbon/panel-items.ts';
import {
  EXPRESS_BLOCKS_PANEL,
  EXPRESS_DIMENSION_PANEL,
  EXPRESS_MODIFY_PANEL,
  EXPRESS_REPORTS_PANEL,
  EXPRESS_TEXT_PANEL,
  EXPRESS_TOOLS_PANEL,
} from '../src/ribbon/express-panels.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { REFUSAL_COMMAND_CATALOG } from '../src/commands/catalog-refusals.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { admitCommandText, isSupportedCommand, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const DOC = {
  documentLabel: 'drawing.dwg',
  entityCount: 4,
  loading: false,
  selection: { count: 2 },
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
};

const EXPRESS_PANELS = [
  EXPRESS_TEXT_PANEL,
  EXPRESS_BLOCKS_PANEL,
  EXPRESS_MODIFY_PANEL,
  EXPRESS_DIMENSION_PANEL,
  EXPRESS_REPORTS_PANEL,
  EXPRESS_TOOLS_PANEL,
];

// The 85 names of the 2024 ENU Express Tools Reference, recorded in
// /tmp/opencode/autocad-2024-ref/NOTES-ROUND3.md §3.3.
const OFFICIAL_EXPRESS = new Set([
  'ACADINFO', 'ALIASEDIT', 'ALIGNSPACE', 'ARCTEXT', 'ATTIN', 'ATTOUT', 'BCOUNT', 'BEXTEND',
  'BLOCK?', 'BLOCKREPLACE', 'BLOCKTOXREF', 'BREAKLINE', 'BSCALE', 'BTRIM', 'BURST', 'CDORDER',
  'CHURLS', 'CLIPIT', 'COPYM', 'DIMEX', 'DIMIM', 'DIMREASSOC', 'DWGLOG', 'EDITTIME',
  'EXOFFSET', 'EXPLAN', 'EXPRESSMENU', 'EXPRESSTOOLS', 'EXTRIM', 'FLATTEN', 'FS', 'GATTE',
  'GETSEL', 'IMAGEAPP', 'IMAGEEDIT', 'JULIAN', 'LAYOUTMERGE', 'LSP', 'LSPSURF', 'MKLTYPE',
  'MKSHAPE', 'MOCORO', 'MOVEBAK', 'MPEDIT', 'MSTRETCH', 'PLT2DWG', 'PROPULATE', 'PSBSCALE',
  'PSTSCALE', 'QLATTACH', 'QLATTACHSET', 'QLDETACHSET', 'QQUIT', 'REDIR', 'REDIRMODE',
  'REPURLS', 'REVERT', 'RTEDIT', 'RTEXT', 'RTUCS', 'SAVEALL', 'SHOWURLS', 'SHP2BLK', 'SSX',
  'SUPERHATCH', 'SYSVDLG', 'TCASE', 'TCIRCLE', 'TCOUNT', 'TEXTFIT', 'TEXTMASK', 'TEXTUNMASK',
  'TFRAMES', 'TJUST', 'TORIENT', 'TREX', 'TSCALE', 'TXT2MTXT', 'TXTEXP', 'VPSCALE', 'VPSYNC',
  'XDATA', 'XDLIST', 'XLIST', 'DUMPSHX',
]);

const tab = id => RIBBON_TABS.find(entry => entry.id === id);

test('Collaborate follows Add-ins and Express Tools follows Collaborate', () => {
  const ids = RIBBON_TABS.map(entry => entry.id);
  assert.deepEqual(ids.slice(-4), ['output', 'addins', 'collaborate', 'express']);
  assert.equal(ids[ids.length - 1], 'express');
  assert.equal(tab('collaborate').labelKey, 'ribbon.collaborate');
  assert.equal(tab('express').labelKey, 'ribbon.express');
  assert.equal(en['ribbon.collaborate'], 'Collaborate');
  assert.equal(zh['ribbon.collaborate'], '协作');
  assert.equal(en['ribbon.express'], 'Express Tools');
  assert.equal(zh['ribbon.express'], 'Express 工具');
});

test('Collaborate carries the Share panel whose Shared Views item is honestly pending', () => {
  const collaborate = tab('collaborate');
  assert.deepEqual(collaborate.panels.map(panel => panel.id), ['share']);
  const share = collaborate.panels[0];
  assert.equal(share, COLLABORATE_SHARE_PANEL);
  assert.equal(Boolean(share.pending), false);
  assert.equal(share.titleKey, 'ribbon.panel.share');
  assert.equal(en['ribbon.panel.share'], 'Share');
  assert.equal(zh['ribbon.panel.share'], '共享');
  assert.deepEqual(share.items.map(item => item.id), ['SHAREDVIEWS']);
  const item = share.items[0];
  assert.equal(item.labelKey, 'ribbon.share.shared_views');
  assert.equal(en[item.labelKey], 'Shared Views');
  assert.equal(zh[item.labelKey], '共享视图');
  assert.equal(item.command, undefined);
  assert.equal(item.action, undefined);
  assert.equal(item.standardView, undefined);
  assert.equal(item.viewPreset, undefined);
  assert.equal(typeof item.pendingKey, 'string');
  assert.match(en[item.pendingKey], /Shared Views/);
  assert.match(en[item.pendingKey], /not available/i);
  assert.match(en[item.pendingKey], /no command is sent/i);
  assert.match(zh[item.pendingKey], /共享视图/);
  assert.match(zh[item.pendingKey], /不提供/);
  assert.match(zh[item.pendingKey], /不会发送任何命令/);
});

test('Express Tools carries the declared panels in order', () => {
  const express = tab('express');
  assert.deepEqual(express.panels, EXPRESS_PANELS);
  assert.deepEqual(express.panels.map(panel => panel.id), [
    'express_text', 'express_blocks', 'express_modify', 'express_dimension', 'express_reports', 'express_tools',
  ]);
});

test('every Express item is a real, non-refusal host command', () => {
  const catalog = new Map(COMMAND_CATALOG.map(row => [row.id, row]));
  const refusals = new Set(REFUSAL_COMMAND_CATALOG.map(row => row.id));
  const host = new Set(HOST_NAMES);
  for (const panel of tab('express').panels) {
    assert.equal(Boolean(panel.pending), false, `${panel.id} must not be a whole-panel placeholder`);
    assert.ok(panel.items.length > 0, `${panel.id} needs real items`);
    for (const item of panel.items) {
      assert.equal(item.pendingKey, undefined, `${panel.id}/${item.id} must be live`);
      assert.equal(item.action, undefined, `${panel.id}/${item.id} must dispatch a router command`);
      assert.equal(item.standardView, undefined);
      assert.equal(item.viewPreset, undefined);
      assert.equal(typeof item.command, 'string', `${panel.id}/${item.id} needs a command token`);
      const [base, ...argument] = item.command.split(/\s+/);
      assert.ok(catalog.has(base), `${item.command}: ${base} must be a catalogued command`);
      assert.equal(refusals.has(base), false, `${item.command}: ${base} must not be a named refusal row`);
      assert.ok(host.has(base), `${item.command}: ${base} must be in the host vocabulary mirror`);
      assert.equal(isSupportedCommand(base), true, `${item.command}: ${base} must be advertised`);
      assert.equal(admitCommandText(item.command, { status: DOC }).kind, 'admitted', item.command);
      if (argument.length > 0) {
        assert.equal(
          ARGUMENT_COMMANDS[base]?.parse(argument.join(' ')),
          true,
          `${item.command}: the argument form must pass the local grammar`,
        );
      }
      for (const variant of item.variants ?? []) {
        assert.equal(variant.action, undefined);
        assert.equal(variant.standardView, undefined);
        assert.equal(variant.viewPreset, undefined);
        assert.equal(typeof variant.command, 'string', `${variant.id} needs a command token`);
        const [variantBase, ...variantArgument] = variant.command.split(/\s+/);
        assert.equal(variantBase, base, `${variant.id} shares its parent selector`);
        assert.equal(refusals.has(variantBase), false, `${variant.id} must not be a refusal`);
        assert.ok(host.has(variantBase), `${variant.id}: ${variantBase} must be in the host vocabulary mirror`);
        assert.equal(ARGUMENT_COMMANDS[variantBase]?.parse(variantArgument.join(' ')), true, variant.command);
        assert.equal(admitCommandText(variant.command, { status: DOC }).kind, 'admitted', variant.command);
      }
    }
  }
});

test('Express panel tokens come from the official Express Tools reference', () => {
  for (const panel of EXPRESS_PANELS) {
    for (const item of panel.items) {
      assert.ok(OFFICIAL_EXPRESS.has(item.command.split(/\s+/)[0]), `${item.command} is an Express Tools command`);
      for (const variant of item.variants ?? []) {
        assert.ok(OFFICIAL_EXPRESS.has(variant.command.split(/\s+/)[0]), `${variant.command} is an Express Tools command`);
      }
    }
  }
});

test('named-refusal and argument-only Express tools are not offered as live buttons', () => {
  const commands = new Set();
  for (const panel of EXPRESS_PANELS) {
    for (const item of panel.items) {
      if (typeof item.command === 'string') commands.add(item.command);
      for (const variant of item.variants ?? []) commands.add(variant.command);
    }
  }
  for (const refused of [
    'ARCTEXT', 'BLOCKREPLACE', 'BSCALE', 'COPYM', 'DIMEX', 'DIMIM', 'EXPRESSMENU',
    'EXPRESSTOOLS', 'FS', 'IMAGEAPP', 'IMAGEEDIT', 'LAYOUTMERGE', 'MOCORO', 'MSTRETCH',
    'PROPULATE', 'PSBSCALE', 'PSTSCALE', 'QQUIT', 'REVERT', 'RTEXT', 'RTEDIT', 'SAVEALL',
    'SUPERHATCH', 'TEXTFIT', 'TXTEXP', 'VPSYNC', 'XDATA', 'ALIGNSPACE', 'QLATTACH',
  ]) {
    assert.equal(commands.has(refused), false, `${refused} must not be offered as a live button`);
  }
});

test('every new tab, panel, item and variant key resolves in both catalogs', async () => {
  const keys = new Set();
  for (const id of ['collaborate', 'express']) {
    const entry = tab(id);
    keys.add(entry.labelKey);
    for (const panel of entry.panels) {
      keys.add(panel.titleKey);
      for (const item of panel.items) {
        keys.add(item.labelKey);
        if (item.hintKey) keys.add(item.hintKey);
        if (item.pendingKey) keys.add(item.pendingKey);
        for (const variant of item.variants ?? []) keys.add(variant.labelKey);
      }
    }
  }
  for (const key of keys) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale}: ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale}: ${key}`);
    }
  }
  for (const file of ['ribbon/tabs.ts', 'ribbon/panel-items.ts', 'ribbon/express-panels.ts']) {
    const source = await readModule(file);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${file} must not hardcode CJK`);
  }
});

test('the existing Annotate Text and Home Modify Express entries stay in place', () => {
  const annotateText = tab('annotate').panels.find(panel => panel.id === 'text');
  assert.equal(annotateText, ANNOTATE_TEXT_PANEL);
  for (const id of ['TORIENT', 'TCASE', 'TXT2MTXT', 'TEXTMASK', 'TEXTUNMASK']) {
    assert.ok(annotateText.items.some(item => item.id === id), `${id} stays on Annotate > Text`);
  }
  const homeModify = tab('home').panels.find(panel => panel.id === 'modify');
  assert.equal(homeModify, HOME_MODIFY_PANEL);
  for (const id of ['EXTRIM', 'MPEDIT', 'TREX', 'SSX']) {
    assert.ok(homeModify.items.some(item => item.id === id), `${id} stays on Home > Modify`);
  }
});
