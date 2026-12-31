// Image Adjust dialog hardening audit.
//
// Reads the dialog, the pure model, the shared modal-focus hook and the
// stylesheet as text and exercises the pure model builders. It pins:
//
//   * the real supported fields (brightness/contrast/fade plus the host
//     extension monochrome) and the exact `IMAGEADJUST <b> <c> <f> [MONO|COLOR]`
//     / `IMAGEADJUST RESET` lines the host router really admits;
//   * the one-selected-raster-image target projection, legacy host values and
//     bounds/rounding normalization;
//   * distinct empty / loading / no-selection / error / busy states;
//   * plain number-entry validation (no empty-to-zero snap, no NaN write);
//   * busy close protection (close / Cancel / backdrop / Escape share one
//     guarded requestClose), button title/aria/disabled wiring, initial focus,
//     focus restoration and the shared Tab/Escape trap;
//   * long-text ellipsis + full-text titles, >=22px touch targets, narrow
//     window stacking and scrolling;
//   * catalog-key closure with no new keys, no CJK/product copy, no extra I/O
//     and no status writes, and a fully scoped stylesheet.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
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

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|Fusion 360|BricsCAD|ZWCAD|GstarCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const EXTRA_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

const COMPONENTS = {
  dialog: 'components/ImageAdjustDialog.tsx',
  model: 'properties/image-adjust.ts',
  css: 'components/image-adjust.css',
  focus: 'components/confirm-focus.ts',
};

function selection(type, id, overrides = {}) {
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
  space: 'model',
  spaceId: null,
  file: 'flange.png',
  pixels: [640, 480],
  visible: true,
  clip: null,
  adjust: { brightness: 70, contrast: 30, fade: 25, monochrome: true },
};

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function selectorsOf(css) {
  const code = stripComments(css);
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '' && !selector.startsWith('@')) out.push(selector);
    }
  }
  return out;
}

function declarationsFor(css, selector) {
  const code = stripComments(css);
  const out = {};
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.replace(/\s+/g, ' ').trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(String(value ?? '').trim());
  return match === null ? Number.NaN : Number(match[1]);
}

function buttonSliceAt(source, textIndex) {
  const start = source.lastIndexOf('<Button', textIndex);
  const end = source.indexOf('</Button>', textIndex);
  return source.slice(start, end);
}

function iconButtonSliceAt(source, textIndex) {
  const start = source.lastIndexOf('<IconButton', textIndex);
  const end = source.indexOf('/>', textIndex) + 2;
  return source.slice(start, end);
}

function functionSlice(source, name) {
  const start = source.indexOf(`function ${name}(`);
  assert.ok(start >= 0, `function ${name} exists`);
  const end = source.indexOf('\n  }', start);
  assert.ok(end > start, `function ${name} closes`);
  return source.slice(start, end);
}

