// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// The Hatch Edit dialog (bare `HATCHEDIT`), a chrome-local surface.
//
// The host stays the authority for everything this dialog does:
//
//   * the fields are seeded from the additive `cad_status.hatchEdit` block (the
//     stored state of the one selected hatch) and never from a local mirror;
//   * `OK` assembles real `HATCHEDIT <option>` lines through the same funnel
//     every other write uses (`shell.submitCommand`), one option per line
//     because that is the grammar the host implements, and a host refusal is
//     shown verbatim (`hatchedit.*`) instead of being folded into a generic
//     failure;
//   * the result actions (`RECREATEBOUNDARY`, `SEPARATE`, `DISASSOCIATE`) run as
//     immediate commands on the same funnel and report success in place;
//   * the More Options gap tolerance row is the shared `HPGAPTOL` field: it
//     reads the modelled `cad_status.systemVariables[]` row and sends
//     `SETVAR HPGAPTOL <value>` on the same funnel, independent of OK (HPGAPTOL
//     is session state; HATCHEDIT's own boundary rebuild reads it afterwards);
//   * `Cancel` closes, `Help` is the shared pending sentence.
//
// The layout follows the Hatch and Gradient dialog reference: Hatch / Gradient
// tabs, the left column's Type and pattern, Angle and scale and Hatch origin
// groups, and the right column's Boundaries and Options groups (with the
// additional options behind the More Options expander). This build has no
// real pattern-preview channel, so the Swatch row and the Preview button are
// disabled placeholders and no hatch pattern is drawn.
//
// Real vs unwritable follows `HATCH_EDIT_FIELDS`/`HATCH_EDIT_PENDING` in
// `cad/hatch-edit.ts`: a control with a real command is live, and a control
// this build cannot write is disabled with the one short neutral sentence
// (`hatch_edit.unavailable`). A field seeded from an additive status row that
// an older host omits (the pattern origin) stays disabled instead of inventing
// a value.
//
// A line that the grammar cannot express (a pattern name with spaces, a
// non-positive scale, a colour outside `1..=255`, a malformed origin) is
// refused **here**, before any write, so a draft never half-applies. When a
// later line of a multi-line apply is refused by the host, the message says
// how many lines already landed.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  HATCH_EDIT_ACTIONS,
  HATCH_EDIT_ASSOCIATION,
  HATCH_EDIT_PATTERN_ONLY_KEY,
  HATCH_EDIT_UNAVAILABLE_KEY,
  hatchEditCanRecreate,
  hatchEditCanSeparate,
  hatchEditDraftFrom,
  hatchEditOriginAvailable,
  hatchEditPlan,
  hatchEditStatusOf,
} from '../cad/hatch-edit.ts';
import type {
  CadHatchEditStatus,
  HatchEditColorDraft,
  HatchEditDraft,
  HatchEditStyle,
  HatchEditTransparencyDraft,
} from '../cad/hatch-edit.ts';
import {
  DisabledCheck,
  Group,
  HatchEditGradientPage,
  HatchEditHatchPage,
  Row,
  pendingLabel,
} from './HatchEditTabPages.tsx';
import { HatchGapToleranceField } from './HatchGapToleranceField.tsx';
import './hatch-edit-dialog.css';

export interface HatchEditDialogProps {
  readonly onClose: () => void;
}

type HatchEditTab = 'hatch' | 'gradient';

const STYLES: readonly HatchEditStyle[] = Object.freeze(['NORMAL', 'OUTER', 'IGNORE']);
const STYLE_LABELS: Readonly<Record<HatchEditStyle, string>> = Object.freeze({
  NORMAL: 'ribbon.hatch.create.island_normal',
  OUTER: 'ribbon.hatch.create.island_outer',
  IGNORE: 'ribbon.hatch.create.island_ignore',
});

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

