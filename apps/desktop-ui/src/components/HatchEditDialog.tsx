// The Hatch Edit dialog (bare `HATCHEDIT`), a chrome-local surface.
//
// The host stays the authority for everything this dialog does:
//
//   * the fields are seeded from the additive `cad_status.hatchEdit` block (the
//     stored state of the one selected hatch) and never from a local mirror;
//   * `OK`/`Apply` assemble real `HATCHEDIT <option>` lines through the same
//     funnel every other write uses (`shell.submitCommand`), one option per line
//     because that is the grammar the host implements, and a host refusal is
//     shown verbatim (`hatchedit.*`) instead of being folded into a generic
//     failure;
//   * `Cancel` closes, `Help` is the shared pending sentence.
//
// Real vs pending follows `HATCH_EDIT_FIELDS`/`HATCH_EDIT_PENDING` in
// `cad/hatch-edit.ts`: a control with a real command is live, and a control this
// build cannot write is disabled with the sentence that says why (a gradient
// ramp/shift, a custom `.pat` path from a file picker, the boundary edits that
// take other selected objects as input, annotativeness, a pattern preview and
// inherited properties). The association row is real: a stored association is
// cleared with `HATCHEDIT DISASSOCIATE`; associating needs the hatch plus its
// boundary objects selected and is pointed at as the typed `HATCHEDIT ASSOCIATE`
// form (the dialog edits one hatch and never infers its boundaries).
//
// A line that the grammar cannot express (a pattern name with spaces, a
// non-positive scale, a colour outside `1..=255`) is refused **here**, before any
// write, so a draft never half-applies. When a later line of a multi-line apply
// is refused by the host, the message says how many lines already landed.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { aciHex } from '../color/aci-palette.ts';
import {
  HATCH_EDIT_ASSOCIATION,
  HATCH_EDIT_FIELDS,
  HATCH_EDIT_PENDING,
  hatchEditDraftFrom,
  hatchEditFieldState,
  hatchEditPlan,
  hatchEditStatusOf,
} from '../cad/hatch-edit.ts';
import type {
  CadHatchEditStatus,
  HatchEditColorDraft,
  HatchEditDraft,
  HatchEditPatternType,
  HatchEditStyle,
  HatchEditTransparencyDraft,
} from '../cad/hatch-edit.ts';
import './hatch-edit-dialog.css';

export interface HatchEditDialogProps {
  readonly onClose: () => void;
}

const PATTERN_TYPES: readonly HatchEditPatternType[] = Object.freeze(['USER', 'PREDEFINED', 'CUSTOM']);
const PATTERN_TYPE_LABELS: Readonly<Record<HatchEditPatternType, string>> = Object.freeze({
  USER: 'hatch_edit.pattern_type.user',
  PREDEFINED: 'hatch_edit.pattern_type.predefined',
  CUSTOM: 'hatch_edit.pattern_type.custom',
});
const STYLES: readonly HatchEditStyle[] = Object.freeze(['NORMAL', 'OUTER', 'IGNORE']);
const STYLE_LABELS: Readonly<Record<HatchEditStyle, string>> = Object.freeze({
  NORMAL: 'ribbon.hatch.create.island_normal',
  OUTER: 'ribbon.hatch.create.island_outer',
  IGNORE: 'ribbon.hatch.create.island_ignore',
});

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

/** One labelled row: the official dialog keeps a fixed label column. */
function Row({ label, children }: { readonly label: string; readonly children: React.ReactNode }) {
  return (
    <div className="hatch-edit__row">
      <span className="hatch-edit__label">{label}</span>
      <div className="hatch-edit__control">{children}</div>
    </div>
  );
}