test('the target projection reads the real selected image and normalizes legacy bounds', () => {
  const one = imageRow;
  assert.equal(imageAdjustTarget(null), null);
  assert.equal(imageAdjustTarget({}), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbLine', '20'), images: [one] }), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbRasterImage', '20', { count: 0, empty: true }), images: [one] }), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbRasterImage', '20', { count: 2 }), images: [one] }), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbRasterImage', '20', { empty: true }), images: [one] }), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbRasterImage', '21'), images: [one] }), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbRasterImage', null), images: [one] }), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbRasterImage', ''), images: [one] }), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbRasterImage', '   '), images: [one] }), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbRasterImage', '20') , images: [] }), null);
  assert.equal(imageAdjustTarget({ selection: selection('AcDbRasterImage', '20'), images: undefined }), null);

  // Mixed type/id rows never identify one target.
  const mixedType = selection('AcDbRasterImage', '20');
  mixedType.rows[0].mixed = true;
  assert.equal(imageAdjustTarget({ selection: mixedType, images: [one] }), null);
  const mixedId = selection('AcDbRasterImage', '20');
  mixedId.rows[1].mixed = true;
  assert.equal(imageAdjustTarget({ selection: mixedId, images: [one] }), null);
  const nonStringType = selection('AcDbRasterImage', '20');
  nonStringType.rows[0].value = 20;
  assert.equal(imageAdjustTarget({ selection: nonStringType, images: [one] }), null);

  // Case and surrounding whitespace on the type/id value are accepted.
  const target = imageAdjustTarget({
    selection: selection(' acdbrasterimage ', ' 20 '),
    images: [one, { ...one, id: '22', file: 'other.png' }],
  });
  assert.equal(target?.id, '20');
  assert.equal(target?.file, 'flange.png');
  assert.deepEqual(target?.pixels, [640, 480]);
  assert.deepEqual(target?.values, { brightness: 70, contrast: 30, fade: 25, monochrome: true });

  // A missing file key stays null (the dialog renders its own localized fallback).
  const noFile = imageAdjustTarget({ selection: selection('AcDbRasterImage', '20'), images: [{ ...one, file: null }] });
  assert.equal(noFile?.file, null);

  // An old host may omit the additive adjust block; the dialog stays neutral.
  const { adjust: _omit, ...olderImage } = one;
  const older = imageAdjustTarget({ selection: selection('AcDbRasterImage', '20'), images: [olderImage] });
  assert.deepEqual(older?.values, IMAGE_ADJUST_DEFAULTS);

  assert.deepEqual(IMAGE_ADJUST_FIELDS, ['brightness', 'contrast', 'fade']);
  assert.equal(Object.isFrozen(IMAGE_ADJUST_FIELDS), true);
  assert.equal(Object.isFrozen(IMAGE_ADJUST_DEFAULTS), true);
  assert.deepEqual(imageAdjustValues(null), IMAGE_ADJUST_DEFAULTS);
  assert.deepEqual(imageAdjustValues(undefined), IMAGE_ADJUST_DEFAULTS);
  assert.deepEqual(imageAdjustValues({
    brightness: Number.NaN,
    contrast: Number.POSITIVE_INFINITY,
    fade: -5,
    monochrome: true,
  }), { brightness: 50, contrast: 50, fade: 0, monochrome: true });
  assert.deepEqual(imageAdjustValues({ brightness: 100.6, contrast: -0.4, fade: 33.5, monochrome: 1 }),
    { brightness: 100, contrast: 0, fade: 34, monochrome: false });
  assert.deepEqual(imageAdjustValues({ brightness: 100, contrast: 0, fade: 100, monochrome: true }),
    { brightness: 100, contrast: 0, fade: 100, monochrome: true });
  assert.deepEqual(imageAdjustValues({ brightness: '70', contrast: null, fade: undefined, monochrome: 'yes' }),
    { brightness: 50, contrast: 50, fade: 0, monochrome: false });
});

