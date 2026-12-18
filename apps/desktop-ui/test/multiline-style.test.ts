// Multiline Style dialog model + bare MLSTYLE selector + session store status.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { multilineStylesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  MULTILINE_STYLE_CAP,
  currentMultilineStyle,
  formatMultilineSpacing,
  isMultilineStyleDialogCommand,
  multilineStyleNameErrorKey,
  multilineStyleRows,
  multilineStyleSetCommand,
  multilineStyleSpacingErrorKey,
} from '../src/cad/multiline-style.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const standard = { name: 'STANDARD', spacing: 1, current: true };
const wall = { name: 'Wall', spacing: 2.5, current: false };
const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare MLSTYLE opens the dialog while typed forms stay argument commands', () => {
  assert.equal(isMultilineStyleDialogCommand('MLSTYLE'), true);
  assert.equal(isMultilineStyleDialogCommand(' mlstyle '), true);
  assert.equal(isMultilineStyleDialogCommand('MLSTYLE LIST'), false);
  assert.equal(isMultilineStyleDialogCommand('MLSTYLE SET Wall 2.5'), false);
  assert.deepEqual(localSelectorFor('MLSTYLE', 'desktop'), { kind: 'multilineStyle' });
  assert.deepEqual(localSelectorFor(' mlstyle ', 'mobile'), { kind: 'multilineStyle' });
  assert.equal(localSelectorFor('MLSTYLE LIST', 'desktop'), null);
  assert.equal(localSelectorFor('MLSTYLE SET Wall 2.5', 'desktop'), null);
});

test('multiline style names and spacing validate against the typed grammar', () => {
  assert.equal(multilineStyleNameErrorKey(''), 'ml_style.error.name_required');
  assert.equal(multilineStyleNameErrorKey('  '), 'ml_style.error.name_required');
  assert.equal(multilineStyleNameErrorKey('Two Words'), 'ml_style.error.name_whitespace');
  assert.equal(multilineStyleNameErrorKey('a\nb'), 'ml_style.error.name_whitespace');
  assert.equal(multilineStyleNameErrorKey('x'.repeat(65)), 'ml_style.error.name_too_long');
  assert.equal(multilineStyleNameErrorKey('Wall'), null);
  assert.equal(multilineStyleNameErrorKey('wall', ['Wall']), null, 'an existing name updates case-insensitively');
  const full = Array.from({ length: MULTILINE_STYLE_CAP }, (_, i) => `S${i}`);
  assert.equal(multilineStyleNameErrorKey('New', full), 'ml_style.error.capacity');
  assert.equal(multilineStyleNameErrorKey('s3', full), null, 'updating an existing row at capacity stays legal');
  assert.equal(multilineStyleSpacingErrorKey(''), 'ml_style.error.spacing_required');
  for (const bad of ['abc', '1e2', '.5', '1.', '+1', '-1']) {
    assert.equal(multilineStyleSpacingErrorKey(bad), 'ml_style.error.spacing_number', bad);
  }
  assert.equal(multilineStyleSpacingErrorKey('0'), 'ml_style.error.spacing_positive');
  assert.equal(multilineStyleSpacingErrorKey('0.0'), 'ml_style.error.spacing_positive');
  assert.equal(multilineStyleSpacingErrorKey('2.5'), null);
  assert.equal(multilineStyleSetCommand('Wall', '2.5'), 'MLSTYLE SET Wall 2.5');
  assert.equal(multilineStyleSetCommand('Bad Name', '2.5'), null);
  assert.equal(multilineStyleSetCommand('Wall', '0'), null);
  for (const typed of ['MLSTYLE LIST', 'MLSTYLE SET MixedCase 2.5']) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), typed, 'MLSTYLE name keeps case');
  }
  assert.equal(formatMultilineSpacing(1 / 3), '0.333333');
  assert.equal(formatMultilineSpacing(-0), '0');
  assert.equal(formatMultilineSpacing(Number.NaN), '—');
  assert.deepEqual(multilineStyleRows({ multilineStyles: [standard, wall] }), [standard, wall]);
  assert.deepEqual(multilineStyleRows(null), []);
  assert.equal(currentMultilineStyle([standard, wall])?.name, 'STANDARD');
});

test('multilineStyles status parses strictly and is optional for older hosts', () => {
  const status = parseCadStatus({ ...baseStatus, multilineStyles: [standard, wall] });
  assert.equal(multilineStylesOf(status).length, 2);
  assert.equal(multilineStylesOf(parseCadStatus({ ...baseStatus })).length, 0);
  for (const bad of [
    { ...standard, name: '' },
    { ...standard, spacing: 0 },
    { ...standard, spacing: '1' },
    { ...standard, spacing: Number.NaN },
    { ...standard, current: 'yes' },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, multilineStyles: [bad] }), /CAD_STATUS_INVALID/);
  }
});

test('the Multiline Style dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/MultilineStyleDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('multilineStyleRows(shell.status)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("import './ml-style.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly multilineStyle: boolean'));
  assert.ok(surfaces.includes('export function openMultilineStyleDialog()'));
  assert.ok(surfaces.includes('export function closeMultilineStyleDialog()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.multilineStyle ? <MultilineStyleDialog onClose={closeMultilineStyleDialog} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openMultilineStyleDialog,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'multilineStyle': openMultilineStyleDialog(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['ml_style.title', 'ml_style.hint', 'ml_style.styles', 'ml_style.current',
      'ml_style.empty', 'ml_style.no_document', 'ml_style.new', 'ml_style.form_title',
      'ml_style.name', 'ml_style.spacing', 'ml_style.apply', 'ml_style.selected_section',
      'ml_style.current_section', 'ml_style.current_none', 'ml_style.current_note',
      'ml_style.error.name_required', 'ml_style.error.name_whitespace',
      'ml_style.error.name_too_long', 'ml_style.error.capacity', 'ml_style.error.spacing_required',
      'ml_style.error.spacing_number', 'ml_style.error.spacing_positive', 'ml_style.error.failed',
      'ml_style.current_style', 'ml_style.description', 'ml_style.description_pending',
      'ml_style.preview_of', 'ml_style.preview_note', 'ml_style.set_current', 'ml_style.modify',
      'ml_style.rename', 'ml_style.delete', 'ml_style.load', 'ml_style.save', 'ml_style.ok',
      'ml_style.cancel', 'ml_style.help', 'ml_style.help_pending', 'ml_style.continue',
      'ml_style.create_title', 'ml_style.new_style_name', 'ml_style.start_with',
      'ml_style.modify_title', 'ml_style.caps', 'ml_style.fill', 'ml_style.display_joints',
      'ml_style.elements', 'ml_style.pending.field', 'ml_style.error.name_exists',
      'draw.kind.mlstyle.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});
