// The Shadows/Fog and Soften Edges tray bodies, split out of `DomainTray.tsx`
// so that file stays under the code-file ceiling. The Scenes body lives in
// `../concept/ConceptScenesPanel.tsx` and is re-exported here so the tray
// dispatcher keeps one import site. Each body reads the host's own projection
// (`cad_display`) and writes only through the ordinary command path, so the
// commands own every refusal.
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
import { DisabledCheck, DisabledSliderRow, SoftenBody } from "./soften-body.tsx";

export { ScenesBody } from '../concept/ConceptScenesPanel.tsx';

/**
 * The Shadows and Fog panels (one body each, one shared document record).
 *
 * Both write through the ordinary command path (`SHADOWS ...`, `FOG ...`); the
 * panel only validates inputs enough to disable a meaningless click, and the
 * command re-validates everything. Sliders and numeric fields edit local draft
 * text; blur, Enter or Apply commits exactly one typed line, so dragging a
 * slider never writes an undo step per pixel. Official controls without a
 * command behind them stay disabled and carry a neutral unavailable title.
 */
export function DisplayBody({ part }: { readonly part: 'shadows' | 'fog' }) {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [nonce, setNonce] = useState(0);
  const [state, setState] = useState<{
    phase: 'ready' | 'loading' | 'error';
    answer: DisplayAnswer | null;
    reason: string;
  }>({ phase: 'ready', answer: null, reason: '' });
  const [azimuth, setAzimuth] = useState<string | null>(null);
  const [elevation, setElevation] = useState<string | null>(null);
  const [start, setStart] = useState<string | null>(null);
  const [end, setEnd] = useState<string | null>(null);
  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readDisplay(invoke)
      .then(answer => {
        if (live) setState({ phase: 'ready', answer, reason: '' });
      })
      .catch((error: unknown) => {
        if (!live) return;
        const reason = error instanceof Error ? error.message : String(error);
        setState(previous => ({ phase: 'error', answer: previous.answer, reason }));
      });
    return () => { live = false; };
  }, [documentLabel, entityCount, commandCount, nonce]);

  if (documentLabel === null) {
    return (
      <p className="concept-panel__hint">
        {t(part === 'shadows' ? 'concept.shadows.no_document' : 'concept.fog.no_document')}
      </p>
    );
  }
  const answer = state.answer;
  const refresh = () => setNonce(value => value + 1);
  const failure = state.phase === 'error' ? (
    <p className="concept-panel__hint" role="alert">
      {t('concept.display.error', { reason: state.reason })}
    </p>
  ) : null;

  if (part === 'shadows') {
    const enabled = answer?.shadows.enabled === true;
    const cast = answer?.shadows.cast === true;
    const currentAzimuth = answer?.shadows.azimuth ?? 135;
    const currentElevation = answer?.shadows.elevation ?? 45;
    const azimuthText = azimuth ?? String(currentAzimuth);
    const elevationText = elevation ?? String(currentElevation);
    const azimuthValue = parsePanelNumber(azimuthText);
    const elevationValue = parsePanelNumber(elevationText);
    const valid = shadowsSunValues(azimuthText, elevationText) !== null;
    const available = shell.canCommand('SHADOWS');
    const castAvailable = available
      && surfaceModeFromShell({ status: shell.status }) !== SURFACE_MODE_DOM_CANVAS;
    const unavailableTitle = t('concept.shadows.unavailable');
    const azimuthSliderValue = azimuthValue !== null && azimuthValue >= 0 && azimuthValue < 360
      ? Math.min(359, azimuthValue)
      : Math.min(359, Math.max(0, currentAzimuth));
    const elevationSliderValue = elevationValue !== null && elevationValue >= 0 && elevationValue <= 90
      ? elevationValue
      : Math.min(90, Math.max(0, currentElevation));
    const commitSun = () => {
      const line = shadowsSunCommand(azimuthText, elevationText);
      if (line === null || !available) return;
      const values = shadowsSunValues(azimuthText, elevationText);
      if (values !== null
        && values.azimuth === currentAzimuth && values.elevation === currentElevation) {
        setAzimuth(null);
        setElevation(null);
        return;
      }
      shell.runCommand(line);
      setAzimuth(null);
      setElevation(null);
      refresh();
    };
    const commitOnEnter = (event: React.KeyboardEvent<HTMLInputElement>) => {
      if (event.key === 'Enter') {
        event.preventDefault();
        commitSun();
      }
    };
    return (
      <div className="concept-displaypanels concept-displaypanels__shadows">
        <p className="concept-panel__hint">{t('concept.shadows.hint')}</p>
        <label className="concept-displaypanels__check">
          <input
            type="checkbox"
            checked={enabled}
            disabled={!available}
            onChange={event => {
              shell.runCommand(shadowsToggleCommand(event.currentTarget.checked));
              refresh();
            }}
          />
          <span>{t('concept.shadows.display')}</span>
        </label>
        <label
          className="concept-displaypanels__check"
          title={castAvailable ? undefined : unavailableTitle}
        >
          <input
            type="checkbox"
            checked={cast}
            disabled={!castAvailable}
            onChange={event => {
              shell.runCommand(shadowsCastCommand(event.currentTarget.checked));
              refresh();
            }}
          />
          <span>{t('concept.shadows.cast')}</span>
        </label>
        <div className="concept-displaypanels__section">
          <span className="concept-displaypanels__sectionTitle">
            {t('concept.shadows.sun_group')}
          </span>
          <div className="concept-displaypanels__row">
            <span className="concept-displaypanels__label" title={t('concept.shadows.azimuth')}>{t('concept.shadows.azimuth_label')}</span>
            <input
              type="range"
              className="concept-displaypanels__slider"
              min={0}
              max={359}
              step={1}
              value={azimuthSliderValue}
              disabled={!available}
              aria-label={t('concept.shadows.azimuth')}
              onChange={event => setAzimuth(event.currentTarget.value)}
              onBlur={commitSun}
              onKeyDown={commitOnEnter}
            />
            <input
              type="number"
              min={0}
              max={359.9}
              step={0.1}
              className="concept-displaypanels__field"
              value={azimuthText}
              disabled={!available}
              aria-label={t('concept.shadows.azimuth')}
              onChange={event => setAzimuth(event.currentTarget.value)}
              onBlur={commitSun}
              onKeyDown={commitOnEnter}
            />
          </div>
          <div className="concept-displaypanels__row">
            <span className="concept-displaypanels__label" title={t('concept.shadows.elevation')}>{t('concept.shadows.elevation_label')}</span>
            <input
              type="range"
              className="concept-displaypanels__slider"
              min={0}
              max={90}
              step={1}
              value={elevationSliderValue}
              disabled={!available}
              aria-label={t('concept.shadows.elevation')}
              onChange={event => setElevation(event.currentTarget.value)}
              onBlur={commitSun}
              onKeyDown={commitOnEnter}
            />
            <input
              type="number"
              min={0}
              max={90}
              step={0.1}
              className="concept-displaypanels__field"
              value={elevationText}
              disabled={!available}
              aria-label={t('concept.shadows.elevation')}
              onChange={event => setElevation(event.currentTarget.value)}
              onBlur={commitSun}
              onKeyDown={commitOnEnter}
            />
          </div>
          <button
            type="button"
            className="concept-panel__action concept-displaypanels__apply"
            disabled={!valid || !available}
            onClick={commitSun}
          >
            {t('concept.shadows.apply')}
          </button>
        </div>
        <div className="concept-displaypanels__section">
          <span className="concept-displaypanels__sectionTitle">
            {t('concept.shadows.lighting_group')}
          </span>
          <DisabledSliderRow label={t('concept.shadows.time')} title={unavailableTitle} />
          <DisabledSliderRow label={t('concept.shadows.date')} title={unavailableTitle} />
          <DisabledSliderRow label={t('concept.shadows.light')} title={unavailableTitle} />
          <DisabledSliderRow label={t('concept.shadows.dark')} title={unavailableTitle} />
          <DisabledCheck label={t('concept.shadows.use_sun')} title={unavailableTitle} />
        </div>
        <div className="concept-displaypanels__section">
          <span className="concept-displaypanels__sectionTitle">
            {t('concept.shadows.display_group')}
          </span>
          <DisabledCheck label={t('concept.shadows.on_faces')} title={unavailableTitle} />
          <DisabledCheck label={t('concept.shadows.on_ground')} title={unavailableTitle} />
          <DisabledCheck label={t('concept.shadows.from_edges')} title={unavailableTitle} />
        </div>
        {!valid ? (
          <p className="concept-panel__hint" role="alert">{t('concept.shadows.invalid')}</p>
        ) : null}
        {failure}
      </div>
    );
  }

  const enabled = answer?.fog.enabled === true;
  const currentStart = answer?.fog.start ?? 100;
  const currentEnd = answer?.fog.end ?? 1000;
  const color = answer?.fog.color ?? [200, 210, 220];
  const startText = start ?? String(currentStart);
  const endText = end ?? String(currentEnd);
  const valid = fogRangeValues(startText, endText) !== null;
  const available = shell.canCommand('FOG');
  const unavailableTitle = t('concept.fog.unavailable');
  const hex = fogColorHex(color);
  const commitRange = () => {
    const line = fogRangeCommand(startText, endText);
    if (line === null || !available) return;
    const values = fogRangeValues(startText, endText);
    if (values !== null && values.start === currentStart && values.end === currentEnd) {
      setStart(null);
      setEnd(null);
      return;
    }
    shell.runCommand(line);
    setStart(null);
    setEnd(null);
    refresh();
  };
  const commitOnEnter = (event: React.KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      commitRange();
    }
  };
  return (
    <div className="concept-displaypanels concept-displaypanels__fog">
      <p className="concept-panel__hint">{t('concept.fog.hint')}</p>
      <label className="concept-displaypanels__check">
        <input
          type="checkbox"
          checked={enabled}
          disabled={!available}
          onChange={event => {
            shell.runCommand(fogToggleCommand(event.currentTarget.checked));
            refresh();
          }}
        />
        <span>{t('concept.fog.display')}</span>
      </label>
      <div className="concept-displaypanels__section">
        <span className="concept-displaypanels__sectionTitle">
          {t('concept.fog.distance_group')}
        </span>
        <div className="concept-displaypanels__row">
          <span className="concept-displaypanels__label">{t('concept.fog.start')}</span>
          <input
            type="number"
            min={0}
            step={1}
            className="concept-displaypanels__field"
            value={startText}
            disabled={!available}
            aria-label={t('concept.fog.start')}
            onChange={event => setStart(event.currentTarget.value)}
            onBlur={commitRange}
            onKeyDown={commitOnEnter}
          />
        </div>
        <div className="concept-displaypanels__row">
          <span className="concept-displaypanels__label">{t('concept.fog.end')}</span>
          <input
            type="number"
            min={0}
            step={1}
            className="concept-displaypanels__field"
            value={endText}
            disabled={!available}
            aria-label={t('concept.fog.end')}
            onChange={event => setEnd(event.currentTarget.value)}
            onBlur={commitRange}
            onKeyDown={commitOnEnter}
          />
        </div>
        <button
          type="button"
          className="concept-panel__action concept-displaypanels__apply"
          disabled={!valid || !available}
          onClick={commitRange}
        >
          {t('concept.fog.apply')}
        </button>
        <div
          className="concept-displaypanels__row concept-displaypanels__row--disabled"
          title={unavailableTitle}
          aria-disabled="true"
        >
          <span className="concept-displaypanels__label">{t('concept.fog.percent')}</span>
          <input type="range" min={0} max={100} step={1} defaultValue={0} disabled tabIndex={-1} />
        </div>
      </div>
      <div className="concept-displaypanels__section">
        <span className="concept-displaypanels__sectionTitle">
          {t('concept.fog.color_group')}
        </span>
        <DisabledCheck label={t('concept.fog.use_background')} title={unavailableTitle} />
        <label className="concept-displaypanels__row">
          <span className="concept-displaypanels__label">{t('concept.fog.color')}</span>
          <input
            type="color"
            value={hex}
            disabled={!available}
            aria-label={t('concept.fog.color')}
            onChange={event => {
              const line = fogColorCommand(event.currentTarget.value);
              if (line !== null && available) {
                shell.runCommand(line);
                refresh();
              }
            }}
          />
          <span className="concept-displaypanels__hex">{hex.toUpperCase()}</span>
        </label>
      </div>
      {!valid ? (
        <p className="concept-panel__hint" role="alert">{t('concept.fog.invalid')}</p>
      ) : null}
      {failure}
    </div>
  );
}
export { SoftenBody } from "./soften-body.tsx";