test('the dialog selector and generated command follow the real IMAGEADJUST grammar', () => {
  assert.equal(isImageAdjustDialogCommand('IMAGEADJUST'), true);
  assert.equal(isImageAdjustDialogCommand(' imageadjust '), true);
  assert.equal(isImageAdjustDialogCommand('\timageadjust\n'), true);
  assert.equal(isImageAdjustDialogCommand('IMAGEADJUST RESET'), false);
  assert.equal(isImageAdjustDialogCommand('-IMAGEADJUST'), false);
  assert.equal(isImageAdjustDialogCommand('IMAGEADJUST 30 70 20'), false);
  assert.equal(isImageAdjustDialogCommand('IMAGEADJUST 30 70 20 MONO'), false);
  assert.equal(isImageAdjustDialogCommand(''), false);
  assert.equal(isImageAdjustDialogCommand(null), false);
  assert.equal(isImageAdjustDialogCommand(undefined), false);
  assert.equal(isImageAdjustDialogCommand(42), false);

  for (const field of IMAGE_ADJUST_FIELDS) {
    assert.equal(imageAdjustFieldKey(field), `image_adjust.field.${field}`);
  }

  const neutral = { brightness: 50, contrast: 50, fade: 0, monochrome: false };
  assert.equal(imageAdjustNeutral(neutral), true);
  assert.equal(imageAdjustNeutral({ ...neutral, monochrome: true }), false);
  assert.equal(imageAdjustNeutral({ ...neutral, brightness: 49 }), false);
  assert.equal(imageAdjustNeutral({ brightness: 50.4, contrast: 49.6, fade: 0, monochrome: false }), true);

  const colored = { brightness: 70, contrast: 30, fade: 25, monochrome: false };
  const monochrome = { ...colored, monochrome: true };
  assert.equal(imageAdjustCommand(neutral, neutral), null);
  assert.equal(imageAdjustCommand(neutral, colored), 'IMAGEADJUST 70 30 25 COLOR');
  assert.equal(imageAdjustCommand(neutral, monochrome), 'IMAGEADJUST 70 30 25 MONO');
  assert.equal(imageAdjustCommand(colored, neutral), 'IMAGEADJUST RESET');
  assert.equal(imageAdjustCommand(monochrome, neutral), 'IMAGEADJUST RESET');
  assert.equal(imageAdjustCommand(colored, monochrome), 'IMAGEADJUST 70 30 25 MONO');
  assert.equal(imageAdjustCommand(monochrome, colored), 'IMAGEADJUST 70 30 25 COLOR');
  assert.equal(imageAdjustCommand(colored, colored), null);
  assert.equal(imageAdjustCommand(monochrome, monochrome), null);
  assert.equal(imageAdjustCommand(neutral, { ...neutral, brightness: 50, contrast: 50, fade: 0, monochrome: true }),
    'IMAGEADJUST 50 50 0 MONO');
  assert.equal(imageAdjustCommand(colored, { brightness: 120, contrast: -9, fade: 33.6, monochrome: false }),
    'IMAGEADJUST 100 0 34 COLOR');
  // Normalizing the current transfer makes an unchanged write a no-op.
  assert.equal(imageAdjustCommand(
    { brightness: 120, contrast: -5, fade: 33.4, monochrome: true },
    { brightness: 100, contrast: 0, fade: 33, monochrome: true },
  ), null);

  // Every generated write is admitted by the local router grammar; a neutral
  // draft uses RESET and every other line names MONO or COLOR explicitly.
  const parse = ARGUMENT_COMMANDS.IMAGEADJUST.parse;
  const samples = [
    { brightness: 0, contrast: 0, fade: 0, monochrome: false },
    { brightness: 50, contrast: 50, fade: 0, monochrome: false },
    { brightness: 100, contrast: 100, fade: 100, monochrome: true },
    { brightness: 70, contrast: 30, fade: 25, monochrome: false },
    { brightness: 70, contrast: 30, fade: 25, monochrome: true },
  ];
  for (const current of [neutral, colored, monochrome]) {
    for (const next of samples) {
      const line = imageAdjustCommand(current, next);
      if (line === null) continue;
      assert.match(line, /^IMAGEADJUST (?:\d{1,3} \d{1,3} \d{1,3} (?:MONO|COLOR)|RESET)$/);
      assert.equal(parse(line.slice('IMAGEADJUST '.length)), true, line);
    }
  }
});

