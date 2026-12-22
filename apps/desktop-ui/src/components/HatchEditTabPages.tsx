// The Hatch Edit dialog's two left-hand pages (Hatch and Gradient) and the
// small group/row pieces they share with the dialog shell.
//
// The pages are presentation only: every value comes from the dialog's draft
// (seeded from `cad_status.hatchEdit`), every real edit goes back through the
// dialog's `update`, and every control this build cannot write is disabled
// with the one short neutral tooltip. No pattern preview, gradient ramp or
// colour band is drawn.
import React from 'react';
import { Button } from './primitives.tsx';
import { aciHex } from '../color/aci-palette.ts';
import { HATCH_EDIT_PENDING } from '../cad/hatch-edit.ts';
import type {
  CadHatchEditStatus,
  HatchEditColorDraft,
  HatchEditDraft,
  HatchEditPatternType,
} from '../cad/hatch-edit.ts';
import type { Translator } from '../i18n.ts';

const PATTERN_TYPES: readonly HatchEditPatternType[] = Object.freeze(['USER', 'PREDEFINED', 'CUSTOM']);
const PATTERN_TYPE_LABELS: Readonly<Record<HatchEditPatternType, string>> = Object.freeze({
  USER: 'hatch_edit.pattern_type.user',
  PREDEFINED: 'hatch_edit.pattern_type.predefined',
  CUSTOM: 'hatch_edit.pattern_type.custom',
});

/** The label key of one unwritable control (from the one pending table). */
export function pendingLabel(id: string): string {
  return HATCH_EDIT_PENDING.find(row => row.id === id)?.labelKey ?? '';
}

/** One labelled row: the reference dialog keeps a fixed label column. */
export function Row({ label, children }: { readonly label: string; readonly children: React.ReactNode }) {
  return (
    <div className="hatch-edit__row">
      <span className="hatch-edit__label">{label}</span>
      <div className="hatch-edit__control">{children}</div>
    </div>
  );
}

/** One group box with a legend, matching the reference groups. */
export function Group({
  title,
  children,
}: {
  readonly title: string;
  readonly children: React.ReactNode;
}) {
  return (
    <fieldset className="hatch-edit__group">
      <legend>{title}</legend>
      <div className="hatch-edit__group-body">{children}</div>
    </fieldset>
  );
}

/** One disabled checkbox row with the short neutral reason as its tooltip. */
export function DisabledCheck({
  label,
  title,
}: {
  readonly label: string;
  readonly title: string;
}) {
  return (
    <label className="hatch-edit__check" title={title} data-pending="true">
      <input type="checkbox" checked={false} disabled readOnly aria-label={label} title={title} />
      <span>{label}</span>
    </label>
  );
}

/** The Hatch page's props (the dialog owns the draft and the writes). */
export interface HatchEditHatchPageProps {
  readonly t: Translator;
  readonly values: HatchEditDraft;
  readonly busy: boolean;
  readonly hasDocument: boolean;
  readonly unavailable: string;
  readonly targetPattern: boolean;
  readonly patternTitle: string;
  readonly originAvailable: boolean;
  readonly originTitle: string;
  readonly colorDraft: HatchEditColorDraft;
  readonly aci: number;
  readonly storedColor: string;
  readonly keepColor: boolean;
  readonly update: (patch: Partial<HatchEditDraft>) => void;
  readonly firstRef: React.RefObject<HTMLInputElement | null>;
}

