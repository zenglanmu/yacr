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
import { DisabledCheck, Group, HatchEditHatchPage, PATTERN_TYPES, PATTERN_TYPE_LABELS, Row, pendingLabel } from "./pending-label.tsx";
import type { HatchEditGradientPageProps, HatchEditHatchPageProps } from "./pending-label.tsx";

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
  const disabledTitle = busy
    ? t('linux.busy')
    : !hasDocument
      ? t('hatch_edit.no_document')
      : undefined;
  const gradient = edit.gradient;
  const gradientText = gradient === null
    ? null
    : t('hatch_edit.gradient_stored', {
      name: gradient.name,
      mode: t(gradient.twoColor
        ? 'hatch_edit.gradient.two_color'
        : 'hatch_edit.gradient.one_color'),
    });
  return (
    <>
      <Group title={t('hatch_edit.group.fill_type')}>
        <div className="hatch-edit__segments" role="group" aria-label={t('hatch_edit.group.fill_type')}>
          <Button
            type="button"
            size="xs"
            pressed={effectiveFill === 'solid'}
            disabled={busy || !hasDocument}
            title={disabledTitle}
            onClick={() => update({ fill: 'solid' })}
          >
            {t('ribbon.hatch.create.type_solid')}
          </Button>
          <Button
            type="button"
            size="xs"
            pressed={effectiveFill === 'gradient'}
            disabled={busy || !hasDocument}
            title={disabledTitle}
            onClick={() => update({ fill: 'gradient' })}
          >
            {t('ribbon.hatch.create.type_gradient')}
          </Button>
        </div>
        {gradientText !== null ? (
          <p className="hatch-edit__gradient" title={gradientText}>{gradientText}</p>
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
export { DisabledCheck, Group, HatchEditHatchPage, Row, pendingLabel } from "./pending-label.tsx";
export type { HatchEditGradientPageProps, HatchEditHatchPageProps } from "./pending-label.tsx";