test('states stay distinct and number validation never snaps an empty draft to zero', async () => {
  assert.equal(isImageAdjustDialogCommand('IMAGEADJUST'), true);
  const dialog = await readModule(COMPONENTS.dialog);

  // Loading is distinct from "no drawing"; the notice and hint are described.
  assert.ok(dialog.includes('const loading = shell.status?.loading === true;'));
  assert.ok(dialog.includes('const hasDocument = Boolean(shell.status?.documentLabel) && !loading;'));
  assert.ok(dialog.includes("t(loading ? 'field.loading' : 'image_adjust.no_document')"));
  assert.ok(dialog.includes("t('image_adjust.no_selection')"));
  assert.ok(dialog.includes('role="status"'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('id="image-adjust-hint"'));
  assert.ok(dialog.includes('id="image-adjust-notice"'));
  assert.ok(dialog.includes('id="image-adjust-error"'));
  assert.ok(dialog.includes('aria-describedby={describedBy}'));

  // Availability: busy, loading, no target and command admission all gate OK.
  assert.ok(dialog.includes('const [busy, setBusy] = useState(false);'));
  assert.ok(dialog.includes('const command = imageAdjustCommand(current, values);'));
  assert.ok(dialog.includes('const admitted = command === null || shell.canCommand(command);'));
  assert.ok(dialog.includes('const shellBusy = busy || shell.pending;'));
  assert.ok(dialog.includes('const disabled = shellBusy || !hasDocument || target === null;'));
  assert.ok(dialog.includes('const okDisabled = disabled || !admitted;'));
  assert.ok(dialog.includes("t(unavailableReasonKey(command, { status: shell.status, pending: shell.pending }), { command: 'IMAGEADJUST' })"));
  assert.ok(dialog.includes('imageAdjustTarget(shell.status)'));
  assert.ok(dialog.includes('await shell.submitCommand(command)'));

  // Number and range controls keep 0..100 integer bounds.
  assert.equal((dialog.match(/type="range"/g) ?? []).length, 1);
  assert.equal((dialog.match(/type="number"/g) ?? []).length, 1);
  assert.equal((dialog.match(/min=\{0\}/g) ?? []).length, 2);
  assert.equal((dialog.match(/max=\{100\}/g) ?? []).length, 2);
  assert.equal((dialog.match(/step=\{1\}/g) ?? []).length, 2);

  const update = functionSlice(dialog, 'updateField');
  assert.ok(update.includes('if (busy) return;'));
  assert.ok(update.includes('const text = raw.trim();'));
  assert.ok(update.includes("if (text === '') return;"), 'clearing a number does not become 0');
  assert.ok(update.includes('if (!Number.isFinite(parsed)) return;'));
  assert.ok(update.includes('Math.min(100, Math.max(0, Math.round(parsed)))'));
  assert.ok(update.includes('setDraft({ ...values, [field]: next });'));
  assert.ok(update.includes('setError(null);'));

  const toggle = functionSlice(dialog, 'toggleMonochrome');
  assert.ok(toggle.includes('if (busy) return;'));
  assert.ok(toggle.includes('setDraft({ ...values, monochrome: checked });'));
  assert.ok(toggle.includes('setError(null);'));

  const reset = functionSlice(dialog, 'resetDraft');
  assert.ok(reset.includes('if (busy) return;'));
  assert.ok(reset.includes('setDraft({ ...IMAGE_ADJUST_DEFAULTS });'));
  assert.ok(reset.includes('setError(null);'));

  // Submit guards, one command funnel, host-error retention, and a close on
  // success only. The funnel reports failure through a fresh status push.
  const submit = functionSlice(dialog, 'submit');
  assert.ok(submit.includes('event.preventDefault();'));
  assert.ok(submit.includes('if (busy || disabled) return;'));
  assert.ok(submit.includes('if (command === null)'));
  assert.ok(submit.includes('if (!admitted)'));
  assert.ok(submit.includes('setBusy(true);'));
  assert.ok(submit.includes('setError(null);'));
  assert.ok(submit.includes('const statusBefore = statusRef.current;'));
  assert.ok(submit.includes('await shell.submitCommand(command);'));
  assert.ok(submit.includes('const currentStatus = statusRef.current;'));
  assert.ok(submit.includes('hostReason = statusError(currentStatus);'));
  assert.ok(submit.includes("setError(t('image_adjust.error.failed', { reason: hostReason }));"));
  assert.ok(submit.includes("setError(t('image_adjust.error.failed', { reason: reasonText(reason) }));"));
  assert.ok(submit.includes('setBusy(false);'));
  assert.ok(submit.indexOf('setBusy(true);') < submit.indexOf('await shell.submitCommand(command);'));
  assert.ok(submit.indexOf('await shell.submitCommand(command);') < submit.indexOf("setError(t('image_adjust.error.failed', { reason: hostReason }));"));
  assert.ok(submit.indexOf("setError(t('image_adjust.error.failed', { reason: hostReason }));") < submit.lastIndexOf('onClose();'));

  // Preview stays a read-only pending placeholder (no fabricated pixels).
  assert.equal((dialog.match(/data-pending="true"/g) ?? []).length, 3, 'preview aside, pending note and Help carry the pending marker');
  assert.ok(dialog.includes('aria-disabled="true"'));
  assert.ok(dialog.includes('image_adjust.preview_title'));
  assert.ok(dialog.includes('image_adjust.preview_placeholder'));
  assert.ok(dialog.includes('image_adjust.preview_pending'));
  assert.equal(/<img\b/.test(dialog), false, 'no fabricated preview image');
});

test('busy close, footer actions and OK titles are wired without a second close path', async () => {
  const dialog = await readModule(COMPONENTS.dialog);

  const requestStart = dialog.indexOf('const requestClose = useCallback(');
  assert.ok(requestStart >= 0);
  const requestEnd = dialog.indexOf('}, [busy, onClose]);', requestStart);
  assert.ok(requestEnd > requestStart);
  const requestSlice = dialog.slice(requestStart, requestEnd);
  assert.ok(requestSlice.includes('if (busy) return;'));
  assert.ok(requestSlice.includes('onClose();'));

  assert.ok(dialog.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: target !== null ? sliderRef : cancelRef }, requestClose);'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));

  const closeIndex = dialog.indexOf("label={t('dialog.options.close')}");
  const closeSlice = iconButtonSliceAt(dialog, closeIndex);
  assert.ok(closeSlice.includes("title={busy ? t('linux.busy') : t('dialog.options.close')}"));
  assert.ok(closeSlice.includes('disabled={busy}'));
  assert.ok(closeSlice.includes('onClick={requestClose}'));

  const okIndex = dialog.indexOf("t('dialog.options.ok')");
  const okSlice = buttonSliceAt(dialog, okIndex);
  assert.ok(okSlice.includes('type="submit"'));
  assert.ok(okSlice.includes('disabled={okDisabled}'));
  assert.ok(okSlice.includes('title={okTitle}'));
  assert.ok(okSlice.includes('aria-busy={busy || undefined}'));

  const resetIndex = dialog.indexOf("t('image_adjust.reset')");
  const resetSlice = buttonSliceAt(dialog, resetIndex);
  assert.ok(resetSlice.includes('type="button"'));
  assert.ok(resetSlice.includes('disabled={disabled}'));
  assert.ok(resetSlice.includes("title={shellBusy ? t('linux.busy') : undefined}"));
  assert.ok(resetSlice.includes('onClick={resetDraft}'));

  const cancelIndex = dialog.indexOf("t('dialog.options.cancel')");
  const cancelSlice = buttonSliceAt(dialog, cancelIndex);
  assert.ok(cancelSlice.includes('ref={cancelRef}'));
  assert.ok(cancelSlice.includes('disabled={busy}'));
  assert.ok(cancelSlice.includes("title={busy ? t('linux.busy') : undefined}"));
  assert.ok(cancelSlice.includes('onClick={requestClose}'));

  const helpIndex = dialog.indexOf("t('dialog.options.help')");
  const helpSlice = buttonSliceAt(dialog, helpIndex);
  assert.ok(helpSlice.includes('disabled'));
  assert.ok(helpSlice.includes('data-pending="true"'));
  assert.ok(helpSlice.includes("title={t('dialog.options.help_pending')}"));

  // OK title covers no-document/loading, no selection, busy and admission.
  const okTitleStart = dialog.indexOf('const okTitle = ');
  assert.ok(okTitleStart >= 0);
  const okTitleBlock = dialog.slice(okTitleStart, dialog.indexOf('const describedBy', okTitleStart));
  const noDocumentAt = okTitleBlock.indexOf('!hasDocument');
  const noSelectionAt = okTitleBlock.indexOf('target === null');
  const busyAt = okTitleBlock.indexOf('shellBusy');
  const admissionAt = okTitleBlock.indexOf('closureReason');
  assert.ok(noDocumentAt >= 0 && noSelectionAt > noDocumentAt && busyAt > noSelectionAt && admissionAt > busyAt);
  assert.ok(okTitleBlock.includes("t(loading ? 'field.loading' : 'image_adjust.no_document')"));
  assert.ok(okTitleBlock.includes("t('image_adjust.no_selection')"));
  assert.ok(okTitleBlock.includes("t('linux.busy')"));
  assert.ok(okTitleBlock.includes('closureReason ?? undefined'));

  const rootAt = dialog.indexOf('className="image-adjust"');
  const rootStart = dialog.lastIndexOf('<div', rootAt);
  const rootClose = dialog.indexOf('>', rootAt);
  const rootSlice = dialog.slice(rootStart, rootClose + 1);
  assert.ok(rootSlice.includes('ref={dialogRef}'));
  assert.ok(rootSlice.includes('role="dialog"'));
  assert.ok(rootSlice.includes('aria-modal="true"'));
  assert.ok(rootSlice.includes('aria-labelledby="image-adjust-heading"'));
  assert.ok(rootSlice.includes('aria-busy={shellBusy || undefined}'));
  assert.ok(rootSlice.includes('tabIndex={-1}'));
  assert.ok(dialog.includes('id="image-adjust-heading"'));
});