/** Keep Tab inside the modal card; Shift+Tab from the first control wraps. */
function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void {
  if (node === null) return;
  const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
    .filter(element => element.getClientRects().length > 0);
  const first = focusable[0];
  if (first === undefined) {
    event.preventDefault();
    event.stopPropagation();
    node.focus();
    return;
  }
  const last = focusable[focusable.length - 1] ?? first;
  const active = document.activeElement;
  const inside = active !== null && active !== node && node.contains(active);
  if (event.shiftKey && (!inside || active === first)) {
    event.preventDefault();
    event.stopPropagation();
    last.focus({ preventScroll: true });
  } else if (!event.shiftKey && (!inside || active === last)) {
    event.preventDefault();
    event.stopPropagation();
    first.focus({ preventScroll: true });
  }
}

/** The stored colour/opacity note, shown when the command cannot write it. */
function storedNoteKey(edit: CadHatchEditStatus): string | null {
  if (edit.color.mode === 'byblock') return 'hatch_edit.color.byblock_note';
  if (edit.color.mode === 'explicit' && edit.color.aci === null) return 'hatch_edit.color.truecolour_note';
  return null;
}

export function HatchEditDialog({ onClose }: HatchEditDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const edit = hatchEditStatusOf(shell.status);
  const [draft, setDraft] = useState<HatchEditDraft | null>(null);
  const [seedId, setSeedId] = useState<string | null>(null);
  const [tab, setTab] = useState<HatchEditTab>('hatch');
  const [moreOpen, setMoreOpen] = useState(false);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const firstRef = useRef<HTMLInputElement | null>(null);
  const dialogRef = useRef<HTMLElement | null>(null);
  const dialogLoading = Boolean(shell.status?.loading);
  const hasDocument = Boolean(shell.status?.documentLabel) && !dialogLoading;
  const unavailable = t(HATCH_EDIT_UNAVAILABLE_KEY);
  const busyTitle = busy ? t('linux.busy') : undefined;

  // A write in flight keeps the dialog open: fields and the footer actions are
  // disabled while busy, so Escape, the backdrop and Close/Cancel share the
  // same lock instead of dismissing the dialog behind it.
  function requestClose(): void {
    if (busy) return;
    onClose();
  }

  // Closing returns focus to the opener when it is still connected.
  useEffect(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    return () => {
      if (previous === null || !document.contains(previous)) return;
      try {
        previous.focus({ preventScroll: true });
      } catch {
        // The opener may have unmounted with its owner.
      }
    };
  }, []);

  // The draft reseeds when the dialog opens on a different hatch (or the host
  // reports a new stored state for the first time); a write the user made is
  // kept afterwards so OK does not snap the fields back to a stale snapshot.
  useEffect(() => {
    if (edit === null) {
      setSeedId(null);
      setDraft(null);
      return;
    }
    if (edit.entityId === seedId) return;
    setSeedId(edit.entityId);
    setDraft(hatchEditDraftFrom(edit));
    setTab(edit.fill === 'gradient' ? 'gradient' : 'hatch');
    setMoreOpen(false);
    setError(null);
    setNotice(null);
  }, [edit?.entityId, seedId]);

  useEffect(() => {
    if (edit === null) return;
    const target = firstRef.current;
    if (target !== null && !target.disabled) target.focus({ preventScroll: true });
    else dialogRef.current?.focus({ preventScroll: true });
  }, [edit?.entityId]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Tab') {
        trapTabKey(event, dialogRef.current);
        return;
      }
      if (event.key !== 'Escape') return;
      // A typed gap-tolerance draft belongs to the field: its own key handler
      // cancels the draft instead of closing the dialog.
      if (event.target instanceof HTMLElement
        && event.target.closest('[data-hatch-gap-input]') !== null) return;
      event.preventDefault();
      event.stopPropagation();
      requestClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [busy, onClose]);

  const values = draft ?? (edit ? hatchEditDraftFrom(edit) : null);
  const plan = edit !== null && values !== null ? hatchEditPlan(edit, values) : null;
  const problems = plan?.problems ?? [];
  const disabled = busy || !hasDocument || edit === null || problems.length > 0;

  // A pattern fill that stays a pattern this apply: switching the fill variant
  // on the Gradient page makes the pattern-only fields inert (the plan skips
  // them, mirroring the host's refusal of ANGLE/SCALE/PATTERN/ORIGIN on a
  // solid/gradient fill).
  const targetPattern = edit !== null && values !== null
    && edit.fill === 'pattern' && values.fill === 'keep';
  const patternTitle = edit !== null && edit.fill === 'pattern' && !targetPattern
    ? unavailable
    : t(HATCH_EDIT_PATTERN_ONLY_KEY);
  const originAvailable = hatchEditOriginAvailable(edit)
    && values !== null && values.fill === 'keep';
  const originTitle = originAvailable
    ? ''
    : edit !== null && edit.fill === 'pattern'
      ? unavailable
      : t(HATCH_EDIT_PATTERN_ONLY_KEY);
  const recreateAvailable = edit !== null && hatchEditCanRecreate(edit);
  const separateAvailable = edit !== null && hatchEditCanSeparate(edit);
  const associationAvailable = edit !== null && edit.associative;
  const recreateTitle = busy
    ? busyTitle
    : !hasDocument
      ? t('hatch_edit.no_document')
      : !recreateAvailable
        ? unavailable
        : undefined;
  const separateTitle = busy
    ? busyTitle
    : !hasDocument
      ? t('hatch_edit.no_document')
      : !separateAvailable
        ? unavailable
        : undefined;
  const associationTitle = busy
    ? busyTitle
    : !hasDocument
      ? t('hatch_edit.no_document')
      : associationAvailable
        ? t('hatch_edit.disassociate')
        : t('hatch_edit.associate.hint');
  const okTitle = busy
    ? busyTitle
    : !hasDocument
      ? t('hatch_edit.no_document')
      : edit === null
        ? t('hatch_edit.no_selection')
        : problems.length > 0
          ? t(problems[0].key)
          : undefined;

  function update(patch: Partial<HatchEditDraft>) {
    if (values === null) return;
    setDraft({ ...values, ...patch });
    setError(null);
    setNotice(null);
  }

  function tabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>) {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    event.preventDefault();
    const next: HatchEditTab = tab === 'hatch' ? 'gradient' : 'hatch';
    setTab(next);
    const target = event.currentTarget.parentElement?.querySelector<HTMLButtonElement>(
      `[data-tab="${next}"]`,
    );
    target?.focus();
  }

  async function submit() {
    if (!hasDocument || edit === null || values === null || busy) return;
    const next = hatchEditPlan(edit, values);
    if (next.problems.length > 0) {
      setError(t(next.problems[0].key));
      return;
    }
    if (next.lines.length === 0) {
      onClose();
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    let done = 0;
    for (const line of next.lines) {
      try {
        await shell.submitCommand(line);
        done += 1;
      } catch (reason) {
        setBusy(false);
        setError(done === 0
          ? t('hatch_edit.error.failed', { line, reason: reasonText(reason) })
          : t('hatch_edit.error.partial', { done, total: next.lines.length, line, reason: reasonText(reason) }));
        return;
      }
    }
    setBusy(false);
    onClose();
  }

  async function runAction(line: string, available: boolean) {
    if (!available || edit === null || busy || !hasDocument) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      await shell.submitCommand(line);
    } catch (reason) {
      setBusy(false);
      setError(t('hatch_edit.error.failed', { line, reason: reasonText(reason) }));
      return;
    }
    setBusy(false);
    setNotice(t('hatch_edit.applied', { count: 1 }));
  }

  function disassociate() {
    if (edit === null || !edit.associative) return;
    void runAction(HATCH_EDIT_ASSOCIATION.disassociate, true);
  }

  const colorDraft: HatchEditColorDraft = values?.color ?? { kind: 'keep' };
  const aci = colorDraft.kind === 'aci' ? colorDraft.aci : (edit?.color.aci ?? 1);
  const transparencyDraft: HatchEditTransparencyDraft = values?.transparency ?? { kind: 'keep' };
  const percent = transparencyDraft.kind === 'percent'
    ? transparencyDraft.percent
    : Math.min(90, Math.max(0, edit?.transparency.percent ?? 50));
  const keepColor = colorDraft.kind === 'keep';
  const keepTransparency = transparencyDraft.kind === 'keep';
  const storedColor = edit?.color.mode === 'explicit' && edit.color.rgb !== null
    ? `rgb(${edit.color.rgb[0]}, ${edit.color.rgb[1]}, ${edit.color.rgb[2]})`
    : 'transparent';
  const note = edit === null ? null : storedNoteKey(edit);
  const targetText = edit === null
    ? ''
    : t('hatch_edit.target', { id: edit.entityId, loops: edit.loopCount });
  const effectiveFill = values === null
    ? null
    : values.fill === 'keep'
      ? (edit?.fill ?? null)
      : values.fill;

  return createPortal(
    <div
      className="hatch-edit__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
      onKeyDown={event => event.stopPropagation()}
    >
      <section
        ref={dialogRef}
        className="hatch-edit"
        role="dialog"
        aria-modal="true"
        aria-labelledby="hatch-edit-heading"
        aria-busy={busy || undefined}
        tabIndex={-1}
      >
        <header className="hatch-edit__head">
          <h2 id="hatch-edit-heading"><Icon name="hatch" size={15} />{t('hatch_edit.title')}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('dialog.options.close')}
            title={busy ? t('linux.busy') : t('dialog.options.close')}
            disabled={busy}
            onClick={requestClose}
          />
        </header>
        <form
          className="hatch-edit__form"
          onSubmit={event => { event.preventDefault(); void submit(); }}
        >
          {edit !== null && values !== null ? (
            <>
              <div className="hatch-edit__tabs" role="tablist" aria-label={t('hatch_edit.tabs')}>
                {(['hatch', 'gradient'] as const).map(entry => {
                  const selected = tab === entry;
                  return (
                    <button
                      key={entry}
                      type="button"
                      role="tab"
                      id={`hatch-edit-tab-${entry}`}
                      data-tab={entry}
                      aria-selected={selected}
                      aria-controls={`hatch-edit-panel-${entry}`}
                      tabIndex={selected ? 0 : -1}
                      className={['hatch-edit__tab', selected ? 'is-active' : ''].filter(Boolean).join(' ')}
                      onClick={() => setTab(entry)}
                      onKeyDown={tabKeyDown}
                    >
                      {t(entry === 'hatch' ? 'hatch_edit.tab.hatch' : 'hatch_edit.tab.gradient')}
                    </button>
                  );
                })}
              </div>
              <div className="hatch-edit__target">
                <Icon name="hatch" size={16} />
                <div className="hatch-edit__target-text">
                  <strong>{t(`hatch_edit.fill.${edit.fill}`)}</strong>
                  <span title={targetText}>{targetText}</span>
                </div>
              </div>
            </>
          ) : null}
          <div className="hatch-edit__body">
            {!hasDocument ? (
              <p className="hatch-edit__notice" role="status">
                {t(dialogLoading ? 'field.loading' : 'hatch_edit.no_document')}
              </p>
            ) : edit === null || values === null ? (
              <p className="hatch-edit__notice" role="status">{t('hatch_edit.no_selection')}</p>
            ) : (
              <div className="hatch-edit__layout">
                <div
                  className="hatch-edit__left"
                  role="tabpanel"
                  id={`hatch-edit-panel-${tab}`}
                  aria-labelledby={`hatch-edit-tab-${tab}`}
                >
                  {tab === 'hatch' ? (
                    <HatchEditHatchPage
                      t={t}
                      values={values}
                      busy={busy}
                      hasDocument={hasDocument}
                      unavailable={unavailable}
                      targetPattern={targetPattern}
                      patternTitle={patternTitle}
                      originAvailable={originAvailable}
                      originTitle={originTitle}
                      colorDraft={colorDraft}
                      aci={aci}
                      storedColor={storedColor}
                      keepColor={keepColor}
                      update={update}
                      firstRef={firstRef}
                    />
                  ) : (
                    <HatchEditGradientPage
                      t={t}
                      edit={edit}
                      busy={busy}
                      hasDocument={hasDocument}
                      unavailable={unavailable}
                      effectiveFill={effectiveFill}
                      update={update}
                    />
                  )}
                </div>

                <aside className="hatch-edit__right">
                  <Group title={t('ribbon.panel.hatch_boundaries')}>
                    <div className="hatch-edit__actions">
                      <Button
                        type="button"
                        size="xs"
                        icon="hatch"
                        iconSize={14}
                        disabled
                        title={unavailable}
                        data-pending="true"
                      >
                        {t(pendingLabel('pickPoints'))}
                      </Button>
                      <Button
                        type="button"
                        size="xs"
                        icon="hatch"
                        iconSize={14}
                        disabled
                        title={unavailable}
                        data-pending="true"
                      >
                        {t(pendingLabel('selectObjects'))}
                      </Button>
                      <Button
                        type="button"
                        size="xs"
                        icon="hatch"
                        iconSize={14}
                        disabled
                        title={unavailable}
                        data-pending="true"
                      >
                        {t(pendingLabel('removeBoundaries'))}
                      </Button>
                      <Button
                        type="button"
                        size="xs"
                        icon="hatch"
                        iconSize={14}
                        disabled={busy || !hasDocument || !recreateAvailable}
                        title={recreateTitle}
                        onClick={() => {
                          void runAction(HATCH_EDIT_ACTIONS.recreateBoundary, recreateAvailable);
                        }}
                      >
                        {t('hatch_edit.boundary.recreate')}
                      </Button>
                      <Button
                        type="button"
                        size="xs"
                        icon="hatch"
                        iconSize={14}
                        disabled
                        title={unavailable}
                        data-pending="true"
                      >
                        {t(pendingLabel('selectBoundaryObjects'))}
                      </Button>
                    </div>
                  </Group>

                  <Group title={t('ribbon.panel.hatch_options')}>
                    <DisabledCheck label={t('ribbon.hatch.create.annotative')} title={unavailable} />
                    <label
                      className="hatch-edit__check"
                      title={associationTitle}
                    >
                      <input
                        type="checkbox"
                        checked={edit.associative}
                        disabled={busy || !hasDocument || !associationAvailable}
                        aria-label={t('hatch_edit.field.associative')}
                        onChange={() => disassociate()}
                      />
                      <span>{t('hatch_edit.field.associative')}</span>
                    </label>
                    <Button
                      type="button"
                      size="xs"
                      icon="hatch"
                      iconSize={14}
                      disabled={busy || !hasDocument || !separateAvailable}
                      title={separateTitle}
                      onClick={() => {
                        void runAction(HATCH_EDIT_ACTIONS.separate, separateAvailable);
                      }}
                    >
                      {t('ribbon.hatch.edit.separate')}
                    </Button>
                    <Row label={t('ribbon.hatch.edit.draw_order')}>
                      <select
                        className="hatch-edit__select"
                        value={values.drawOrder}
                        disabled={busy || !hasDocument}
                        aria-label={t('ribbon.hatch.edit.draw_order')}
                        onChange={event => update({
                          drawOrder: event.target.value as HatchEditDraft['drawOrder'],
                        })}
                      >
                        <option value="keep">{t('hatch_edit.draw_order.keep')}</option>
                        <option value="front">{t('hatch_edit.draw_order.front')}</option>
                        <option value="behind">{t('ribbon.hatch.create.send_to_back')}</option>
                        <option value="boundary" disabled title={unavailable}>
                          {`${t(pendingLabel('drawOrderBoundary'))} (${unavailable})`}
                        </option>
                      </select>
                    </Row>
                    <Row label={t('hatch_edit.field.layer')}>
                      <input
                        className="hatch-edit__input"
                        type="text"
                        value={values.layer}
                        disabled={busy || !hasDocument}
                        aria-label={t('hatch_edit.field.layer')}
                        onChange={event => update({ layer: event.target.value })}
                      />
                    </Row>
                    <Row label={t('hatch_edit.field.transparency')}>
                      <select
                        className="hatch-edit__select"
                        value={transparencyDraft.kind === 'keep' ? 'keep' : transparencyDraft.kind}
                        disabled={busy || !hasDocument}
                        aria-label={t('hatch_edit.field.transparency')}
                        onChange={event => {
                          const next = event.target.value;
                          if (next === 'bylayer') update({ transparency: { kind: 'bylayer' } });
                          else if (next === 'percent') update({ transparency: { kind: 'percent', percent } });
                          else update({ transparency: { kind: 'keep' } });
                        }}
                      >
                        <option value="bylayer">{t('hatch_edit.transparency.bylayer')}</option>
                        <option value="percent">{t('hatch_edit.transparency.percent')}</option>
                        {keepTransparency
                          ? <option value="keep">{t('hatch_edit.transparency.keep_stored')}</option>
                          : null}
                      </select>
                      <input
                        className="hatch-edit__input hatch-edit__number"
                        type="number"
                        min={0}
                        max={90}
                        step={1}
                        value={percent}
                        disabled={busy || !hasDocument || transparencyDraft.kind !== 'percent'}
                        aria-label={t('hatch_edit.transparency.percent')}
                        onChange={event => {
                          const parsed = Number(event.target.value);
                          update({
                            transparency: {
                              kind: 'percent',
                              percent: Number.isFinite(parsed) ? Math.round(parsed) : percent,
                            },
                          });
                        }}
                      />
                      <span className="hatch-edit__unit">%</span>
                    </Row>
                    <Button
                      type="button"
                      size="xs"
                      icon="properties"
                      iconSize={14}
                      disabled
                      title={unavailable}
                      data-pending="true"
                    >
                      {t(pendingLabel('inheritProperties'))}
                    </Button>
                  </Group>

                  {moreOpen ? (
                    <Group title={t('hatch_edit.more_options')}>
                      <Row label={t('ribbon.hatch.create.island_detection')}>
                        <select
                          className="hatch-edit__select"
                          value={values.style}
                          disabled={busy || !hasDocument}
                          aria-label={t('ribbon.hatch.create.island_detection')}
                          onChange={event => update({ style: event.target.value as HatchEditStyle })}
                        >
                          {STYLES.map(style => (
                            <option key={style} value={style}>{t(STYLE_LABELS[style])}</option>
                          ))}
                        </select>
                      </Row>
                      <DisabledCheck
                        label={t(pendingLabel('boundaryRetention'))}
                        title={unavailable}
                      />
                      <Row label={t('ribbon.hatch.create.gap_tolerance')}>
                        <HatchGapToleranceField disabled={busy || !hasDocument} />
                      </Row>
                      <Row label={t(pendingLabel('boundarySet'))}>
                        <select
                          className="hatch-edit__select"
                          disabled
                          title={unavailable}
                          aria-label={t(pendingLabel('boundarySet'))}
                          data-pending="true"
                        >
                          <option>{unavailable}</option>
                        </select>
                      </Row>
                    </Group>
                  ) : null}
                </aside>
              </div>
            )}
            {note !== null ? <p className="hatch-edit__stored-note">{t(note)}</p> : null}
            {problems.length > 0 ? (
              <p className="hatch-edit__error" role="alert">{t(problems[0].key)}</p>
            ) : null}
            {error !== null ? <p className="hatch-edit__error" role="alert">{error}</p> : null}
            {busy ? (
              <p className="hatch-edit__notice" role="status">{t('layers.states.busy')}</p>
            ) : null}
            {notice !== null ? <p className="hatch-edit__notice" role="status">{notice}</p> : null}
          </div>
          <footer className="hatch-edit__footer">
            <Button
              type="button"
              size="xs"
              disabled
              title={unavailable}
              data-pending="true"
            >
              {t('hatch_edit.preview')}
            </Button>
            <span className="hatch-edit__spacer" />
            <Button
              type="submit"
              variant="solid"
              icon="check"
              iconSize={14}
              disabled={disabled}
              title={okTitle}
              aria-busy={busy || undefined}
            >
              {t('dialog.options.ok')}
            </Button>
            <Button
              type="button"
              disabled={busy}
              title={busy ? t('linux.busy') : undefined}
              onClick={requestClose}
            >
              {t('dialog.options.cancel')}
            </Button>
            <Button type="button" disabled data-pending="true" title={t('dialog.options.help_pending')}>
              {t('dialog.options.help')}
            </Button>
            <IconButton
              icon={moreOpen ? 'chevronDown' : 'chevronRight'}
              size="xs"
              label={t('hatch_edit.more_options')}
              title={busy ? t('linux.busy') : t('hatch_edit.more_options')}
              pressed={moreOpen}
              disabled={busy || edit === null || !hasDocument}
              onClick={() => setMoreOpen(open => !open)}
            />
          </footer>
        </form>
      </section>
    </div>,
    document.body,
  );
}