/** The stored colour/opacity sentence, shown when the command cannot write it. */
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
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const firstRef = useRef<HTMLInputElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  // The draft reseeds when the dialog opens on a different hatch (or the host
  // reports a new stored state for the first time); a write the user made is
  // kept afterwards so Apply does not snap the fields back to a stale snapshot.
  useEffect(() => {
    if (edit === null) {
      setSeedId(null);
      setDraft(null);
      return;
    }
    if (edit.entityId === seedId) return;
    setSeedId(edit.entityId);
    setDraft(hatchEditDraftFrom(edit));
    setError(null);
    setNotice(null);
  }, [edit?.entityId, seedId]);

  useEffect(() => {
    if (edit !== null) firstRef.current?.focus?.({ preventScroll: true });
  }, [edit?.entityId]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  const values = draft ?? (edit ? hatchEditDraftFrom(edit) : null);
  const plan = edit !== null && values !== null ? hatchEditPlan(edit, values) : null;
  const problems = plan?.problems ?? [];
  // The one authority for "this field applies to a pattern fill only" is the
  // model's field table, so the dialog cannot disagree with the assembly rules.
  const patternOnly = edit !== null && hatchEditFieldState(edit, 'angle') === 'patternOnly';
  const disabled = busy || !hasDocument || edit === null || problems.length > 0;

  function update(patch: Partial<HatchEditDraft>) {
    if (values === null) return;
    setDraft({ ...values, ...patch });
    setError(null);
    setNotice(null);
  }

  async function submit(closeAfter: boolean) {
    if (edit === null || values === null || busy) return;
    const next = hatchEditPlan(edit, values);
    if (next.problems.length > 0) {
      setError(t(next.problems[0].key));
      return;
    }
    if (next.lines.length === 0) {
      setNotice(t('hatch_edit.unchanged'));
      if (closeAfter) onClose();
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
    if (closeAfter) {
      onClose();
      return;
    }
    setNotice(t('hatch_edit.applied', { count: done }));
  }

  async function disassociate() {
    if (edit === null || busy || !edit.associative) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      await shell.submitCommand(HATCH_EDIT_ASSOCIATION.disassociate);
    } catch (reason) {
      setBusy(false);
      setError(t('hatch_edit.error.failed', {
        line: HATCH_EDIT_ASSOCIATION.disassociate,
        reason: reasonText(reason),
      }));
      return;
    }
    setBusy(false);
    setNotice(t('hatch_edit.applied', { count: 1 }));
  }

  const colorDraft: HatchEditColorDraft = values?.color ?? { kind: 'keep' };
  const aci = colorDraft.kind === 'aci' ? colorDraft.aci : (edit?.color.aci ?? 1);
  const transparencyDraft: HatchEditTransparencyDraft = values?.transparency ?? { kind: 'keep' };
  const percent = transparencyDraft.kind === 'percent'
    ? transparencyDraft.percent
    : (edit?.transparency.percent ?? 50);
  const keepColor = colorDraft.kind === 'keep';
  const keepTransparency = transparencyDraft.kind === 'keep';
  const storedColor = edit?.color.mode === 'explicit' && edit.color.rgb !== null
    ? `rgb(${edit.color.rgb[0]}, ${edit.color.rgb[1]}, ${edit.color.rgb[2]})`
    : 'transparent';
  const note = edit === null ? null : storedNoteKey(edit);

  return createPortal(
    <div
      className="hatch-edit__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section className="hatch-edit" role="dialog" aria-modal="true" aria-labelledby="hatch-edit-heading">
        <header className="hatch-edit__head">
          <h2 id="hatch-edit-heading"><Icon name="hatch" size={15} />{t('hatch_edit.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <form
          className="hatch-edit__form"
          onSubmit={event => { event.preventDefault(); void submit(true); }}
        >
          <div className="hatch-edit__body">
            <p className="hatch-edit__hint">{t('hatch_edit.hint')}</p>
            {!hasDocument ? (
              <p className="hatch-edit__notice" role="status">{t('hatch_edit.no_document')}</p>
            ) : edit === null || values === null ? (
              <p className="hatch-edit__notice" role="status">{t('hatch_edit.no_selection')}</p>
            ) : (
              <div className="hatch-edit__layout">
                <div className="hatch-edit__left">
                  <div className="hatch-edit__target">
                    <Icon name="hatch" size={18} />
                    <div className="hatch-edit__target-text">
                      <strong>{t(`hatch_edit.fill.${edit.fill}`)}</strong>
                      <span>{t('hatch_edit.target', { id: edit.entityId, loops: edit.loopCount })}</span>
                    </div>
                  </div>

                  <Row label={t('hatch_edit.field.pattern_type')}>
                    <select
                      className="hatch-edit__select"
                      value={values.patternType}
                      disabled={busy || !hasDocument}
                      aria-label={t('hatch_edit.field.pattern_type')}
                      onChange={event => update({ patternType: event.target.value as HatchEditPatternType })}
                    >
                      {PATTERN_TYPES.map(type => (
                        <option key={type} value={type}>{t(PATTERN_TYPE_LABELS[type])}</option>
                      ))}
                    </select>
                  </Row>

                  <Row label={t('hatch_edit.field.pattern')}>
                    <input
                      ref={firstRef}
                      className="hatch-edit__input"
                      type="text"
                      value={values.pattern}
                      disabled={busy || !hasDocument || patternOnly}
                      placeholder={t('hatch_edit.pattern_placeholder')}
                      aria-label={t('hatch_edit.field.pattern')}
                      onChange={event => update({ pattern: event.target.value })}
                    />
                  </Row>

                  <Row label={t('hatch_edit.field.angle')}>
                    <input
                      className="hatch-edit__input hatch-edit__number"
                      type="number"
                      step="any"
                      value={values.angle}
                      disabled={busy || !hasDocument || patternOnly}
                      aria-label={t('hatch_edit.field.angle')}
                      onChange={event => update({ angle: event.target.value })}
                    />
                  </Row>

                  <Row label={t('hatch_edit.field.scale')}>
                    <input
                      className="hatch-edit__input hatch-edit__number"
                      type="number"
                      step="any"
                      min="0"
                      value={values.scale}
                      disabled={busy || !hasDocument || patternOnly}
                      aria-label={t('hatch_edit.field.scale')}
                      onChange={event => update({ scale: event.target.value })}
                    />
                  </Row>

                  <Row label={t('hatch_edit.field.color')}>
                    <select
                      className="hatch-edit__select"
                      value={colorDraft.kind === 'keep' ? 'keep' : colorDraft.kind}
                      disabled={busy || !hasDocument}
                      aria-label={t('hatch_edit.field.color')}
                      onChange={event => {
                        const next = event.target.value;
                        if (next === 'bylayer') update({ color: { kind: 'bylayer' } });
                        else if (next === 'aci') update({ color: { kind: 'aci', aci } });
                        else update({ color: { kind: 'keep' } });
                      }}
                    >
                      <option value="bylayer">{t('hatch_edit.color.bylayer')}</option>
                      <option value="aci">{t('hatch_edit.color.aci')}</option>
                      {keepColor ? <option value="keep">{t('hatch_edit.color.keep_stored')}</option> : null}
                    </select>
                    <input
                      className="hatch-edit__input hatch-edit__number"
                      type="number"
                      min={1}
                      max={255}
                      step={1}
                      value={aci}
                      disabled={busy || !hasDocument || colorDraft.kind !== 'aci'}
                      aria-label={t('hatch_edit.color.aci')}
                      onChange={event => {
                        const parsed = Number(event.target.value);
                        update({
                          color: {
                            kind: 'aci',
                            aci: Number.isFinite(parsed) ? Math.round(parsed) : aci,
                          },
                        });
                      }}
                    />
                    <span
                      className="hatch-edit__swatch"
                      aria-hidden="true"
                      style={{
                        background: colorDraft.kind === 'bylayer'
                          ? 'transparent'
                          : colorDraft.kind === 'aci'
                            ? (aciHex(colorDraft.aci) ?? 'transparent')
                            : storedColor,
                      }}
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

                  <Row label={t('hatch_edit.field.style')}>
                    <select
                      className="hatch-edit__select"
                      value={values.style}
                      disabled={busy || !hasDocument}
                      aria-label={t('hatch_edit.field.style')}
                      onChange={event => update({ style: event.target.value as HatchEditStyle })}
                    >
                      {STYLES.map(style => (
                        <option key={style} value={style}>{t(STYLE_LABELS[style])}</option>
                      ))}
                    </select>
                  </Row>

                  <Row label={t('hatch_edit.field.associative')}>
                    <span className="hatch-edit__associative-state">
                      {t(edit.associative
                        ? 'hatch_edit.associative.yes'
                        : 'hatch_edit.associative.no')}
                    </span>
                    {edit.associative ? (
                      <Button
                        type="button"
                        size="xs"
                        disabled={busy || !hasDocument}
                        onClick={() => { void disassociate(); }}
                      >
                        {t('hatch_edit.disassociate')}
                      </Button>
                    ) : (
                      <span className="hatch-edit__associative-hint">
                        {t('hatch_edit.associate.hint')}
                      </span>
                    )}
                  </Row>

                  {patternOnly ? (
                    <p className="hatch-edit__pattern-only" data-pending="true">
                      {t('hatch_edit.pattern_only_reason')}
                    </p>
                  ) : null}
                  {note !== null ? <p className="hatch-edit__stored-note">{t(note)}</p> : null}
                  <p className="hatch-edit__real">
                    {t('hatch_edit.real_fields', {
                      options: HATCH_EDIT_FIELDS.map(field => field.option).join(', '),
                    })}
                  </p>
                </div>

                <aside className="hatch-edit__right">
                  <section
                    className="hatch-edit__preview"
                    data-pending="true"
                    aria-disabled="true"
                    aria-label={t('hatch_edit.pending.preview')}
                  >
                    <h3 className="hatch-edit__preview-title">{t('hatch_edit.pending.preview')}</h3>
                    <div className="hatch-edit__preview-box">
                      <Icon name="hatch" size={28} />
                      <span>{t('hatch_edit.pending.preview.reason')}</span>
                    </div>
                  </section>
                  <ul className="hatch-edit__pending-list">
                    {HATCH_EDIT_PENDING.filter(row => row.id !== 'preview').map(row => (
                      <li key={row.id} className="hatch-edit__pending-row" data-pending="true">
                        <span className="hatch-edit__pending-label">{t(row.labelKey)}</span>
                        <span className="hatch-edit__pending-reason">{t(row.reasonKey)}</span>
                      </li>
                    ))}
                  </ul>
                  {edit.gradient !== null ? (
                    <p className="hatch-edit__gradient">
                      {t('hatch_edit.gradient_stored', {
                        name: edit.gradient.name,
                        mode: t(edit.gradient.twoColor
                          ? 'hatch_edit.gradient.two_color'
                          : 'hatch_edit.gradient.single_color'),
                      })}
                    </p>
                  ) : null}
                </aside>
              </div>
            )}
            {problems.length > 0 ? (
              <p className="hatch-edit__error" role="alert">{t(problems[0].key)}</p>
            ) : null}
            {error !== null ? <p className="hatch-edit__error" role="alert">{error}</p> : null}
            {notice !== null ? <p className="hatch-edit__notice" role="status">{notice}</p> : null}
          </div>
          <footer className="hatch-edit__footer">
            <Button
              type="button"
              size="xs"
              disabled={disabled}
              aria-busy={busy || undefined}
              onClick={() => { void submit(false); }}
            >
              {t('dialog.options.apply')}
            </Button>
            <span className="hatch-edit__spacer" />
            <Button type="submit" variant="solid" icon="check" iconSize={14} disabled={disabled}>
              {t('dialog.options.ok')}
            </Button>
            <Button type="button" onClick={onClose}>{t('dialog.options.cancel')}</Button>
            <Button type="button" disabled data-pending="true" title={t('dialog.options.help_pending')}>
              {t('dialog.options.help')}
            </Button>
          </footer>
        </form>
      </section>
    </div>,
    document.body,
  );
}