test('focus, Tab containment, Escape, restore and initial focus use the shared hook', async () => {
  const focus = await readModule(COMPONENTS.focus);
  const dialog = await readModule(COMPONENTS.dialog);

  assert.ok(focus.includes('export function useConfirmDialogFocus'));
  for (const selector of [
    "'button:not([disabled])'", "'[href]'", "'input:not([disabled])'",
    "'select:not([disabled])'", "'textarea:not([disabled])'", "'[tabindex]:not([tabindex=\"-1]\")'",
  ]) {
    assert.ok(focus.includes(selector), `focusable ${selector}`);
  }
  assert.ok(focus.includes('initial.current?.focus({ preventScroll: true });'));
  assert.ok(focus.includes('const target = restoreRef.current;'));
  assert.ok(focus.includes('document.contains(target)'));
  assert.ok(focus.includes('target.focus({ preventScroll: true });'));
  assert.ok(focus.includes("if (event.key === 'Escape')"));
  assert.ok(focus.includes('event.preventDefault();'));
  assert.ok(focus.includes('onCancel();'));
  assert.ok(focus.includes('if (event.isComposing || event.keyCode === 229) return;'));
  assert.ok(focus.includes("if (event.key !== 'Tab' || !node) return;"));
  assert.ok(focus.includes('event.shiftKey && (!inside || active === first)'));
  assert.ok(focus.includes('!event.shiftKey && (!inside || active === last)'));
  assert.ok(focus.includes("window.addEventListener('keydown', onKeyDown);"));
  assert.ok(focus.includes("window.removeEventListener('keydown', onKeyDown);"));

  // The dialog hands the hook a guarded callback and owns no second Escape path.
  assert.ok(dialog.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: target !== null ? sliderRef : cancelRef }, requestClose);'));
  assert.equal(dialog.includes("event.key === 'Escape'"), false, 'Escape has one owner (the hook)');
  assert.equal(dialog.includes('window.addEventListener'), false, 'no private key listener');
  assert.equal(dialog.includes('event.key !== \'Tab\''), false, 'no private Tab trap');
  assert.equal((dialog.match(/role="dialog"/g) ?? []).length, 1, 'one modal level');
  assert.ok(dialog.includes('createPortal('));

  // Initial focus is the first slider for a target, Cancel otherwise.
  assert.ok(dialog.includes('const sliderRef = useRef<HTMLInputElement | null>(null);'));
  assert.ok(dialog.includes('const cancelRef = useRef<HTMLButtonElement | null>(null);'));
  assert.ok(dialog.includes('ref={index === 0 ? sliderRef : undefined}'));
  assert.ok(dialog.includes('ref={cancelRef}'));
  assert.ok(dialog.includes('if (target !== null) sliderRef.current?.focus?.({ preventScroll: true });'));
  assert.ok(dialog.includes('}, [target?.id]);'));
});