/** The left-hand Hatch page: Type and pattern, Angle and scale, Hatch origin. */
export function HatchEditHatchPage({
  t,
  values,
  busy,
  hasDocument,
  unavailable,
  targetPattern,
  patternTitle,
  originAvailable,
  originTitle,
  colorDraft,
  aci,
  storedColor,
  keepColor,
  update,
  firstRef,
}: HatchEditHatchPageProps) {
  return (
    <>
      <Group title={t('hatch_edit.group.type_pattern')}>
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
            disabled={busy || !hasDocument || !targetPattern}
            title={targetPattern ? undefined : patternTitle}
            placeholder={t('hatch_edit.pattern_placeholder')}
            aria-label={t('hatch_edit.field.pattern')}
            onChange={event => update({ pattern: event.target.value })}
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

        <Row label={t('ribbon.hatch.create.background_color')}>
          <select
            className="hatch-edit__select"
            disabled
            title={unavailable}
            aria-label={t('ribbon.hatch.create.background_color')}
            data-pending="true"
          >
            <option>{t('hatch_edit.background.none')}</option>
          </select>
        </Row>

        <Row label={t(pendingLabel('swatch'))}>
          <span
            className="hatch-edit__swatch-placeholder"
            role="img"
            aria-label={t(pendingLabel('swatch'))}
            aria-disabled="true"
            title={unavailable}
            data-pending="true"
          />
        </Row>

        <Row label={t(pendingLabel('customPatternFile'))}>
          <select
            className="hatch-edit__select"
            disabled
            title={unavailable}
            aria-label={t(pendingLabel('customPatternFile'))}
            data-pending="true"
          >
            <option>{unavailable}</option>
          </select>
        </Row>

        {targetPattern ? null : (
          <p className="hatch-edit__pattern-only" data-pending="true">
            {patternTitle}
          </p>
        )}
      </Group>

      <Group title={t('hatch_edit.group.angle_scale')}>
        <div className="hatch-edit__pair">
          <Row label={t('hatch_edit.field.angle')}>
            <input
              className="hatch-edit__input hatch-edit__number"
              type="number"
              step="any"
              value={values.angle}
              disabled={busy || !hasDocument || !targetPattern}
              title={targetPattern ? undefined : patternTitle}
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
              disabled={busy || !hasDocument || !targetPattern}
              title={targetPattern ? undefined : patternTitle}
              aria-label={t('hatch_edit.field.scale')}
              onChange={event => update({ scale: event.target.value })}
            />
          </Row>
        </div>
        <div className="hatch-edit__checks">
          <DisabledCheck label={t('ribbon.hatch.create.double')} title={unavailable} />
          <DisabledCheck
            label={t('ribbon.hatch.create.relative_paper_space')}
            title={unavailable}
          />
        </div>
        <Row label={t(pendingLabel('spacing'))}>
          <input
            className="hatch-edit__input hatch-edit__number"
            type="text"
            value=""
            disabled
            title={unavailable}
            aria-label={t(pendingLabel('spacing'))}
            data-pending="true"
            readOnly
          />
        </Row>
        <Row label={t(pendingLabel('isoPenWidth'))}>
          <select
            className="hatch-edit__select"
            disabled
            title={unavailable}
            aria-label={t(pendingLabel('isoPenWidth'))}
            data-pending="true"
          >
            <option>{unavailable}</option>
          </select>
        </Row>
      </Group>

      <Group title={t('hatch_edit.group.origin')}>
        <div className="hatch-edit__radios" role="radiogroup" aria-label={t('hatch_edit.group.origin')}>
          <label className="hatch-edit__check">
            <input
              type="radio"
              name="hatch-edit-origin"
              checked={values.originMode === 'current'}
              disabled={busy || !hasDocument || !originAvailable}
              title={originAvailable ? undefined : originTitle}
              onChange={() => update({ originMode: 'current' })}
            />
            <span>{t('ribbon.hatch.create.use_current_origin')}</span>
          </label>
          <label className="hatch-edit__check">
            <input
              type="radio"
              name="hatch-edit-origin"
              checked={values.originMode === 'specified'}
              disabled={busy || !hasDocument || !originAvailable}
              title={originAvailable ? undefined : originTitle}
              onChange={() => update({
                originMode: 'specified',
                originX: values.originX === '' ? '0' : values.originX,
                originY: values.originY === '' ? '0' : values.originY,
              })}
            />
            <span>{t('hatch_edit.origin.specified')}</span>
          </label>
        </div>
        <Row label={t('hatch_edit.field.origin')}>
          <input
            className="hatch-edit__input hatch-edit__number"
            type="number"
            step="any"
            value={values.originX}
            disabled={busy || !hasDocument || !originAvailable || values.originMode !== 'specified'}
            title={originAvailable ? undefined : originTitle}
            aria-label={t('hatch_edit.origin.x')}
            onChange={event => update({ originX: event.target.value })}
          />
          <input
            className="hatch-edit__input hatch-edit__number"
            type="number"
            step="any"
            value={values.originY}
            disabled={busy || !hasDocument || !originAvailable || values.originMode !== 'specified'}
            title={originAvailable ? undefined : originTitle}
            aria-label={t('hatch_edit.origin.y')}
            onChange={event => update({ originY: event.target.value })}
          />
        </Row>
        <Button
          type="button"
          size="xs"
          icon="reference"
          iconSize={14}
          disabled
          title={unavailable}
          data-pending="true"
        >
          {t(pendingLabel('clickToSetOrigin'))}
        </Button>
        <DisabledCheck
          label={t(pendingLabel('defaultBoundaryExtents'))}
          title={unavailable}
        />
        <Row label={t('ribbon.hatch.create.origin_bottom_left')}>
          <select
            className="hatch-edit__select"
            disabled
            title={unavailable}
            aria-label={t('ribbon.hatch.create.origin_bottom_left')}
            data-pending="true"
          >
            <option>{t('ribbon.hatch.create.origin_bottom_left')}</option>
          </select>
        </Row>
        <DisabledCheck
          label={t('ribbon.hatch.create.store_default_origin')}
          title={unavailable}
        />
      </Group>
    </>
  );
}

