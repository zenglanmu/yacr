// The Scenes, Shadows/Fog and Soften Edges tray bodies, split out of
// `DomainTray.tsx` so that file stays under the code-file ceiling. Each one reads
// the host's own projection (`cad_scenes`, `cad_display`) and writes only through
// the ordinary command path, so the commands own every refusal.
import React, { useEffect, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { readScenes } from '../concept/scenes.ts';
import type { ScenesAnswer } from '../concept/scenes.ts';
import { readDisplay } from '../concept/display.ts';
import type { DisplayAnswer } from '../concept/display.ts';
import { surfaceModeFromShell, SURFACE_MODE_DOM_CANVAS } from '../../cad/surface.ts';

/** One scenes read's state; the last good answer survives a failed refresh. */
type ScenesState =
  | { readonly phase: 'ready'; readonly answer: ScenesAnswer | null; readonly reason: '' }
  | { readonly phase: 'loading'; readonly answer: ScenesAnswer | null; readonly reason: '' }
  | { readonly phase: 'error'; readonly answer: ScenesAnswer | null; readonly reason: string };

/**
 * The Scenes panel (SketchUp pages).
 *
 * Rows come from the host's `cad_scenes` read of `tables/scenes.json`; a row
 * click dispatches `SCENE RESTORE <name>` and the delete button
 * `SCENE DELETE <name>`, so every write goes through the ordinary command path
 * and the panel never mutates the document itself. Saving captures the current
 * camera/mode/space/style with `SCENE SAVE <name>`.
 */
export function ScenesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [name, setName] = useState('');
  const [nonce, setNonce] = useState(0);
  const [state, setState] = useState<ScenesState>({ phase: 'ready', answer: null, reason: '' });
  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readScenes(invoke)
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
    return <p className="concept-panel__hint">{t('concept.scenes.no_document')}</p>;
  }
  const scenes = state.answer?.scenes ?? [];
  const trimmed = name.trim();
  const canSave = trimmed !== '' && shell.canCommand('SCENE');
  return (
    <>
      <p className="concept-panel__hint">{t('concept.scenes.hint')}</p>
      <div className="concept-scenes__save">
        <input
          type="text"
          className="concept-scenes__name"
          value={name}
          placeholder={t('concept.scenes.name')}
          aria-label={t('concept.scenes.name')}
          onChange={event => setName(event.currentTarget.value)}
        />
        <button
          type="button"
          className="concept-panel__action"
          disabled={!canSave}
          onClick={() => {
            shell.runCommand(`SCENE SAVE ${trimmed}`);
            setName('');
            setNonce(value => value + 1);
          }}
        >
          {t('concept.scenes.save')}
        </button>
      </div>
      {state.phase === 'error' ? (
        <p className="concept-panel__hint" role="alert">
          {t('concept.scenes.error', { reason: state.reason })}
        </p>
      ) : null}
      {scenes.length === 0 ? (
        <p className="concept-panel__hint">
          {state.phase === 'loading' ? t('concept.scenes.loading') : t('concept.scenes.empty')}
        </p>
      ) : (
        <ul className="concept-rows">
          {scenes.map(scene => (
            <li key={scene.name}>
              <button
                type="button"
                className="concept-rows__label concept-scenes__restore"
                title={t('concept.scenes.restore')}
                onClick={() => shell.runCommand(`SCENE RESTORE ${scene.name}`)}
              >
                {scene.name}
              </button>
              <span className="concept-rows__value">
                {scene.space} · {scene.style}
                {scene.is3d ? ' · 3D' : ''}
              </span>
              <button
                type="button"
                className="concept-panel__action"
                title={t('concept.scenes.delete')}
                onClick={() => {
                  shell.runCommand(`SCENE DELETE ${scene.name}`);
                  setNonce(value => value + 1);
                }}
              >
                ×
              </button>
            </li>
          ))}
        </ul>
      )}
      {state.answer !== null && state.answer.truncated ? (
        <p className="concept-panel__hint">
          {t('concept.scenes.truncated', {
            shown: scenes.length,
            total: state.answer.total,
          })}
        </p>
      ) : null}
    </>
  );
}

/**
 * The Soften Edges panel.
 *
 * SketchUp's dialog equivalent: one angle (degrees) applied to the current
 * selection with `SOFTENEDGES <angle>`. All semantics live in the command (the
 * selection must be 3D bodies, the range is `0..=180`, one undo step); the panel
 * only validates the input enough to disable a meaningless click.
 */