test('labels, long-text titles, touch targets and narrow-window scrolling stay real', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const css = await readModule(COMPONENTS.css);

  assert.ok(dialog.includes('htmlFor={`image-adjust-${field}`}'));
  assert.ok(dialog.includes('id={`image-adjust-${field}`}'));
  assert.ok(dialog.includes('const fieldLabel = t(imageAdjustFieldKey(field));'));
  assert.ok(dialog.includes('aria-label={fieldLabel}'));
  assert.ok(dialog.includes('aria-label={`${fieldLabel} (%)`}'));
  assert.ok(dialog.includes('title={`${fieldLabel} (%)`}'));
  assert.ok(dialog.includes('title={fieldLabel}'));
  assert.ok(dialog.includes('type="checkbox"'));
  assert.ok(dialog.includes("t('image_adjust.monochrome')"));
  assert.ok(dialog.includes("t('image_adjust.extension_badge')"));
  assert.ok(dialog.includes("t('image_adjust.monochrome_extension')"));
  assert.ok(dialog.includes("t('image_adjust.approx')"));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-labelledby="image-adjust-heading"'));
  assert.ok(dialog.includes('<h2 id="image-adjust-heading" title={t(\'image_adjust.title\')}>'));
  assert.ok(dialog.includes("title={target.file ?? t('classicimage.fileNone')}"));
  assert.ok(dialog.includes("title={t(endpoints.low)}"));
  assert.ok(dialog.includes("title={t(endpoints.high)}"));
  assert.ok(dialog.includes("title={t('image_adjust.title')}"));

  // Ellipsized text carries its full form in a title; the heading/labels do too.
  const heading = declarationsFor(css, '.image-adjust__head h2');
  for (const [property, value] of Object.entries({
    'min-width': '0',
    'white-space': 'nowrap',
    overflow: 'hidden',
    'text-overflow': 'ellipsis',
  })) {
    assert.equal(heading[property], value, `heading ${property}`);
  }
  const targetStrong = declarationsFor(css, '.image-adjust__target-text strong');
  for (const [property, value] of Object.entries({
    'min-width': '0',
    'white-space': 'nowrap',
    overflow: 'hidden',
    'text-overflow': 'ellipsis',
  })) {
    assert.equal(targetStrong[property], value, `target strong ${property}`);
  }
  const label = declarationsFor(css, '.image-adjust__label');
  for (const [property, value] of Object.entries({
    'min-width': '0',
    'white-space': 'nowrap',
    overflow: 'hidden',
    'text-overflow': 'ellipsis',
  })) {
    assert.equal(label[property], value, `label ${property}`);
  }
  const endpoint = declarationsFor(css, '.image-adjust__endpoint');
  assert.equal(endpoint.overflow, 'hidden');
  assert.equal(endpoint['text-overflow'], 'ellipsis');
  assert.equal(endpoint['white-space'], 'nowrap');

  // Viewport-bounded card; the body owns vertical scrolling and never scrolls sideways.
  const backdrop = declarationsFor(css, '.image-adjust__backdrop');
  assert.equal(backdrop.position, 'fixed');
  assert.equal(backdrop.inset, '0');
  assert.equal(backdrop.padding, '16px');
  const card = declarationsFor(css, '.image-adjust');
  assert.equal(card.width, 'min(720px, calc(100vw - 32px))');
  assert.equal(card['max-height'], 'calc(100dvh - 32px)');
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');
  assert.equal(declarationsFor(css, '.image-adjust:focus')['outline'], 'none');
  const body = declarationsFor(css, '.image-adjust__body');
  assert.equal(body['min-width'], '0');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overflow-x'], 'hidden');
  assert.equal(body['overscroll-behavior'], 'contain');
  for (const selector of [
    '.image-adjust__form', '.image-adjust__layout', '.image-adjust__fields',
    '.image-adjust__row', '.image-adjust__preview',
  ]) {
    assert.equal(declarationsFor(css, selector)['min-width'], '0', `${selector} min-width`);
  }
  const footer = declarationsFor(css, '.image-adjust__footer');
  assert.equal(footer['flex-wrap'], 'wrap');
  assert.equal(footer['min-width'], '0');
  assert.match(
    css,
    /@media \(max-width: 620px\) \{\s*\.image-adjust__layout \{ grid-template-columns: minmax\(0, 1fr\); \}\s*\}/,
  );
  assert.match(
    css,
    /@media \(max-width: 460px\) \{\s*\.image-adjust__row \{\s*grid-template-columns: 56px 24px minmax\(0, 1fr\) 24px 44px 8px;\s*gap: 4px;\s*\}\s*\}/,
  );

  // Touch targets: buttons, icon buttons, sliders, number fields and checkbox row.
  assert.ok(px(declarationsFor(css, '.image-adjust .ui-button')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.image-adjust .ui-icon-button')['min-width']) >= 22);
  assert.ok(px(declarationsFor(css, '.image-adjust .ui-icon-button')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.image-adjust__number')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.image-adjust__slider')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.image-adjust__check')['min-height']) >= 22);

  // Every stylesheet selector is scoped to this dialog.
  assert.ok(dialog.includes("import './image-adjust.css'"));
  assert.ok(dialog.includes('className="image-adjust__backdrop"'));
  assert.ok(dialog.includes('className="image-adjust"'));
  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    assert.ok(selector.startsWith('.image-adjust'), `scoped selector ${selector}`);
  }
  assert.equal(css.includes('@import'), false);
});

test('sources use only existing catalog keys and add no CJK, product copy, extra I/O or status writes', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const model = await readModule(COMPONENTS.model);
  const css = await readModule(COMPONENTS.css);

  for (const [name, source] of [
    [COMPONENTS.dialog, dialog],
    [COMPONENTS.model, model],
    [COMPONENTS.css, css],
  ]) {
    assert.equal(CJK.test(source), false, `${name}: no hardcoded CJK`);
    assert.equal(PRODUCT.test(source), false, `${name}: no product names`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: no development notes`);
  }
  for (const [name, source] of [[COMPONENTS.dialog, dialog], [COMPONENTS.model, model]]) {
    const code = stripComments(source);
    assert.equal(EXTRA_IO.test(code), false, `${name}: no extra I/O`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: never writes shell.status`);
    assert.equal(DIRECT_INVOKE.test(code), false, `${name}: no direct invoke()`);
    assert.equal(code.includes('@tauri-apps'), false, `${name}: no Tauri API import`);
    assert.equal(code.includes('cad_status'), false, `${name}: no status write command`);
    assert.equal(code.includes('sendCadCommand'), false, `${name}: no raw command send`);
    assert.equal(code.includes('stepToolParameter'), false, `${name}: no tool-parameter write`);
  }
  // Pure model: no React or DOM.
  assert.equal(model.includes("from 'react'"), false);
  assert.equal(/\b(?:document|window)\./.test(stripComments(model)), false);
  // Writer must be the one command funnel, exactly once.
  assert.equal((stripComments(dialog).match(/shell\.submitCommand\(command\)/g) ?? []).length, 1);
  assert.ok(stripComments(dialog).includes('shell.canCommand(command)'));
  assert.ok(stripComments(dialog).includes('await shell.submitCommand(command)'));
  assert.equal(isImageAdjustDialogCommand(' imageadjust '), true);
  assert.equal(isImageAdjustDialogCommand('IMAGEADJUST 30 70 20'), false);

  // Every static catalog key referenced by the sources (plus the keys the pure
  // model exports through its field table and the dynamic admission reason)
  // exists in both catalogs with the same placeholders. No new key was added.
  const keys = new Set();
  for (const source of [dialog, model]) {
    for (const match of stripComments(source).matchAll(/'([a-z][a-z0-9_]*\.[A-Za-z0-9_.]+)'/g)) {
      const key = match[1];
      if (key.startsWith('image_adjust.') || key.startsWith('classicimage.')
        || key.startsWith('dialog.options.') || key === 'field.loading' || key === 'linux.busy') {
        keys.add(key);
      }
    }
  }
  for (const field of IMAGE_ADJUST_FIELDS) keys.add(imageAdjustFieldKey(field));
  for (const key of ['plot.no_document', 'command.unsupported', 'command.domain', 'linux.busy']) keys.add(key);
  assert.ok(keys.size > 25, 'the source really references the Image Adjust catalog rows');

  const placeholders = text => [...String(text).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1]).sort();
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en catalog has ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog has ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.equal(PRODUCT.test(en[key]), false, `en ${key} names no product`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh ${key} names no product`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  // Every shipped `image_adjust.*` row is used by the dialog/model: a new row
  // would show up here as an unreferenced key, so no key was added for this work.
  for (const catalog of [en, zh]) {
    for (const key of Object.keys(catalog)) {
      if (!key.startsWith('image_adjust.')) continue;
      assert.ok(keys.has(key), `shipped key ${key} is referenced by the Image Adjust dialog`);
    }
  }
});