/** The Gradient page's props. */
export interface HatchEditGradientPageProps {
  readonly t: Translator;
  readonly edit: CadHatchEditStatus;
  readonly busy: boolean;
  readonly hasDocument: boolean;
  readonly unavailable: string;
  readonly effectiveFill: string | null;
  readonly update: (patch: Partial<HatchEditDraft>) => void;
}

/** The left-hand Gradient page: the real fill switch plus the unavailable ramp controls. */
export function HatchEditGradientPage({
  t,
  edit,
  busy,
  hasDocument,
  unavailable,
  effectiveFill,
  update,
}: HatchEditGradientPageProps) {
  return (
    <>
      <Group title={t('hatch_edit.group.fill_type')}>
        <div className="hatch-edit__segments" role="group" aria-label={t('hatch_edit.group.fill_type')}>
          <Button
            type="button"
            size="xs"
            pressed={effectiveFill === 'solid'}
            disabled={busy || !hasDocument}
            onClick={() => update({ fill: 'solid' })}
          >
            {t('ribbon.hatch.create.type_solid')}
          </Button>
          <Button
            type="button"
            size="xs"
            pressed={effectiveFill === 'gradient'}
            disabled={busy || !hasDocument}
            onClick={() => update({ fill: 'gradient' })}
          >
            {t('ribbon.hatch.create.type_gradient')}
          </Button>
        </div>
        {edit.gradient !== null ? (
          <p className="hatch-edit__gradient">
            {t('hatch_edit.gradient_stored', {
              name: edit.gradient.name,
              mode: t(edit.gradient.twoColor
                ? 'hatch_edit.gradient.two_color'
                : 'hatch_edit.gradient.one_color'),
            })}
          </p>
        ) : null}
      </Group>

      <Group title={t('hatch_edit.group.gradient')}>
        <div className="hatch-edit__radios" role="radiogroup" aria-label={t('hatch_edit.group.gradient')}>
          <label className="hatch-edit__check" title={unavailable} data-pending="true">
            <input
              type="radio"
              name="hatch-edit-gradient"
              checked={edit.gradient !== null && !edit.gradient.twoColor}
              disabled
              readOnly
              aria-label={t(pendingLabel('oneColor'))}
            />
            <span>{t(pendingLabel('oneColor'))}</span>
          </label>
          <label className="hatch-edit__check" title={unavailable} data-pending="true">
            <input
              type="radio"
              name="hatch-edit-gradient"
              checked={edit.gradient !== null && edit.gradient.twoColor}
              disabled
              readOnly
              aria-label={t(pendingLabel('twoColor'))}
            />
            <span>{t(pendingLabel('twoColor'))}</span>
          </label>
        </div>
        <Row label={t(pendingLabel('gradientColors'))}>
          <span
            className="hatch-edit__swatch-placeholder"
            aria-label={t(pendingLabel('gradientColors'))}
            aria-disabled="true"
            title={unavailable}
            data-pending="true"
          />
          <span
            className="hatch-edit__swatch-placeholder"
            aria-disabled="true"
            title={unavailable}
            data-pending="true"
          />
        </Row>
        <Row label={t(pendingLabel('gradientShade'))}>
          <input
            className="hatch-edit__slider"
            type="range"
            min={0}
            max={100}
            step={1}
            defaultValue={50}
            disabled
            title={unavailable}
            aria-label={t(pendingLabel('gradientShade'))}
            data-pending="true"
          />
        </Row>
        <Row label={t(pendingLabel('gradientPatterns'))}>
          <select
            className="hatch-edit__select"
            disabled
            title={unavailable}
            aria-label={t(pendingLabel('gradientPatterns'))}
            data-pending="true"
          >
            <option>{unavailable}</option>
          </select>
        </Row>
        <DisabledCheck label={t(pendingLabel('gradientCentered'))} title={unavailable} />
        <Row label={t(pendingLabel('gradientAngle'))}>
          <input
            className="hatch-edit__input hatch-edit__number"
            type="number"
            step="any"
            value=""
            disabled
            title={unavailable}
            aria-label={t(pendingLabel('gradientAngle'))}
            data-pending="true"
            readOnly
          />
        </Row>
      </Group>
    </>
  );
}
