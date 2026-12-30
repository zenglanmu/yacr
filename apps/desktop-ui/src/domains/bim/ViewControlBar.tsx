// The BIM View Control Bar.
//
// A compact state bar is anchored at the lower-left of the drawing area: view
// scale, detail level, visual style, shadows, crop and the temporary
// hide/isolate run. This component renders the controls this build can actually
// service, plus explicit pending rows for the ones it has no data for. The scale
// control reads the host's real `cad_status.scales` / `activeScale` block and
// dispatches `CANNOSCALE <name>`; the detail control reads
// `cad_status.detailLevel` and dispatches `DETAIL COARSE|MEDIUM|FINE`; the
// visual style control reads `cad_status.visualStyle` and dispatches
// `VSCURRENT WIREFRAME|SHADED|XRAY`. None of them mirrors the value locally.
// It is an absolute overlay **inside** `.workspace__canvas`: it takes no layout
// space, so the native partition rect is unchanged, and only the bar's own
// bounds take pointer input.
//
// Every live command button dispatches through `shell.runCommand` and is gated
// by `shell.canCommand`; the crop row is a chrome-local `shell.runAction` that
// opens the BIM tray View range panel (which owns the crop fields and the real
// `VIEWRANGE CROP ...` lines). Every pending row is disabled and its tooltip is
// the sentence that names the missing capability. The bar never guesses a
// state: an unrecognised `visualStyle` or an unreadable `cad_display` answer
// produces a pending sentence, not a fake toggle.
import React, { useEffect, useState } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { readDisplay } from '../concept/display.ts';
import { renderedDomain } from '../store.ts';
import {
  detailCommand,
  detailLevelToken,
  detailOptions,
  detailReadout,
  scaleCommand,
  scaleOptions,
  scaleReadout,
  shadowsToggleCommand,
  viewBarDisabledReason,
  viewBarItems,
  visualStyleOptions,
  visualStyleReadout,
} from './viewbar-model.ts';
import type { ShadowsPhase, ViewBarItem } from './viewbar-model.ts';
import {
  visualStyleCommand,
  visualStyleToken,
} from '../../ribbon/visual-styles-gallery.ts';
import './viewbar.css';

/** The last good shadow read; the note replaces the toggle while not `ready`. */
interface ShadowsState {
  readonly phase: ShadowsPhase;
  readonly enabled: boolean | null;
  readonly reason: string;
}

const INITIAL_SHADOWS: ShadowsState = { phase: 'loading', enabled: null, reason: '' };

