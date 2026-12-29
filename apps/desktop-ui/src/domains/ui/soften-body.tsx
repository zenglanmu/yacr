// Split out of `tray-display-bodies.tsx` (piece 2) to keep both files within the 500-line gate.
import React, { useEffect, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { readDisplay } from '../concept/display.ts';
import type { DisplayAnswer } from '../concept/display.ts';
import {
  fogColorCommand,
  fogColorHex,
  fogRangeCommand,
  fogRangeValues,
  fogToggleCommand,
  parsePanelNumber,
  shadowsCastCommand,
  shadowsSunCommand,
  shadowsSunValues,
  shadowsToggleCommand,
  softenAngleValue,
  softenEdgesCommand,
} from '../concept/display-panels.ts';
import '../concept/concept-display-panels.css';
import { surfaceModeFromShell, SURFACE_MODE_DOM_CANVAS } from '../../cad/surface.ts';


/**
 * One disabled official-style row: the labels and the slider/field shape are
 * present, but the value is a dash and no write is possible.
 */
function DisabledSliderRow({ label, title }: { readonly label: string; readonly title: string }) {
  return (
    <div
      className="concept-displaypanels__row concept-displaypanels__row--disabled"
      title={title}
      aria-disabled="true"
    >
      <span className="concept-displaypanels__label">{label}</span>
      <input type="range" min={0} max={100} step={1} defaultValue={0} disabled tabIndex={-1} />
      <input
        type="text"
        className="concept-displaypanels__field"
        defaultValue=""
        placeholder="—"
        disabled
        tabIndex={-1}
      />
    </div>
  );
}

/** One disabled official-style checkbox: visible and labelled, never checked. */
function DisabledCheck({ label, title }: { readonly label: string; readonly title: string }) {
  return (
    <label className="concept-displaypanels__check" title={title} aria-disabled="true">
      <input type="checkbox" defaultChecked={false} disabled tabIndex={-1} />
      <span>{label}</span>
    </label>
  );
}

/**
 * The Soften Edges panel.
 *
 * SketchUp's dialog equivalent: one angle (degrees) applied to the current
 * selection with `SOFTENEDGES <angle>`. All semantics live in the command (the
 * selection must be 3D bodies, the range is `0..=180`, one undo step); the panel
 * only validates the input enough to disable a meaningless click. Dragging the
 * slider updates a local draft; blur, Enter or Apply commits one typed line.
 */
export function SoftenBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [angle, setAngle] = useState('20');
  const parsed = softenAngleValue(angle);
  const valid = parsed !== null;
  const available = shell.canCommand('SOFTENEDGES');
  const hasSelection = (shell.status?.selection?.count ?? 0) > 0;
  const unavailableTitle = t('concept.soften.unavailable');
  const sliderValue = parsed !== null ? Math.min(180, Math.max(0, parsed)) : 20;
  const degrees = parsed !== null ? parsed.toFixed(1) : '—';
  const commitAngle = () => {
    const line = softenEdgesCommand(angle);
    if (line === null || !available || !hasSelection) return;
    shell.runCommand(line);
  };
  const commitOnEnter = (event: React.KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      commitAngle();
    }
  };
  return (
    <div className="concept-displaypanels concept-displaypanels__soften">
      <p className="concept-panel__hint">{t('concept.soften.hint')}</p>
      <div className="concept-displaypanels__section">
        <span className="concept-displaypanels__label">
          {t('concept.soften.angle')}
        </span>
        <span className="concept-displaypanels__value" aria-live="polite">
          {t('concept.soften.degrees', { value: degrees })}
        </span>
        <input
          type="range"
          className="concept-displaypanels__slider"
          min={0}
          max={180}
          step={1}
          value={sliderValue}
          disabled={!available}
          aria-label={t('concept.soften.angle')}
          onChange={event => setAngle(event.currentTarget.value)}
          onBlur={commitAngle}
          onKeyDown={commitOnEnter}
        />
        <div className="concept-displaypanels__row">
          <input
            type="number"
            min={0}
            max={180}
            step={0.1}
            className="concept-displaypanels__field"
            value={angle}
            disabled={!available}
            aria-label={t('concept.soften.angle')}
            onChange={event => setAngle(event.currentTarget.value)}
            onBlur={commitAngle}
            onKeyDown={commitOnEnter}
          />
          <button
            type="button"
            className="concept-panel__action concept-displaypanels__apply"
            disabled={!valid || !available || !hasSelection}
            onClick={commitAngle}
          >
            {t('concept.soften.apply')}
          </button>
        </div>
      </div>
      <div className="concept-displaypanels__section">
        <DisabledCheck label={t('concept.soften.smooth_normals')} title={unavailableTitle} />
        <DisabledCheck label={t('concept.soften.soften_coplanar')} title={unavailableTitle} />
      </div>
      {!valid ? (
        <p className="concept-panel__hint" role="alert">{t('concept.soften.invalid')}</p>
      ) : null}
      {available && !hasSelection ? (
        <p className="concept-panel__hint" role="status">{t('concept.soften.no_selection')}</p>
      ) : null}
      {!available ? (
        <p className="concept-panel__hint">{t('concept.soften.no_document')}</p>
      ) : null}
    </div>
  );
}
export { DisabledCheck, DisabledSliderRow };
