// Status-bar contract: the idle hover-preview chip renders the host's real
// `status.hoverPreview` flag, dispatches the single HOVERPREVIEW command, and
// renders nothing when an older payload omits the field (never a guessed value).
import test from 'node:test';
import assert from 'node:assert/strict';
import { dispatchGrid, dispatchGridSnap, dispatchHoverPreview, dispatchObjectSnap, dispatchOrtho, draftingAcceleratorCommand, GRID_COMMAND, gridSnapToggle, gridToggle, GRID_SNAP_COMMAND, HOVER_PREVIEW_COMMAND, hoverPreviewToggle, OBJECT_SNAP_COMMAND, objectSnapToggle, ORTHO_COMMAND, orthoToggle, snapKindLabelKey } from '../src/cad/cad.ts';
import { statusBarSpaceLabel } from '../src/chrome/statusbar-items.ts';
import { activeScaleOf } from '../src/cad/cad-status-shape.ts';
import { createTranslator } from '../src/i18n.ts';
import { readAppSource, readCatalog, readModule } from './helpers.ts';
import { en, t, tEn, zh } from "./hover-preview.ts";

// The annotation-scale readout is the drawing's real `cad_status.activeScale`
// name (`1:1`), read-only, placed after the drafting chips; an absent block or
// a blank name renders nothing instead of a guessed default.
test('the active annotation scale projects only a real non-blank name', async () => {
  const source = await readModule('components/StatusBar.tsx');
  const start = source.indexOf('export function statusBarAnnotationScaleLabel');
  assert.ok(start > 0, 'the status bar owns a pure annotation-scale label helper');
  const body = source.slice(start, source.indexOf('\n}\n', start) + 3);
  assert.ok(body.includes('const scale = activeScaleOf(status);'));
  assert.ok(body.includes("if (!scale || typeof scale.name !== 'string') return null;"));
  assert.ok(body.includes('const name = scale.name.trim();'));
  assert.ok(body.includes('return name.length > 0 ? name : null;'));

  // The pure reader beneath it: a real block yields its stored name; an older
  // host (absent field), explicit null or no status yields nothing.
  assert.equal(activeScaleOf({ activeScale: { name: '1:100', value: 0.01, named: true } })?.name, '1:100');
  assert.equal(activeScaleOf({ activeScale: { name: '1:1', value: 1, named: false } })?.name, '1:1');
  assert.equal(activeScaleOf({}), null);
  assert.equal(activeScaleOf({ activeScale: null }), null);
  assert.equal(activeScaleOf(null), null);
});

test('the status bar shows a real annotation-scale selector after the drafting chips and before the tool chip', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes('activeScaleOf') && source.includes("from '../cad/cad-status-shape.ts'"));
  assert.ok(source.includes('activeScaleChoices') && source.includes("from '../cad/scale-list.ts'"));
  assert.ok(source.includes('const annotationScale = statusBarAnnotationScaleLabel(shell.status);'));
  assert.ok(source.includes('const scaleChoices = activeScaleChoices(shell.status);'));
  assert.ok(source.includes('const scaleSelected = selectedScaleChoice(scaleChoices);'));
  assert.ok(source.includes('const scaleNamed = activeScaleIsNamed(shell.status);'));
  // Missing block and no scale rows: the chip is simply absent, never a fake 1:1.
  assert.ok(source.includes('{annotationScale !== null || scaleChoices.length > 0 ? ('));
  assert.ok(source.includes('className="statusbar__scale"'));
  assert.ok(source.includes("data-scale-active={annotationScale === null ? 'unset' : scaleNamed ? 'named' : 'fallback'}"));
  assert.ok(source.includes("title={t('status.annotation_scale.title')}"));
  assert.ok(source.includes("aria-label={`${t('status.annotation_scale')}: ${annotationScale ?? t('status.annotation_scale.unset')}`}"));
  assert.ok(source.includes('<span className="mono">{annotationScale}</span>'));
  // The chip is a real selector over the drawing's stored scale rows: options
  // come from `cad_status.scales` and the value is read back from the host.
  assert.ok(source.includes('{scaleChoices.length > 0 ? ('));
  assert.ok(source.includes('<select'));
  assert.ok(source.includes('value={scaleSelected}'));
  assert.ok(source.includes("disabled={!shell.canCommand('CANNOSCALE 1:1')}"));
  assert.ok(source.includes('const command = cannoScaleCommand(event.target.value);'));
  assert.ok(source.includes('if (command !== null) shell.runCommand(command);'));
  assert.ok(source.includes('{scaleChoices.map(choice => ('));
  assert.ok(source.includes('disabled={choice.disabled}'));
  assert.ok(source.includes("{t('status.annotation_scale.no_scales_short')}"));
  assert.ok(source.includes("shell.runCommand('SCALELISTEDIT')"), 'the scale list entry stays');

  const scaleAt = source.indexOf('className="statusbar__scale"');
  const chipStart = source.lastIndexOf('<span', scaleAt);
  const chip = source.slice(chipStart, source.indexOf('</select>', chipStart));
  assert.ok(chip.includes('<select'), 'the scale chip is a real selector');
  assert.ok(chip.includes('onChange={event => {'), 'a selection dispatches a real command');
  assert.ok(!source.includes('setAnnotationScale'), 'no optimistic local mirror');

  const draftingStart = source.indexOf('className="statusbar__group" role="group"');
  const draftingEnd = source.indexOf('</div>', draftingStart);
  const tool = source.indexOf('className="statusbar__tool"');
  assert.ok(draftingStart > 0 && draftingEnd > draftingStart, 'the drafting group closes');
  assert.ok(draftingStart < scaleAt, 'the draft group precedes the scale chip');
  assert.ok(draftingEnd < scaleAt, 'the scale chip sits after the drafting group');
  assert.ok(scaleAt < tool, 'the scale chip sits before the active-tool chip');

  // Always-on readout: no new STATUS_BAR_ITEM_ID and no local mirror.
  assert.ok(!source.includes('statusItems.annotationScale'));
  assert.ok(!source.includes('statusItems.scale'));
  assert.ok(!source.includes('setAnnotationScale'));
  assert.ok(!source.includes('useState'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
});

