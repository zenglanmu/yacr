// Image Adjust dialog model + bare IMAGEADJUST selector + status projection
// contract. The Rust command lane stays the authority for the real write.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import {
  IMAGE_ADJUST_DEFAULTS,
  IMAGE_ADJUST_FIELDS,
  imageAdjustCommand,
  imageAdjustFieldKey,
  imageAdjustNeutral,
  imageAdjustTarget,
  imageAdjustValues,
  isImageAdjustDialogCommand,
} from '../src/properties/image-adjust.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function selection(type: string, id: string | null, overrides = {}) {
  const rows = [
    { key: 'type', value: type, group: 'entity', mixed: false, editable: false, kind: 'text', options: [] },
  ];
  if (id !== null) {
    rows.push({ key: 'id', value: id, group: 'entity', mixed: false, editable: false, kind: 'text', options: [] });
  }
  return {
    count: 1,
    empty: false,
    rows,
    mixedKeys: [],
    text: null,
    text_multiline: false,
    ...overrides,
  };
}

const imageRow = {
  id: '20',
  space: 'model' as const,
  spaceId: null,
  file: 'flange.png',
  pixels: [640, 480] as const,
  visible: true,
  clip: null,
  adjust: { brightness: 70, contrast: 30, fade: 25, monochrome: true },
};

test('bare IMAGEADJUST is the dialog selector while typed forms stay argument commands', () => {
  assert.equal(isImageAdjustDialogCommand('IMAGEADJUST'), true);
  assert.equal(isImageAdjustDialogCommand(' imageadjust '), true);
  assert.equal(isImageAdjustDialogCommand('IMAGEADJUST 30 70 20'), false);
  assert.equal(isImageAdjustDialogCommand('IMAGEADJUST RESET'), false);
  assert.deepEqual(localSelectorFor('IMAGEADJUST', 'desktop'), { kind: 'imageAdjust' });
  assert.deepEqual(localSelectorFor(' imageadjust ', 'mobile'), { kind: 'imageAdjust' });
  assert.equal(localSelectorFor('IMAGEADJUST 30 70 20', 'desktop'), null);
  assert.equal(localSelectorFor('IMAGEADJUST RESET', 'desktop'), null);
  assert.equal(ARGUMENT_COMMANDS.IMAGEADJUST.parse('30 70 20 MONO'), true);
  assert.equal(ARGUMENT_COMMANDS.IMAGEADJUST.parse('RESET'), true);
  assert.equal(ARGUMENT_COMMANDS.IMAGEADJUST.parse(''), false);
});

test('imageAdjustTarget requires one selected raster image and reads its stored transfer', () => {
  assert.equal(imageAdjustTarget(null), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbLine', '20'), images: [imageRow] }), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbRasterImage', '20', { count: 0, empty: true }), images: [imageRow] }), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbRasterImage', '21'), images: [imageRow] }), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbRasterImage', null), images: [imageRow] }), null);
  assert.equal(imageAdjustTarget({
    selection: selection('AcDbRasterImage', '20'),
    images: [imageRow, { ...imageRow, id: '22' }],
  })?.id, '20');
  const target = imageAdjustTarget({ selection: selection('acdbrasterimage', '20'), images: [imageRow] });
  assert.equal(target?.file, 'flange.png');
  assert.deepEqual(target?.pixels, [640, 480]);
  assert.deepEqual(target?.values, { brightness: 70, contrast: 30, fade: 25, monochrome: true });
  // An older host can omit the additive adjust block; the dialog stays neutral.
  const { adjust: _omit, ...olderImage } = imageRow;
  const older = imageAdjustTarget({ selection: selection('AcDbRasterImage', '20'), images: [olderImage] });
  assert.deepEqual(older?.values, IMAGE_ADJUST_DEFAULTS);
  assert.deepEqual(imageAdjustValues({ brightness: 120, contrast: -5, fade: 33.4, monochrome: false }),
    { brightness: 100, contrast: 0, fade: 33, monochrome: false });
});

