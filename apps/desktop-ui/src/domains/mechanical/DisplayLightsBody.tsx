// The mechanical DisplayManager's Lights page.
//
// The page shows the two real light sources this build renders, read from the
// document's one display record (`cad_display` → `shadows`):
//   1. the directional light (the sun): on/off is `shadows.enabled`, its
//      direction is `shadows.azimuth`/`shadows.elevation`; writes reuse the
//      existing `SHADOWS ON|OFF` and `SHADOWS SUN <azimuth> <elevation>` lines;
//   2. the camera headlight (the renderer's camera-relative key light): always
//      on, follows the view direction, shown read-only.
// The record carries no other light source, intensity or colour value, so this
// page does not invent one. Cast shadows are a read-only summary here; that
// switch stays on the Shadows page. No new IPC call, command token or storage
// key is added: the read is the shared `readDisplay(invoke)` and every write
// goes through `shell.runCommand`, the one command funnel, so the host owns
// every refusal.
import React, { useEffect, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { readDisplay } from '../concept/display.ts';
import type { DisplayAnswer } from '../concept/display.ts';
import {
  shadowsSunCommand,
  shadowsSunValues,
  shadowsToggleCommand,
} from '../concept/display-panels.ts';
import '../concept/concept-display-panels.css';

export function DisplayLightsBody() {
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
      <p className="concept-panel__hint">{t('mechanical.lights.no_document')}</p>
    );
  }
  const answer = state.answer;
  const refresh = () => setNonce(value => value + 1);
  const enabled = answer?.shadows.enabled === true;
  const cast = answer?.shadows.cast === true;
  const currentAzimuth = answer?.shadows.azimuth ?? 135;
  const currentElevation = answer?.shadows.elevation ?? 45;
  const azimuthText = azimuth ?? String(currentAzimuth);
  const elevationText = elevation ?? String(currentElevation);
  const valid = shadowsSunValues(azimuthText, elevationText) !== null;
  const available = shell.canCommand('SHADOWS');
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
    <section className="concept-displaypanels" aria-label={t('mechanical.lights.title')}>
      <p className="concept-panel__hint">{t('mechanical.lights.hint')}</p>
      <div className="concept-displaypanels__section">
        <span className="concept-displaypanels__sectionTitle">
          {t('mechanical.lights.directional')}
        </span>
        <div className="concept-displaypanels__row">
          <span className="concept-displaypanels__label">{t('mechanical.lights.status')}</span>
          <span className="concept-displaypanels__value" aria-live="polite">
            {enabled ? t('mechanical.lights.on') : t('mechanical.lights.off')}
          </span>
        </div>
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
          <span>{t('mechanical.lights.use_sun')}</span>
        </label>
        <div className="concept-displaypanels__row">
          <span className="concept-displaypanels__label" title={t('concept.shadows.azimuth')}>
            {t('concept.shadows.azimuth_label')}
          </span>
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
          <span className="concept-displaypanels__label" title={t('concept.shadows.elevation')}>
            {t('concept.shadows.elevation_label')}
          </span>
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
        <div className="concept-displaypanels__row">
          <span className="concept-displaypanels__label">{t('concept.shadows.cast')}</span>
          <span className="concept-displaypanels__value">
            {cast ? t('mechanical.lights.on') : t('mechanical.lights.off')}
          </span>
        </div>
      </div>
      <div className="concept-displaypanels__section">
        <span className="concept-displaypanels__sectionTitle">
          {t('mechanical.lights.headlight')}
        </span>
        <div className="concept-displaypanels__row">
          <span className="concept-displaypanels__label">{t('mechanical.lights.status')}</span>
          <span className="concept-displaypanels__value">
            {t('mechanical.lights.always_on')}
          </span>
        </div>
        <p className="concept-panel__hint">{t('mechanical.lights.headlight_note')}</p>
      </div>
      {!valid ? (
        <p className="concept-panel__hint" role="alert">{t('concept.shadows.invalid')}</p>
      ) : null}
      {state.phase === 'error' ? (
        <p className="concept-panel__hint" role="alert">
          {t('concept.display.error', { reason: state.reason })}
        </p>
      ) : null}
    </section>
  );
}