test('the annotation-scale copy exists in both locales, names a real entry and stays neutral', async () => {
  for (const key of [
    'status.annotation_scale',
    'status.annotation_scale.title',
    'status.annotation_scale.unset',
    'status.annotation_scale.select',
    'status.annotation_scale.choose',
    'status.annotation_scale.select_placeholder',
    'status.annotation_scale.no_scales_short',
    'status.annotation_scale.no_scales',
    'status.annotation_scale.untyped',
    'status.annotation_scale.edit_list',
  ]) {
    for (const locale of [zh, en]) {
      assert.equal(typeof locale[key], 'string', `missing ${key}`);
      assert.ok(locale[key].trim().length > 0, `empty ${key}`);
      assert.equal(/autocad|2024/i.test(locale[key]), false, `reference product name in ${key}`);
    }
  }
  assert.equal(zh['status.annotation_scale'], '注释比例');
  assert.equal(en['status.annotation_scale'], 'Annotation scale');
  // The copy describes the real write path and the honest model-space scope;
  // the old read-only claim is gone.
  assert.doesNotMatch(zh['status.annotation_scale.title'], /只读/);
  assert.doesNotMatch(en['status.annotation_scale.title'], /read-only/i);
  assert.match(zh['status.annotation_scale.title'], /CANNOSCALE/);
  assert.match(en['status.annotation_scale.title'], /CANNOSCALE/);
  assert.match(zh['status.annotation_scale.title'], /模型空间/);
  assert.match(en['status.annotation_scale.title'], /model-space/i);
  assert.match(zh['status.annotation_scale.title'], /ANNOALLVISIBLE/);
  assert.match(en['status.annotation_scale.title'], /ANNOALLVISIBLE/);
  assert.match(zh['status.annotation_scale.title'], /SCALELISTEDIT/);
  assert.match(en['status.annotation_scale.title'], /SCALELISTEDIT/);
  // The edit entry named in the title is a real command in this build.
  const catalog = await readModule('commands/catalog-view-file.ts');
  assert.ok(catalog.includes("id: 'SCALELISTEDIT'"));
});

test('the annotation-scale chip uses the status-bar chip tokens in a fixed cell', async () => {
  const css = await readModule('style.css');
  const start = css.indexOf('.statusbar__scale {');
  assert.ok(start > 0, '.statusbar__scale exists');
  const rule = css.slice(start, css.indexOf('}', start));
  assert.ok(rule.includes('flex: 0 0 auto'), 'the chip never shrinks');
  assert.match(rule, /width:\s*\d+ch/, 'the chip keeps a fixed cell');
  assert.ok(rule.includes('height: 20px'));
  assert.ok(rule.includes('border: 1px solid var(--line-soft)'));
  assert.ok(rule.includes('font-variant-numeric: tabular-nums'));
  const valueStart = css.indexOf('.statusbar__scale .mono {');
  assert.ok(valueStart > 0, 'the scale value cell is styled');
  const value = css.slice(valueStart, css.indexOf('}', valueStart));
  assert.ok(value.includes('text-overflow: ellipsis'));
  assert.ok(value.includes('white-space: nowrap'));
});