/**
 * The Shadows and Fog panels (one body each, one shared document record).
 *
 * Both write through the ordinary command path (`SHADOWS ...`, `FOG ...`); the
 * panel only validates inputs enough to disable a meaningless click, and the
 * command re-validates everything. The Shadows hint names the real boundary:
 * the sun shades surfaces and can cast a hard-edged shadow map on the native
 * renderer; ground plane, softness, date/time and north angle are not modelled.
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
    const azimuthValue = Number(azimuthText);
    const elevationValue = Number(elevationText);
    const valid = azimuthText.trim() !== '' && elevationText.trim() !== ''
      && Number.isFinite(azimuthValue) && azimuthValue >= 0 && azimuthValue < 360
      && Number.isFinite(elevationValue) && elevationValue >= 0 && elevationValue <= 90;
    const available = shell.canCommand('SHADOWS');
    const castAvailable = available
      && surfaceModeFromShell({ status: shell.status }) !== SURFACE_MODE_DOM_CANVAS;
    return (
      <>
        <p className="concept-panel__hint">{t('concept.shadows.hint')}</p>
        <label className="concept-panel__hint">
          <input
            type="checkbox"
            checked={enabled}
            disabled={!available}
            onChange={event => {
              shell.runCommand(`SHADOWS ${event.currentTarget.checked ? 'ON' : 'OFF'}`);
              refresh();
            }}
          />{' '}
          {t('concept.shadows.display')}
        </label>
        <label className="concept-panel__hint">
          <input
            type="checkbox"
            checked={cast}
            disabled={!castAvailable}
            onChange={event => {
              shell.runCommand(`SHADOWS CAST ${event.currentTarget.checked ? 'ON' : 'OFF'}`);
              refresh();
            }}
          />{' '}
          {t('concept.shadows.cast')}
        </label>
        <div className="concept-scenes__save">
          <input
            type="number"
            min={0}
            max={359.9}
            step={1}
            className="concept-scenes__name"
            value={azimuthText}
            aria-label={t('concept.shadows.azimuth')}
            onChange={event => setAzimuth(event.currentTarget.value)}
          />
          <input
            type="number"
            min={0}
            max={90}
            step={1}
            className="concept-scenes__name"
            value={elevationText}
            aria-label={t('concept.shadows.elevation')}
            onChange={event => setElevation(event.currentTarget.value)}
          />
          <button
            type="button"
            className="concept-panel__action"
            disabled={!valid || !available}
            onClick={() => {
              shell.runCommand(`SHADOWS SUN ${azimuthValue} ${elevationValue}`);
              setAzimuth(null);
              setElevation(null);
              refresh();
            }}
          >
            {t('concept.shadows.apply')}
          </button>
        </div>
        {!valid ? (
          <p className="concept-panel__hint" role="alert">{t('concept.shadows.invalid')}</p>
        ) : null}
        {failure}
      </>
    );
  }

  const enabled = answer?.fog.enabled === true;
  const currentStart = answer?.fog.start ?? 100;
  const currentEnd = answer?.fog.end ?? 1000;
  const color = answer?.fog.color ?? [200, 210, 220];
  const startText = start ?? String(currentStart);
  const endText = end ?? String(currentEnd);
  const startValue = Number(startText);
  const endValue = Number(endText);
  const valid = startText.trim() !== '' && endText.trim() !== ''
    && Number.isFinite(startValue) && startValue >= 0
    && Number.isFinite(endValue) && endValue > startValue;
  const available = shell.canCommand('FOG');
  const hex = `#${color.map(value => value.toString(16).padStart(2, '0')).join('')}`;
  return (
    <>
      <p className="concept-panel__hint">{t('concept.fog.hint')}</p>
      <label className="concept-panel__hint">
        <input
          type="checkbox"
          checked={enabled}
          disabled={!available}
          onChange={event => {
            shell.runCommand(`FOG ${event.currentTarget.checked ? 'ON' : 'OFF'}`);
            refresh();
          }}
        />{' '}
        {t('concept.fog.display')}
      </label>
      <div className="concept-scenes__save">
        <input
          type="number"
          min={0}
          step={1}
          className="concept-scenes__name"
          value={startText}
          aria-label={t('concept.fog.start')}
          onChange={event => setStart(event.currentTarget.value)}
        />
        <input
          type="number"
          min={0}
          step={1}
          className="concept-scenes__name"
          value={endText}
          aria-label={t('concept.fog.end')}
          onChange={event => setEnd(event.currentTarget.value)}
        />
        <button
          type="button"
          className="concept-panel__action"
          disabled={!valid || !available}
          onClick={() => {
            shell.runCommand(`FOG RANGE ${startValue} ${endValue}`);
            setStart(null);
            setEnd(null);
            refresh();
          }}
        >
          {t('concept.fog.apply')}
        </button>
      </div>
      <label className="concept-panel__hint">
        {t('concept.fog.color')}{' '}
        <input
          type="color"
          value={hex}
          disabled={!available}
          onChange={event => {
            const text = event.currentTarget.value;
            const channels = [1, 3, 5].map(index => Number.parseInt(text.slice(index, index + 2), 16));
            if (channels.every(channel => Number.isFinite(channel))) {
              shell.runCommand(`FOG COLOR ${channels.join(' ')}`);
              refresh();
            }
          }}
        />
      </label>
      {!valid ? (
        <p className="concept-panel__hint" role="alert">{t('concept.fog.invalid')}</p>
      ) : null}
      {failure}
    </>
  );
}


export function SoftenBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [angle, setAngle] = useState('20');
  const parsed = Number(angle);
  const valid = angle.trim() !== '' && Number.isFinite(parsed) && parsed >= 0 && parsed <= 180;
  const available = shell.canCommand('SOFTENEDGES');
  return (
    <>
      <p className="concept-panel__hint">{t('concept.soften.hint')}</p>
      <div className="concept-scenes__save">
        <input
          type="number"
          min={0}
          max={180}
          step={1}
          className="concept-scenes__name"
          value={angle}
          aria-label={t('concept.soften.angle')}
          onChange={event => setAngle(event.currentTarget.value)}
        />
        <button
          type="button"
          className="concept-panel__action"
          disabled={!valid || !available}
          onClick={() => shell.runCommand(`SOFTENEDGES ${parsed}`)}
        >
          {t('concept.soften.apply')}
        </button>
      </div>
      {!valid ? (
        <p className="concept-panel__hint" role="alert">{t('concept.soften.invalid')}</p>
      ) : null}
      {!available ? (
        <p className="concept-panel__hint">{t('concept.soften.no_document')}</p>
      ) : null}
    </>
  );
}