test('imageAdjustCommand writes one IMAGEADJUST line and RESET only for the neutral draft', () => {
  assert.deepEqual(IMAGE_ADJUST_FIELDS, ['brightness', 'contrast', 'fade']);
  assert.deepEqual(imageAdjustFieldKey('brightness'), 'image_adjust.field.brightness');
  const current = { brightness: 50, contrast: 50, fade: 0, monochrome: false };
  assert.equal(imageAdjustNeutral(current), true);
  assert.equal(imageAdjustNeutral({ ...current, monochrome: true }), false);
  assert.equal(imageAdjustCommand(current, current), null);
  assert.equal(imageAdjustCommand(current, { brightness: 70, contrast: 30, fade: 25, monochrome: true }),
    'IMAGEADJUST 70 30 25 MONO');
  assert.equal(imageAdjustCommand(current, { brightness: 70, contrast: 30, fade: 25, monochrome: false }),
    'IMAGEADJUST 70 30 25 COLOR');
  assert.equal(imageAdjustCommand({ brightness: 70, contrast: 30, fade: 25, monochrome: true }, current),
    'IMAGEADJUST RESET');
  assert.equal(imageAdjustCommand(current, { brightness: 120, contrast: -9, fade: 33.6, monochrome: false }),
    'IMAGEADJUST 100 0 34 COLOR');
});

test('the Image Adjust dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/ImageAdjustDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('imageAdjustTarget(shell.status)'));
  assert.ok(dialog.includes('imageAdjustCommand(current, values)'));
  assert.ok(dialog.includes('await shell.submitCommand(command)'));
  assert.ok(dialog.includes("import './image-adjust.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly imageAdjust: boolean'));
  assert.ok(surfaces.includes('export function openImageAdjust()'));
  assert.ok(surfaces.includes('export function closeImageAdjust()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.imageAdjust ? <ImageAdjustDialog onClose={closeImageAdjust} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openImageAdjust,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'imageAdjust': openImageAdjust(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['image_adjust.title', 'image_adjust.hint', 'image_adjust.approx',
      'image_adjust.no_document', 'image_adjust.no_selection', 'image_adjust.monochrome',
      'image_adjust.reset', 'image_adjust.error.failed', 'image_adjust.field.brightness',
      'image_adjust.field.contrast', 'image_adjust.field.fade']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('the Image Adjust dialog uses official endpoint captions, a preview placeholder and extension notes', async () => {
  const dialog = await readModule('components/ImageAdjustDialog.tsx');
  for (const key of [
    'image_adjust.endpoint.brightness_low', 'image_adjust.endpoint.brightness_high',
    'image_adjust.endpoint.contrast_low', 'image_adjust.endpoint.contrast_high',
    'image_adjust.endpoint.fade_low', 'image_adjust.endpoint.fade_high',
  ]) {
    assert.ok(dialog.includes(key), key);
  }
  assert.ok(dialog.includes('image_adjust.preview_title'));
  assert.ok(dialog.includes('image_adjust.preview_placeholder'));
  assert.ok(dialog.includes('image_adjust.preview_pending'));
  assert.ok(dialog.includes('image_adjust.extension_badge'));
  assert.ok(dialog.includes('image_adjust.monochrome_extension'));
  assert.ok(dialog.includes('data-pending="true"'));
  assert.ok(dialog.includes("t('dialog.options.ok')"));
  assert.ok(dialog.includes("t('dialog.options.cancel')"));
  assert.ok(dialog.includes("t('dialog.options.help')"));
  assert.ok(dialog.includes("t('dialog.options.help_pending')"));
  assert.ok(dialog.includes('await shell.submitCommand(command)'));
  for (const catalog of [zh, en]) {
    for (const key of [
      'image_adjust.endpoint.brightness_low', 'image_adjust.endpoint.brightness_high',
      'image_adjust.endpoint.contrast_low', 'image_adjust.endpoint.contrast_high',
      'image_adjust.endpoint.fade_low', 'image_adjust.endpoint.fade_high',
      'image_adjust.preview_title', 'image_adjust.preview_placeholder',
      'image_adjust.preview_pending', 'image_adjust.extension_badge',
      'image_adjust.monochrome_extension',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});