export function ViewControlBar() {
  const { t } = useI18n();
  const shell = useShell();
  const rendered = renderedDomain(shell.status);
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const cut = shell.status?.viewRange?.cut ?? null;
  const planMode = shell.status?.view?.mode === '2d';
  const cutEnabled = planMode && shell.canCommand('VIEWRANGE');
  const activeScale = scaleReadout(shell.status);
  const scaleChoices = scaleOptions(shell.status);
  const scaleAdmitted = shell.canCommand('CANNOSCALE');
  const detail = detailReadout(shell.status);
  const active = rendered === 'bim' && !shell.mobile && shell.documentVisible;
  const [nonce, setNonce] = useState(0);
  const [shadows, setShadows] = useState<ShadowsState>(INITIAL_SHADOWS);
  const [cutText, setCutText] = useState('');

  // Mirror the host's cut into the field on document/view changes; the field is
  // only an editor, the status remains the single authority.
  useEffect(() => {
    setCutText(cut === null ? '' : String(cut));
  }, [cut, documentLabel]);

  // The shadow flag lives in the host's display record (`tables/display.json`).
  // Re-read on document/tick/save changes and after this bar dispatches a
  // `SHADOWS` line. A failure is kept as a sentence, never as a stale toggle.
  useEffect(() => {
    if (!active || documentLabel === null) {
      setShadows({ phase: 'ready', enabled: null, reason: '' });
      return undefined;
    }
    let live = true;
    setShadows(previous => ({ phase: 'loading', enabled: previous.enabled, reason: '' }));
    readDisplay(invoke)
      .then(answer => {
        if (live) setShadows({ phase: 'ready', enabled: answer.shadows.enabled, reason: '' });
      })
      .catch((error: unknown) => {
        if (!live) return;
        const reason = error instanceof Error ? error.message : String(error);
        setShadows(previous => ({ phase: 'error', enabled: previous.enabled, reason }));
      });
    return () => { live = false; };
  }, [active, documentLabel, entityCount, commandCount, nonce]);

  // Presentation gate: only the BIM profile on a desktop carrier has this bar.
  // A start page has no view to control, so it is absent there too.
  if (!active) return null;

  const style = visualStyleReadout(shell.status?.visualStyle);
  const items = viewBarItems({
    visualStyle: shell.status?.visualStyle,
    shadows,
    scale: shell.status,
    detail: shell.status,
    documentOpen: shell.documentOpen,
  });
  const scaleItem = items.find(item => item.id === 'scale') as ViewBarItem;
  const styleItem = items.find(item => item.id === 'visualStyle') as ViewBarItem;
  const shadowItem = items.find(item => item.id === 'shadows') as ViewBarItem;
  const shadowPending = shadowItem.pendingKey !== null;
  const shadowNote = shadows.phase === 'error'
    ? t('bim.viewbar.shadows.error', { reason: shadows.reason })
    : shadows.phase === 'loading' || shadows.enabled === null
      ? t('bim.viewbar.shadows.loading')
      : '';
  const cutTitle = cutEnabled ? t('bim.viewbar.cut.hint') : t('bim.viewbar.cut.pending');

  const pendingLabel = (item: ViewBarItem): string => (
    item.pendingKey === null ? t(item.labelKey) : t(item.pendingKey)
  );
  const itemTitle = (item: ViewBarItem): string => (
    item.pendingKey === null && item.hintKey !== null ? t(item.hintKey) : pendingLabel(item)
  );

  const commitCut = () => {
    if (!cutEnabled) return;
    const text = cutText.trim();
    if (text === '') {
      if (cut !== null) shell.runCommand('VIEWRANGE OFF');
      return;
    }
    const value = Number(text);
    if (Number.isFinite(value)) shell.runCommand(`VIEWRANGE CUT ${value}`);
  };

  const renderButton = (item: ViewBarItem) => {
    const pending = item.pendingKey !== null;
    const label = pendingLabel(item);
    const title = itemTitle(item);
    return (
      <button
        key={item.id}
        type="button"
        className={['bim-viewbar__button', pending ? 'is-pending' : ''].filter(Boolean).join(' ')}
        title={title}
        aria-label={label}
        disabled={viewBarDisabledReason(item, shell.canCommand) !== null}
        data-pending={pending ? 'true' : undefined}
        onClick={() => {
          if (item.action !== null) shell.runAction(item.action);
          else if (item.command !== null) shell.runCommand(item.command);
        }}
      >
        <Icon name={item.icon} size={16} />
      </button>
    );
  };

  // Scale: the host's real `activeScale` name over the drawing's stored scale
  // rows. Choosing sends `scaleCommand(name)` (`CANNOSCALE <name>`); the value
  // shown is always read back from `cad_status`, never a local mirror. A host
  // that reports neither the list nor an active scale keeps the pending row.
  const renderScale = (item: ViewBarItem) => {
    if (activeScale.state === 'unavailable') return renderButton(item);
    if (scaleChoices.length === 0) {
      const label = activeScale.name ?? t('status.annotation_scale.no_scales_short');
      return (
        <span
          className={['bim-viewbar__scale-readout', activeScale.name === null ? 'is-unset' : ''].filter(Boolean).join(' ')}
          title={activeScale.name === null
            ? t('status.annotation_scale.no_scales')
            : t('status.annotation_scale.title')}
          aria-label={`${t('bim.viewbar.scale')}: ${label}`}
          data-scale-state={activeScale.state}
        >
          {label}
        </span>
      );
    }
    const selected = scaleChoices.find(choice => choice.selected)?.name ?? activeScale.name ?? '';
    const fallbackName = activeScale.name !== null && !scaleChoices.some(choice => choice.selected)
      ? activeScale.name
      : null;
    const selectable = scaleAdmitted && scaleChoices.some(choice => !choice.disabled);
    return (
      <select
        className={['bim-viewbar__scale-select', activeScale.name === null ? 'is-unset' : ''].filter(Boolean).join(' ')}
        aria-label={t('status.annotation_scale.select')}
        title={t('status.annotation_scale.title')}
        value={selected}
        disabled={!selectable}
        data-scale-state={activeScale.state}
        onChange={event => {
          const command = scaleCommand(event.target.value);
          if (command !== null && scaleAdmitted) shell.runCommand(command);
        }}
      >
        {fallbackName !== null ? (
          <option value={fallbackName} disabled>{fallbackName}</option>
        ) : null}
        {activeScale.name === null ? (
          <option value="" disabled>{t('status.annotation_scale.unset')}</option>
        ) : null}
        {scaleChoices.map(choice => (
          <option
            key={choice.name}
            value={choice.name}
            disabled={choice.disabled}
            title={choice.disabled ? t('status.annotation_scale.untyped') : undefined}
          >
            {choice.name}
          </option>
        ))}
      </select>
    );
  };

  // Detail: the host's real `detailLevel` token over the three reference
  // levels. Choosing sends `DETAIL COARSE|MEDIUM|FINE`; the value shown is
  // always read back from `cad_status`, never a local mirror. A host that
  // reports no readable detail level keeps the pending row.
  const renderDetail = (item: ViewBarItem) => {
    const current = detail.token ?? item.detailToken ?? null;
    if (item.select !== 'detail' || current === null) return renderButton(item);
    const choices = detailOptions();
    const admitted = choices.some(choice => shell.canCommand(detailCommand(choice.token)));
    return (
      <select
        key={item.id}
        className="bim-viewbar__detail-select"
        aria-label={t('bim.viewbar.detail')}
        title={t('bim.viewbar.detail')}
        value={current}
        disabled={!admitted}
        onChange={event => {
          const token = detailLevelToken(event.target.value);
          if (token !== null && admitted) shell.runCommand(detailCommand(token));
        }}
      >
        {choices.map(choice => (
          <option key={choice.token} value={choice.token}>{t(choice.labelKey)}</option>
        ))}
      </select>
    );
  };

  // Visual style: the host's real `visualStyle` token over the three admitted
  // styles. Choosing sends `VSCURRENT WIREFRAME|SHADED|XRAY`; the value shown
  // is always read back from `cad_status`, never a local mirror. A host that
  // reports an unknown or missing token keeps the pending readout, disabled.
  const renderStyle = (item: ViewBarItem) => {
    const current = style.token ?? item.visualStyleToken ?? null;
    if (item.select !== 'visualStyle' || current === null) {
      const pendingTitle = t('bim.viewbar.visual_style.unreadable');
      return (
        <div key={item.id} className="bim-viewbar__group">
          <button
            type="button"
            className="bim-viewbar__button is-pending"
            title={pendingTitle}
            aria-label={pendingTitle}
            disabled
            data-pending="true"
          >
            <Icon name="view" size={16} />
          </button>
          <span className="bim-viewbar__readout" title={pendingTitle}>
            {style.raw ?? pendingTitle}
          </span>
        </div>
      );
    }
    const choices = visualStyleOptions();
    const admitted = viewBarDisabledReason(item, shell.canCommand) === null;
    return (
      <select
        key={item.id}
        className="bim-viewbar__style-select"
        aria-label={t('view.gallery.visual_styles')}
        title={t('draw.kind.vscurrent')}
        value={current}
        disabled={!admitted}
        onChange={event => {
          const token = visualStyleToken(event.target.value);
          if (token !== null && admitted) shell.runCommand(visualStyleCommand(token));
        }}
      >
        {choices.map(choice => (
          <option key={choice.token} value={choice.token}>{t(choice.labelKey)}</option>
        ))}
      </select>
    );
  };

  return (
    <div className="bim-viewbar" role="toolbar" aria-label={t('bim.viewbar.label')}>
      {/* Scale and detail level: the first two controls. Both read the host's
          real status (scale list/active scale, detail level) and keep a
          visibly disabled pending row when that data is absent. */}
      {renderScale(scaleItem)}
      {items
        .filter(item => item.id === 'detail')
        .map(renderDetail)}

      {/* Plan cut: the first floor-plan view-range control. It is a view-local
          section plane, so the field only dispatches `VIEWRANGE`; the host's
          status remains the readout. */}
      <div
        className="bim-viewbar__group"
        title={cutTitle}
      >
        <span className="bim-viewbar__readout">{t('bim.viewbar.cut')}</span>
        <input
          className="bim-viewbar__cut"
          type="text"
          inputMode="decimal"
          aria-label={t('bim.viewbar.cut')}
          title={cutTitle}
          value={cutText}
          disabled={!cutEnabled}
          onChange={event => setCutText(event.target.value)}
          onBlur={commitCut}
          onKeyDown={event => {
            if (event.key === 'Enter') {
              event.preventDefault();
              event.currentTarget.blur();
            }
          }}
        />
        <button
          type="button"
          className="bim-viewbar__button"
          title={cutEnabled ? t('bim.viewbar.cut.off') : t('bim.viewbar.cut.pending')}
          aria-label={t('bim.viewbar.cut.off')}
          disabled={!cutEnabled || cut === null}
          onClick={() => shell.runCommand('VIEWRANGE OFF')}
        >
          <Icon name="clearSelection" size={16} />
        </button>
      </div>

      {/* Visual style: a live selector over the host's real token, or the
          pending readout when the reported style is unknown/missing. */}
      {renderStyle(styleItem)}

      {/* Shadows: a toggle only while the host's record is readable. */}
      <div className="bim-viewbar__group">
        <button
          type="button"
          className={[
            'bim-viewbar__button',
            shadows.phase === 'ready' && shadows.enabled === true ? 'is-on' : '',
            shadowPending ? 'is-pending' : '',
          ].filter(Boolean).join(' ')}
          title={shadowNote !== '' ? shadowNote : t('draw.kind.shadows')}
          aria-label={shadowNote !== '' ? shadowNote : t('draw.kind.shadows')}
          aria-pressed={shadows.phase === 'ready' && shadows.enabled !== null ? shadows.enabled : undefined}
          disabled={viewBarDisabledReason(shadowItem, shell.canCommand) !== null}
          data-pending={shadowPending ? 'true' : undefined}
          onClick={() => {
            const line = shadowsToggleCommand(shadows);
            if (line !== null) {
              shell.runCommand(line);
              setNonce(value => value + 1);
            }
          }}
        >
          <Icon name="sun" size={16} />
        </button>
        {shadowNote !== '' ? (
          <span
            className={['bim-viewbar__note', shadows.phase === 'error' ? 'is-error' : ''].filter(Boolean).join(' ')}
            title={shadowNote}
            role={shadows.phase === 'error' ? 'alert' : 'status'}
          >
            {shadowNote}
          </span>
        ) : null}
      </div>

      {items
        .filter(item => item.id === 'crop')
        .map(renderButton)}

      <span className="bim-viewbar__sep" aria-hidden="true" />

      {/* The live temporary hide/isolate run, last as the reference draws it. */}
      {items
        .filter(item => item.id === 'hide' || item.id === 'isolate' || item.id === 'unhide')
        .map(renderButton)}
    </div>
  );
}
