// Drawing-tab strip (just below the ribbon). Shows the Start state when no
// drawing is open and the open drawing otherwise. The open drawing carries the
// real close control (`CLOSE`), so the only way back to the start page is the
// same command the command line and the File tab run. While a document open is
// running the strip also hosts the real import-progress affordance: a
// determinate bar when the importer exposed an entity total, an indeterminate
// one otherwise, with the live count/bytes and a cancel control only while
// cancellation is still possible.
import React, { useRef, useState } from 'react';
import { Icon } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { importProgressView } from '../cad/cad-status.ts';
import type { CadImportProgress, CadSceneLoad } from '../cad/cad-status.ts';
import { sceneLoadView } from '../cad/scene-load.ts';
import { useSceneLoadAck } from '../cad/use-scene-load-ack.ts';
import { documentTabLabel } from '../cad/document-tab-label.ts';
import { ContextMenu } from './ContextMenu.tsx';
import { docTabMenu } from '../cad/doc-tab-menu.ts';

export function DocTabs() {
  const { t } = useI18n();
  const shell = useShell();
  const fullLabel = shell.documentLabel;
  const label = documentTabLabel(fullLabel);
  const progress = importProgressView(
    shell.importProgress as CadImportProgress | null,
    t,
    shell.openProgress,
  );
  // The live scene-painting block (`cad_status.sceneLoad`). An open/import
  // progress owns the strip while it runs; otherwise a partial progressive frame
  // (including the intentional navigation pause) is shown here, and the
  // incomplete → complete transition flashes a short acknowledgement.
  const sceneBlock = (shell.status?.sceneLoad ?? null) as CadSceneLoad | null;
  const scene = sceneLoadView(sceneBlock, t);
  const sceneAcknowledged = useSceneLoadAck(sceneBlock);
  const [menu, setMenu] = useState<{ readonly x: number; readonly y: number } | null>(null);
  // The document tab is the anchor the shared ContextMenu hands keyboard focus
  // back to when Escape/Tab dismisses it.
  const tabRef = useRef<HTMLDivElement | null>(null);
  if (shell.viewerMode) return null;
  const bar = progress ?? scene;
  const showSceneAck = !progress && !scene && sceneAcknowledged;
  const percent = bar && bar.determinate ? Math.round((bar.ratio ?? 1) * 100) : null;
  return (
    <div className="region region--doctabs doctabs app-region" aria-label={t('doctabs.label')}>
      <div className="doctabs__list" role="tablist" aria-label={t('doctabs.label')}>
        <button
          type="button"
          role="tab"
          aria-selected={!label}
          className={['doc-tab', label ? 'is-muted' : 'is-active'].filter(Boolean).join(' ')}
          aria-disabled={label ? true : undefined}
          title={label ? t('doctabs.start_unavailable') : t('start.title')}
        >
          <Icon name="start" size={14} />
          <span>{t('doctabs.start')}</span>
        </button>
        {label ? (
          <div
            ref={tabRef}
            role="tab"
            aria-selected
            aria-label={fullLabel ?? label}
            aria-haspopup="menu"
            aria-expanded={menu !== null}
            tabIndex={0}
            className="doc-tab doc-tab--document is-active"
            title={fullLabel ?? label}
            onKeyDown={event => {
              // The drawing tab's context menu is also reachable without a
              // pointer: the keyboard context-menu key / Shift+F10 anchors the
              // shared menu just below the tab's own box.
              if (event.key !== 'ContextMenu' && !(event.shiftKey && event.key === 'F10')) return;
              event.preventDefault();
              const rect = event.currentTarget.getBoundingClientRect();
              setMenu({ x: rect.left, y: rect.bottom });
            }}
            onContextMenu={event => {
              event.preventDefault();
              setMenu({ x: event.clientX, y: event.clientY });
            }}
            onMouseDown={event => { if (event.button === 1) event.preventDefault(); }}
            onAuxClick={event => {
              // AutoCAD closes a drawing tab with the middle mouse button; the
              // close button inside the tab owns its own primary click path, so
              // a middle release on the tab surface is one CLOSE through the
              // shared command funnel.
              if (event.button !== 1) return;
              event.preventDefault();
              event.stopPropagation();
              shell.runCommand('CLOSE');
            }}
          >
            <Icon name="drawing" size={14} />
            <span className="doc-tab__label">{label}</span>
            <IconButton
              icon="close"
              size="xs"
              label={t('doctabs.close')}
              className="doc-tab__close"
              onClick={event => {
                // The close control lives inside the tab surface; the press must
                // close the drawing, never also read as a press on the tab.
                event.stopPropagation();
                shell.runCommand('CLOSE');
              }}
            />
          </div>
        ) : null}
      </div>
      {bar ? (
        <div className="doctabs__progress">
          <Icon name="spinner" size={13} className="spin" />
          <span className="import-progress__phase">{bar.phase}</span>
          <span
            className={['import-progress__bar', bar.determinate ? '' : 'is-indeterminate'].filter(Boolean).join(' ')}
            role="progressbar"
            aria-label={bar.phase}
            aria-valuemin={bar.determinate ? 0 : undefined}
            aria-valuemax={bar.determinate ? 100 : undefined}
            aria-valuenow={bar.determinate && percent !== null ? percent : undefined}
          >
            <span
              className="import-progress__fill"
              style={bar.determinate ? { width: `${percent}%` } : undefined}
            />
          </span>
          <span className="import-progress__detail">{bar.detail}</span>
          {'cancellable' in bar && bar.cancellable ? (
            <IconButton
              icon="close"
              size="xs"
              label={t('import.cancel')}
              className="doctabs__cancel"
              onClick={() => shell.cancelImport()}
            />
          ) : null}
        </div>
      ) : showSceneAck ? (
        <span className="doctabs__progress" role="status">
          <Icon name="check" size={13} />
          {t('scene.load.complete')}
        </span>
      ) : shell.loading ? (
        <span className="doctabs__progress" role="status">
          <Icon name="spinner" size={13} className="spin" />
          {t('import.panel')}
        </span>
      ) : null}
      {menu ? (
        <ContextMenu
          menu={docTabMenu(command => shell.canCommand(command))}
          anchor={menu}
          onRun={item => {
            setMenu(null);
            if (item.command !== null) shell.runCommand(item.command);
          }}
          onDismiss={({ restoreFocus }) => {
            setMenu(null);
            if (restoreFocus) tabRef.current?.focus?.({ preventScroll: true });
          }}
        />
      ) : null}
    </div>
  );
}
