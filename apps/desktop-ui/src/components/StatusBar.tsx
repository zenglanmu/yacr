// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Status bar, left to right: the state word, the drawing-coordinate readout,
// the drafting-aid toggles (only the ones this build really has — unavailable
// aids stay visibly off), the active tool's chip and parameter rows, and the
// right-side utilities including the real clean-screen / command-line view
// toggles. The state word stays the fixed leftmost cell; the coordinate readout
// follows it in the same left cluster, closer to AutoCAD's far-left coordinate
// display, and before the drafting chips.
//
// The tool chip is **identity and progress only** (name + points/ready). The full
// command prompt is not a status-bar fact: AutoCAD's status bar shows coordinates
// and environment switches while the command window and the near-cursor dynamic
// input carry the prompt. A fixed 26px row cannot show a CIRCLE/HATCH sentence
// without clipping it, so the prompt lives in `CommandLine`'s prompt row; the
// chip keeps the same sentence in `title` for hover.
//
// The state word and the drafting toggles are the bar's fixed left anchor. The
// coordinate readout sits in the left cluster between them (AutoCAD's far-left
// coordinate display), in a bounded cell so a longer number cannot reflow the
// bar indefinitely; the tool chip and parameter strip sit to the chips' right,
// where a width change can only push what is already to their right.
import React, { useSyncExternalStore } from 'react';
import { Icon } from '../icons.tsx';
import { useStatusBarContextMenu } from './StatusBarContextMenu.tsx';
import { Button, IconButton, Toggle } from './primitives.tsx';
import { ParameterChoices, ParameterFlag, ParameterGridChoices, ParameterStepper, ParameterSwatch } from './ParameterControls.tsx';
import { useI18n, useShell } from '../context.ts';
import type { ToolParameterPending } from '../tools/tool-parameters.ts';
import { toolLabelKey } from '../commands/commands.ts';
import { palettesOffered } from '../cad/surface.ts';
import { useStatusBarItems, useWorkspaceSnapshot } from '../chrome/use-chrome-store.ts';
import { statusBarSpaceLabel } from '../chrome/statusbar-items.ts';
import { workspaceName, workspacePreset } from '../chrome/workspaces.ts';
import { OPTIONS_KEYS } from '../options/options.ts';
import { volatileStatusStore } from '../cad/status-cadence.ts';
import { viewModeReadout } from '../cad/view-mode.ts';
import { dispatchGrid, dispatchGridSnap, dispatchHoverPreview, dispatchObjectSnap, dispatchOrtho, dispatchPolarTracking, gridSnapToggle, gridToggle, hoverPreviewToggle, objectSnapToggle, orthoToggle, polarToggle, snapKindLabelKey, toolStepPromptKey, traySettingsOn } from '../cad/cad.ts';
import { openTraySettings } from '../chrome/surfaces.ts';
import { currentDomain } from '../domains/store.ts';
import { mechanicalEditingStatusKey, namedLengthUnitLabel } from '../domains/mechanical/status-facts.ts';
import {
  simplifiedInterfaceEnabled,
  subscribeSimplifiedInterface,
} from '../domains/mechanical/simplified-interface-store.ts';
import { selectionCount } from '../cad/selection-wire.ts';
import { activeSpaceOf, importProgressView } from '../cad/cad-status.ts';
import { activeScaleOf, selectionCyclingBadge, selectionCyclingToggleCommand, statusSelectionCycling } from '../cad/cad-status-shape.ts';
import { activeScaleChoices, activeScaleIsNamed, cannoScaleCommand, selectedScaleChoice } from '../cad/scale-list.ts';
import { gripSessionBadge } from '../cad/grip-session.ts';
import type { GripSessionBadge } from '../cad/grip-session.ts';
import { make2dProgressView } from '../cad/make2d-progress.ts';
import { pointCloudAttachProgressView } from '../cad/pointcloud-progress.ts';
import { recoveryProgressView } from '../cad/recovery-progress.ts';
import type { CadImportProgress, CadSceneLoad } from '../cad/cad-status.ts';
import { sceneLoadView } from '../cad/scene-load.ts';
import { bannerTone, statusBannerText } from '../host/notice.ts';
import { toolParameterViews } from '../tools/tool-parameters.ts';
import {
  interfereCreateEnabled,
  interferenceCreateView,
  subscribeInterfereCreate,
} from '../tools/interference-create.ts';
import { toolOptionsActive } from '../tools/tool-options.ts';
import { reportError } from '../errors/error-report.ts';
import '../domains/mechanical/mechanical-status.css';

// The drafting aids this build has, in AutoCAD 2024's status-bar relative order:
// GRID (display grid, F7), SNAP (grid snap, F9), ORTHO (orthographic constraint,
// F8) and OSNAP (object snap, F3). Each is a real session switch projected from
// `cad_status`; there is no disabled placeholder left, so no local list of
// "unsupported" aids exists any more.
//
// The active tool's parameter controls (see `ParameterControls.tsx`) render only
// while the owning tool is active with a real projected value, and they own no
// value of their own: a step or a typed commit is a dispatch, never a local mirror.

export function StatusBar() {
  const { t } = useI18n();
  const shell = useShell();
  // The drawing-coordinate readout (AutoCAD's habit): the host's real
  // `cursorWorld`, formatted as `X, Y` (plus `Z` when it is non-zero), or the
  // em-dash placeholder when there is no reliable 2D cursor. The DOM pointer's
  // CSS pixels are deliberately **not** a fallback — they are not drawing
  // coordinates, so they must never appear under the "coordinates" label.
  //
  // `cursorWorld` changes every frame while the pointer moves, so it is read
  // from the leaf store rather than the shell status: this component re-renders
  // on a real text change, and the rest of the tree does not.
  const worldCursor = useSyncExternalStore(
    volatileStatusStore.subscribe,
    volatileStatusStore.getCursor,
    volatileStatusStore.getCursor,
  );
  // The host's real 2D/3D observation, read from the same volatile view slice the
  // ViewCube uses so a SWITCH2D3D takes effect on the next status event instead
  // of waiting for a full shell snapshot. No drawing means no viewport, so the
  // chip is not rendered on the start page.
  const liveView = useSyncExternalStore(
    volatileStatusStore.subscribe,
    volatileStatusStore.getView,
    volatileStatusStore.getView,
  );
  const viewMode = shell.documentVisible ? viewModeReadout(liveView) : null;
  // The read-only drawing-space chip (AutoCAD's MODEL/layout anchor): the host's
  // real `activeSpace` + `layouts` name, or nothing when that name is unknown.
  const spaceLabel = shell.documentVisible ? statusBarSpaceLabel(shell.status, t) : null;
  // The drawing's active annotation scale (`cad_status.activeScale.name`) and
  // the real scale-table rows offered by the selector. Options come only from
  // `cad_status.scales`; the selected value is derived from the host's
  // `activeScale` after the write, never from a local mirror, so a refused
  // command leaves the previous value on screen. An older host without the
  // block renders no chip rather than a guessed `1:1`.
  const annotationScale = statusBarAnnotationScaleLabel(shell.status);
  const scaleChoices = activeScaleChoices(shell.status);
  const scaleSelected = selectedScaleChoice(scaleChoices);
  const scaleNamed = activeScaleIsNamed(shell.status);
  // The live **grip session** (a clicked, hot handle and its mode). The host
  // owns it — a click makes a handle hot, `Space`/`Enter` cycle the mode and the
  // first `Esc` ends it — so this is a read-only readout: no mode is invented, and
  // a mode whose commit this build does not implement says so in its title
  // instead of looking armed.
  const gripBadge = gripSessionBadge(shell.status);
  // The session selection-cycling switch (`SELECTIONCYCLING`) and the real
  // overlap-stack readout. The block is absent on an older host or a host with no
  // session, and then no chip is rendered at all — never a guessed "off" button.
  // Clicking the chip is the same `SETVAR SELECTIONCYCLING <next>` write Ctrl+W
  // sends (one helper), and the count/index come from the host's real
  // multi-candidate pick.
  const selectionCycling = statusSelectionCycling(shell.status);
  // The real `SC i/n` badge: the host's overlap-stack size plus the candidate
  // `Shift+Space` last selected, shown only while the display options are on
  // and the stack holds more than one object.
  const selectionBadge = selectionCyclingBadge(shell.status);
  // The badge and the list box both click through the one `cycle_selection`
  // input `Shift+Space` sends (the shell callback reports a refused lane in the
  // banner). When the shell has no channel the badge stays a read-only
  // `<output>` whose title says so — never a button that pretends to cycle.
  const selectionCycleAction = shell.cycleSelection;
  const selectionBadgeBaseTitle = selectionBadge === null ? null
    : selectionBadge.index === null
      ? t('status.selection_cycling.badge_idle_meaning', { count: selectionBadge.count })
      : t('status.selection_cycling.badge_meaning', {
        index: selectionBadge.index + 1,
        count: selectionBadge.count,
      });
  const selectionBadgeTitle = selectionBadgeBaseTitle === null ? null
    : `${selectionBadgeBaseTitle} ${t(selectionCycleAction === null
      ? 'status.selection_cycling.read_only'
      : 'status.selection_cycling.cycle_action')}`;
  const cycleSelectionOnce = () => {
    if (selectionCycleAction === null) return;
    selectionCycleAction();
  };
  const selectionBadgeBody = selectionBadge === null ? null : (
    <>
      <span aria-hidden="true">{t('status.toggle.selection_cycling')}</span>{' '}
      <span className="mono">
        {selectionBadge.index === null
          ? t('status.selection_cycling.badge_idle', { count: selectionBadge.count })
          : t('status.selection_cycling.badge', {
            index: selectionBadge.index + 1,
            count: selectionBadge.count,
          })}
      </span>
    </>
  );
  const workspaceSnapshot = useWorkspaceSnapshot();
  const currentWorkspace = workspacePreset(workspaceSnapshot.currentId) ?? workspaceSnapshot.presets[0] ?? null;
  const workspaceLabel = currentWorkspace === null ? t('status.workspace') : workspaceName(currentWorkspace, t);
  const progress = importProgressView(
    shell.importProgress as CadImportProgress | null,
    t,
    shell.openProgress,
  );
  // The live scene-painting phase. Shown only while the frame is genuinely
  // incomplete, so the state word names the wait during a load or a navigation
  // pause and returns to "Ready" once the settle completes.
  const scene = sceneLoadView((shell.status?.sceneLoad ?? null) as CadSceneLoad | null, t);
  // The live background Make 2D job, shown while a large model is projected.
  const make2d = make2dProgressView(shell.status?.make2dProgress, t);
  // The background point-cloud attach decode is a low-key chip while running.
  const pointCloudAttach = pointCloudAttachProgressView(shell.status?.pointCloudAttachProgress, t);
  // The background recovery writer is a low-key maintenance chip: it appears
  // only while the worker runs, and the completion is the host status line.
  const recovery = recoveryProgressView(shell.status?.recoveryProgress, t);
  // A known host token gets its short translated label; every other sentence is
  // shown verbatim. The raw technical string stays the banner's `title`, so the
  // byte counts remain available on hover without filling the bar.
  const bannerText = shell.errorText ? statusBannerText(shell.errorText, t) : '';
  // The interactive tool the host reports as active (`status.tool`:
  // `{key, points, ready} | null`). A missing/null block means no tool, so
  // nothing extra is rendered — never a placeholder chip.
  const tool = shell.status?.tool ?? null;
  const toolNameKey = tool ? toolLabelKey(tool.key) : null;
  const toolPoints = tool && Number.isSafeInteger(tool.points) ? tool.points : 0;
  // The next expected pick for a tool whose steps have names (the dimension
  // family). The chip does **not** draw it: a fixed-height status-bar row would
  // clip a CIRCLE/HATCH prompt. It stays in the chip's `title` for hover, while
  // the command window's prompt row and the near-cursor dynamic input carry the
  // full sentence. Derived from the host's real `tool.key` + captured count.
  const toolStepKey = tool ? toolStepPromptKey(tool, shell.status?.selection) : null;
  const toolTitle = [
    toolStepKey !== null ? t(toolStepKey) : null,
    `${t('tool.prompt.confirm')} (Enter)`,
    `${t('tool.prompt.cancel')} (Esc)`,
  ].filter(part => part !== null).join(' \u00b7 ');
  // Whether the host reports this capture as open-ended (`status.tool.openEnded`,
  // ADR 0015 decision B). Read from the status only — never inferred from the
  // point count — so an open tool shows the honest "more points accepted, Enter
  // finishes" copy instead of a numeric count that implies a fixed complement.
  const toolOpenEnded = tool?.openEnded === true;
  // Idle hover preview is real host state (`status.hoverPreview`), never a local
  // mirror. An older payload without the field renders no chip at all.
  const hoverPreview = hoverPreviewToggle(shell.status, shell.canCommand('HOVERPREVIEW'));
  // The object-snap master switch is real host session state (`status.snapEnabled`),
  // never a local mirror (ADR 0014 A.4). An older payload without the field renders
  // no chip at all, exactly like the hover-preview chip above.
  const objectSnap = objectSnapToggle(shell.status, shell.canCommand('OSNAP'));
  // The display-grid switch is real host session state (`status.gridEnabled`),
  // never a local mirror (`GRID`, F7). Turning it on does not by itself draw the
  // grid: the host also needs the persisted `view.overlays.grid` preference.
  const grid = gridToggle(shell.status, shell.canCommand('GRID'));
  // Grid snap is real host session state (`status.snapGridEnabled`, F9), never a
  // local mirror. The projected `snapSpacing` is the sysvar the quantiser uses;
  // the chip title reports it so the user can see what points snap to.
  const snapGrid = gridSnapToggle(shell.status, shell.canCommand('SNAP'));
  const snapGridTitle = snapGrid && snapGrid.spacing !== null
    ? `${t('status.toggle.snap')} (F9) \u00b7 ${t('status.toggle.snap_spacing', { spacing: snapGrid.spacing })}`
    : `${t('status.toggle.snap')} (F9)`;
  // The orthographic drafting constraint is real host session state
  // (`status.orthoEnabled`), never a local mirror (`ORTHO`, F8). While on, the
  // host constrains the next point entry from the previous point; it is not grid
  // snap (F9) and never moves a point in Z.
  const ortho = orthoToggle(shell.status, shell.canCommand('ORTHO'));
  // Polar tracking is real host session state (`status.polar.autosnap` bit 8,
  // F10), never a local mirror. The host applies the `ORTHO` exclusion itself, so
  // the chip's checked state and `ORTHO`'s can never both read on after the next
  // status echo.
  const polar = polarToggle(shell.status, shell.canCommand('SETVAR AUTOSNAP 0'));
  // The status-bar tray is the host's `TRAYSETTINGS` session flag
  // (`cad_status.traySettings`), never a local mirror: an older host that omits
  // the field keeps the historical behaviour (tray shown).
  const trayVisible = traySettingsOn(shell.status);
  const statusItems = useStatusBarItems();
  // The current object-snap candidate kind (ADR 0014 A.7) is real host state
  // (`status.snapKind`). Without a candidate the key is null, so nothing extra
  // is rendered — never a placeholder chip.
  const snapKindKey = snapKindLabelKey(shell.status);
  // The active tool's typed parameters (`status.tool.params`), never a local
  // mirror: only the ones with a real projected value render, so a tool that
  // projects none shows no control at all. A tool whose parameter set no longer
  // fits this 26px row (HATCH's ten fill settings, ARRAYRECT's four, MOVE's
  // three, …) renders them in the contextual `ToolOptionsPanel` instead, so the
  // bar keeps no duplicate copy and no unreachable tail behind its hidden
  // horizontal scroller.
  const toolParameters = toolOptionsActive(tool)
    ? []
    : toolParameterViews(shell.status, shell.canCommand, shell.toolParameterPending as ToolParameterPending | null);
  // INTERFERE's create switch is a command-scoped session flag (`interfereCreate`)
  // with no active capture to attach it to `tool.params`. The host publishes it
  // in `cad_status.toolParameters` (the session's retained Flag set), and that
  // projection is the authoritative shown value: a refresh shows the real
  // session value (including the reset NEW/CLOSE causes). The store subscription
  // only re-reads the unpublished-status fallback (`tools/interference-create.ts`,
  // the last accepted write) when the block/key is absent. Every toggle goes
  // through the same `shell.toggleToolParameter` channel. The row renders only
  // with a drawing open and is disabled with its own hint until INTERFERE is
  // admitted (`shell.canCommand`), exactly like an active-tool parameter row.
  const interfereOn = useSyncExternalStore(
    subscribeInterfereCreate,
    () => interfereCreateEnabled(shell.status),
    () => interfereCreateEnabled(shell.status),
  );
  const interfereCreate = shell.documentVisible
    ? interferenceCreateView(shell.canCommand('INTERFERE'), interfereOn)
    : null;
  // SolidWorks' status bar names the editing context ("Editing Part" /
  // "Editing Assembly" / "Editing Drawing"), not the drafting profile's generic
  // "Ready". The word is presentation only; the document capability stays the
  // host's own report.
  const mechanical = currentDomain(shell.status) === 'mechanical';
  // The editing-context word follows the host-derived document kind; absent or
  // unknown tokens keep the legacy Editing Part word.
  const mechanicalEditingKey = mechanical
    ? mechanicalEditingStatusKey(shell.status?.documentKind)
    : 'status.ready';
  // The mechanical Simplified Interface is a chrome-local preference the View
  // menu row toggles. The status bar only reports it as a read-only chip.
  const simplifiedInterface = useSyncExternalStore(
    subscribeSimplifiedInterface,
    simplifiedInterfaceEnabled,
    simplifiedInterfaceEnabled,
  );
  // Mechanical-only readouts: the host's stored length-unit token when it is a
  // named unit, and the real selection count only when it is positive. Missing
  // or untyped facts render no chip at all.
  const mechanicalUnits = mechanical
    ? namedLengthUnitLabel(shell.status?.units?.lengthUnit)
    : null;
  const mechanicalSelected = mechanical ? selectionCount(shell.status?.selection) : 0;
  const parameterControls = [
    ...toolParameters.map(view => {
      if (view.kind === 'flag') return <ParameterFlag key={`${tool?.key}:${view.key}`} view={view} onToggle={shell.toggleToolParameter} />;
      if (view.choiceLayout === 'grid') return <ParameterGridChoices key={`${tool?.key}:${view.key}`} view={view} onChoose={shell.stepToolParameter} />;
      if (view.choices) return <ParameterChoices key={`${tool?.key}:${view.key}`} view={view} onChoose={shell.stepToolParameter} />;
      if (view.swatch) return <ParameterSwatch key={`${tool?.key}:${view.key}`} view={view} onChoose={shell.stepToolParameter} />;
      return <ParameterStepper key={`${tool?.key}:${view.key}`} view={view} onStep={shell.stepToolParameter} />;
    }),
    // The command-scoped row is never keyed by the active tool: it belongs to
    // INTERFERE, which can run with no capture (and no `tool.key`) at all.
    ...(interfereCreate === null
      ? []
      : [<ParameterFlag key="interfereCreate" view={interfereCreate} onToggle={shell.toggleToolParameter} />]),
  ];
  // A 26px row cannot show every parameter of every tool, and the strip's
  // scrollbar is hidden to keep the one-line shape. Letting the wheel scroll it
  // horizontally keeps the rows that remain here reachable on a narrow window; a
  // tool with three or more rows is in the contextual panel instead.
  const paramsStrip = React.useRef<HTMLDivElement>(null);
  const scrollParams = (event: React.WheelEvent<HTMLDivElement>) => {
    const strip = paramsStrip.current;
    if (strip === null || strip.scrollWidth <= strip.clientWidth) return;
    if (Math.abs(event.deltaX) > Math.abs(event.deltaY)) return;
    strip.scrollLeft += event.deltaY;
  };
  // Announce only the phase here (rare changes); the steadily-incrementing
  // count/bytes stay in the document-tab bar, so a polite live region never
  // chatters on every tick.
  const stateLabel = shell.error && bannerTone(shell.error) === 'error' ? t('diagnostics.severity.error')
    : shell.pollError ? t('diagnostics.severity.error')
      : make2d ? make2d.phaseLabel
        : pointCloudAttach ? pointCloudAttach.label
          : progress ? progress.phase
          : scene ? scene.phase
            : shell.loading ? t('import.panel')
              : shell.documentVisible
                ? t(mechanicalEditingKey)
                : t('plot.no_document');
  const statusBarMenu = useStatusBarContextMenu({
    coordinates: true,
    viewMode: viewMode !== null,
    grid: grid !== null,
    ortho: ortho !== null,
    polar: polar !== null,
    snap: snapGrid !== null,
    osnap: objectSnap !== null,
    hoverPreview: hoverPreview !== null,
    commandLine: true,
    dynamicPrompt: true,
    cleanScreen: true,
    properties: palettesOffered(shell),
    fileInfo: palettesOffered(shell),
    diagnostics: palettesOffered(shell),
  });
  if (shell.viewerMode) return <ViewerStatusBar />;
  return (
    <div
      className="region region--status statusbar app-region"
      role="contentinfo"
      onContextMenu={statusBarMenu.onContextMenu}
    >
      {/* The bar's left anchor. The state word keeps a fixed cell (CSS) and the
          drafting toggles follow the coordinate readout; the state cell being
          fixed means a longer state label cannot nudge the readout or the chips
          either. Everything that changes width on every frame is rendered to the
          right of the state cell. */}
      <span className="statusbar__state" aria-live="polite">{stateLabel}</span>

      {/* The drawing-coordinate readout in the left cluster: the host's real
          `cursorWorld`, formatted as `X, Y` (plus `Z` when non-zero). It keeps a
          bounded tabular cell so its own width change cannot nudge the bar's
          utility end; see `statusbar__coords` in style.css. */}
      {statusItems.coordinates ? (
        <output
          className="statusbar__coords"
          title={t(worldCursor.hintKey)}
          aria-label={t('status.coordinates')}
        >
          <Icon name="snap" size={13} />
          <span className="mono">{worldCursor.text}</span>
        </output>
      ) : null}

      {spaceLabel !== null ? (
        // AutoCAD's leftmost space anchor (Model / the active layout's name).
        // It is a read-only projection: switching stays with the layout tabs and
        // the typed MODEL / SPACE commands, so there is no button or chevron.
        <output
          className="statusbar__space"
          data-space={activeSpaceOf(shell.status).kind}
          title={`${t('status.space.aria')}: ${spaceLabel}`}
          aria-label={`${t('status.space.aria')}: ${spaceLabel}`}
        >
          {spaceLabel}
        </output>
      ) : null}

      {gripBadge === null ? null : (
        <output
          className="statusbar__grip"
          data-grip-mode={gripBadge.mode}
          data-grip-hot-count={gripBadge.hotCount}
          data-grip-copy={gripBadge.copy ? 'on' : 'off'}
          data-grip-base={gripBadge.basePicking ? 'picking' : gripBadge.base !== null ? 'picked' : 'selected'}
          title={statusBarGripTitle(gripBadge, t)}
          aria-label={`${t('status.grip_session.aria')}: ${statusBarGripTitle(gripBadge, t)}`}
        >
          <Icon name="select" size={13} />
          <span>{t(gripBadge.labelKey)}</span>
          {gripBadge.hotCount > 1 ? (
            <span className="statusbar__grip-count">
              {t('status.grip_session.count', { count: gripBadge.hotCount })}
            </span>
          ) : null}
          {gripBadge.copy ? <span className="statusbar__grip-copy">{t('grip.option.copy')}</span> : null}
          {gripBadge.basePicking ? (
            <span className="statusbar__grip-base">{t('grip.option.base_point_pick')}</span>
          ) : gripBadge.base !== null ? (
            <span className="statusbar__grip-base">{t('grip.option.base_point')}</span>
          ) : null}
        </output>
      )}

      {make2d === null ? null : (
        <span className="statusbar__make2d" title={make2d.label}>{make2d.label}</span>
      )}
      {pointCloudAttach === null ? null : (
        <span className="statusbar__make2d" title={pointCloudAttach.label}>{pointCloudAttach.label}</span>
      )}

      {recovery === null ? null : (
        <span className="statusbar__recovery" title={recovery.label}>{recovery.label}</span>
      )}

      {viewMode && statusItems.viewMode ? (
        // The host's own 2D/3D observation: a fixed-width chip in the left
        // cluster, so "2D" and "3D · Perspective" occupy the same cell and a
        // switch never nudges the drafting chips. It is a readout, not a control;
        // the View tab's 2D/3D and Projection toggles are the controls.
        <output
          className="statusbar__view-mode"
          data-mode={viewMode.mode}
          title={t(viewMode.titleKey)}
          aria-label={t('status.view.aria')}
        >
          {t(viewMode.labelKey)}
        </output>
      ) : null}

      {/* The mechanical profile's two real document readouts. They sit after
          the space/view-mode cells and before the drafting group, in the normal
          layout flow, and disappear when the host reports no real fact. */}
      {mechanicalUnits !== null ? (
        <output
          className="statusbar__mech-chip statusbar__mech-unit"
          title={`${t('options.field.drawingUnit')}: ${mechanicalUnits}`}
          aria-label={`${t('options.field.drawingUnit')}: ${mechanicalUnits}`}
        >
          <span className="mono">{mechanicalUnits}</span>
        </output>
      ) : null}
      {mechanicalSelected > 0 ? (
        <output
          className="statusbar__mech-chip statusbar__mech-selection"
          title={t('properties.selected_count', { count: mechanicalSelected })}
          aria-label={t('properties.selected_count', { count: mechanicalSelected })}
          aria-live="polite"
        >
          <span className="mono">
            {t('properties.selected_count', { count: mechanicalSelected })}
          </span>
        </output>
      ) : null}
      {mechanical && simplifiedInterface ? (
        <output
          className="statusbar__mech-chip statusbar__mech-simplified"
          title={t('mechanical.menu.simplified_interface')}
          aria-label={t('mechanical.menu.simplified_interface')}
        >
          <span>{t('mechanical.menu.simplified_interface')}</span>
        </output>
      ) : null}

      <div className="statusbar__group" role="group" aria-label={t('status.drafting')}>
        {grid ? (
          statusItems.grid ? (
            <Toggle
              label={t('status.toggle.grid')}
              on={grid.on}
              disabled={grid.disabled}
              title={`${t('status.toggle.grid')} (F7)`}
              onClick={() => dispatchGrid(shell.runCommand)}
            />
          ) : null
        ) : null}
        {snapGrid ? (
          statusItems.snap ? (
            <Toggle
              label={t('status.toggle.snap')}
              on={snapGrid.on}
              disabled={snapGrid.disabled}
              title={snapGridTitle}
              onClick={() => dispatchGridSnap(shell.runCommand)}
            />
          ) : null
        ) : null}
        {ortho ? (
          statusItems.ortho ? (
            <Toggle
              label={t('status.toggle.ortho')}
              on={ortho.on}
              disabled={ortho.disabled}
              title={`${t('status.toggle.ortho')} (F8)`}
              onClick={() => dispatchOrtho(shell.runCommand)}
            />
          ) : null
        ) : null}
        {polar ? (
          statusItems.polar ? (
            <Toggle
              label={t('status.toggle.polar')}
              on={polar.on}
              disabled={polar.disabled}
              title={`${t('status.toggle.polar')} (F10)`}
              onClick={() => dispatchPolarTracking(shell.status, shell.runCommand)}
            />
          ) : null
        ) : null}
        {objectSnap ? (
          statusItems.osnap ? (
            <Toggle
              label={t('status.toggle.osnap')}
              on={objectSnap.on}
              disabled={objectSnap.disabled}
              title={`${t('status.toggle.osnap')} (F3)`}
              onClick={() => dispatchObjectSnap(shell.runCommand)}
            />
          ) : null
        ) : null}
        {snapKindKey ? (
          <span className="statusbar__snap-kind" title={t('overlay.snap_hints')}>
            {t(snapKindKey)}
          </span>
        ) : null}
        {hoverPreview ? (
          statusItems.hoverPreview ? (
            <Toggle
              label={t('status.toggle.hover_preview')}
              on={hoverPreview.on}
              disabled={hoverPreview.disabled}
              title={t(hoverPreview.on ? 'status.toggle.hover_preview_on' : 'status.toggle.hover_preview_off')}
              onClick={() => dispatchHoverPreview(shell.runCommand)}
            />
          ) : null
        ) : null}
        {selectionCycling ? (
          <Toggle
            label={t('status.toggle.selection_cycling')}
            on={selectionCycling.enabled}
            disabled={!shell.canCommand('SETVAR SELECTIONCYCLING 0')}
            title={t(selectionCycling.enabled
              ? 'status.selection_cycling.on'
              : 'status.selection_cycling.off')}
            onClick={() => {
              const command = selectionCyclingToggleCommand(shell.status);
              if (command !== null) shell.runCommand(command);
            }}
          />
        ) : null}
        {selectionBadge !== null ? (
          selectionCycleAction !== null ? (
            // The `SC i/n` badge, from the host's real stack: the size of the
            // overlap set at the live cursor and the candidate `Shift+Space`
            // last selected (`–/n` before the first step). Clicking it sends
            // the very same `cycle_selection` input as `Shift+Space`.
            <button
              type="button"
              className="ui-button ui-button--xs statusbar__snap-kind statusbar__selection-cycle"
              data-selection-cycle={selectionBadge.index === null ? 'idle' : 'live'}
              title={selectionBadgeTitle ?? undefined}
              aria-label={selectionBadgeTitle ?? undefined}
              onMouseDown={event => { event.preventDefault(); }}
              onClick={cycleSelectionOnce}
            >
              {selectionBadgeBody}
            </button>
          ) : (
            // No session input channel: the same readout stays a labelled
            // read-only output and never fakes a cycle.
            <output
              className="statusbar__snap-kind statusbar__selection-cycle"
              data-selection-cycle={selectionBadge.index === null ? 'idle' : 'live'}
              data-selection-cycle-readonly="true"
              title={selectionBadgeTitle ?? undefined}
              aria-label={selectionBadgeTitle ?? undefined}
            >
              {selectionBadgeBody}
            </output>
          )
        ) : null}
      </div>

      {annotationScale !== null || scaleChoices.length > 0 ? (
        // The real active annotation scale (the drawing's CANNOSCALE name) and
        // its selector over the drawing's real `cad_status.scales` rows. A
        // choice sends `CANNOSCALE <name>` through the ordinary command funnel
        // and the displayed value is read back from `cad_status` — never
        // optimistically mirrored. SCALELISTEDIT stays the scale-list editor.
        <span
          role="group"
          className="statusbar__scale"
          data-scale-active={annotationScale === null ? 'unset' : scaleNamed ? 'named' : 'fallback'}
          title={t('status.annotation_scale.title')}
          aria-label={`${t('status.annotation_scale')}: ${annotationScale ?? t('status.annotation_scale.unset')}`}
        >
          <Icon name="scale" size={13} />
          {annotationScale !== null ? <span className="mono">{annotationScale}</span> : null}
          {scaleChoices.length > 0 ? (
            <select
              className="mono statusbar__scale-select"
              aria-label={t('status.annotation_scale.select')}
              title={t('status.annotation_scale.title')}
              value={scaleSelected}
              disabled={!shell.canCommand('CANNOSCALE 1:1')}
              onChange={event => {
                const command = cannoScaleCommand(event.target.value);
                if (command !== null) shell.runCommand(command);
              }}
            >
              <option value="" disabled>
                {t(scaleSelected === ''
                  ? 'status.annotation_scale.choose'
                  : 'status.annotation_scale.select_placeholder')}
              </option>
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
          ) : (
            <span className="statusbar__scale-hint" title={t('status.annotation_scale.no_scales')}>
              {t('status.annotation_scale.no_scales_short')}
            </span>
          )}
          {shell.canCommand('SCALELISTEDIT') ? (
            <button
              type="button"
              className="statusbar__scale-open"
              title={t('status.annotation_scale.edit_list')}
              aria-label={t('status.annotation_scale.edit_list')}
              onMouseDown={event => { event.preventDefault(); }}
              onClick={() => shell.runCommand('SCALELISTEDIT')}
            >
              <Icon name="more" size={12} />
            </button>
          ) : null}
        </span>
      ) : null}

      {/* The active tool's chip and its parameter rows follow the drafting
          toggles. Everything from here on may change width, so it can only push
          items that are already to its right — never the fixed left anchor. */}
      {tool && toolNameKey ? (
        <span className="statusbar__tool" title={toolTitle}>
          <Icon name="snap" size={13} />
          {t(toolNameKey)}
          <span className="mono">
            {toolOpenEnded ? t('tool.open_ended') : t('tool.points', { count: toolPoints })}
          </span>
        </span>
      ) : null}

      {/* The active tool's parameter rows. Ten HATCH rows do not fit beside the
          drafting chips, the readout, the tool chip and the right-hand utilities
          on a narrow window, so this is the one part of the bar that scrolls: a
          bounded `min-width` keeps it from pushing the utilities off the edge, and
          `overflow-x` reveals the rest instead of clipping it. Each control keeps
          its own 20px height and its own label, so the strip still reads as one
          line. */}
      <div
        ref={paramsStrip}
        className={parameterControls.length > 0 ? 'statusbar__params' : 'statusbar__params is-empty'}
        onWheel={scrollParams}
      >
        {parameterControls}
      </div>

      <span className="statusbar__spacer" />

      {shell.errorText ? (
        bannerTone(shell.errorText) === 'error' ? (
          // The red line is the trigger, not the whole story: the technical string
          // is hard-clipped at 44ch, so the button opens the copyable dialog with
          // the same host sentence plus any detail the store can add.
          <button
            type="button"
            className="statusbar__error"
            role="alert"
            title={shell.errorText}
            aria-label={`${t('error.status.open')}: ${bannerText}`}
            onClick={() => reportError({ kind: 'host', message: shell.errorText, detail: shell.errorText })}
          >
            <Icon name="alert" size={13} />
            {bannerText}
          </button>
        ) : (
          <span
            className={`statusbar__notice statusbar__notice--${bannerTone(shell.errorText)}`}
            role="status"
            title={shell.errorText}
          >
            <Icon name={bannerTone(shell.errorText) === 'success' ? 'check' : 'alert'} size={13} />
            {bannerText}
          </span>
        )
      ) : null}

      <div className="statusbar__group statusbar__group--end">
        {/* The tray's icon/notification cluster. `TRAYSETTINGS` (the session flag
            this group reads through `cad_status.traySettings`) shows or hides it;
            every hidden control keeps a typed spelling (OPTIONS, COMMANDLINE,
            CLEANSCREENON/OFF, the palette words), so turning the tray off never
            strands an action. */}
        {trayVisible ? (
          <>
            {/* AutoCAD's workspace switching entry: opens the real chrome-local
                workspace selector (same surface as the typed WORKSPACE selector). */}
            <IconButton
              className="statusbar__workspace-switch"
              icon="swap"
              size="sm"
              iconSize={13}
              label={t('status.workspace')}
              title={`${t('status.workspace')}: ${workspaceLabel} (WORKSPACE)`}
              onClick={() => shell.runCommand('WORKSPACE')}
            />
            {/* The gear opens the real Options window (the same host-owned popup the
                File ribbon entry and the typed `OPTIONS` selector open). */}
            <Button
              className="statusbar__workspace"
              variant="ghost"
              size="sm"
              icon="settings"
              iconSize={13}
              title={`${t(OPTIONS_KEYS.title)} (OPTIONS)`}
              onClick={shell.openOptionsPopup}
            >
              {t(OPTIONS_KEYS.title)}
            </Button>
            {statusItems.commandLine && (
              <Toggle
                label={t('status.command_line')}
                on={shell.commandLineOpen}
                title={`${t('status.command_line')} (Ctrl+9)`}
                onClick={() => shell.setCommandLineOpen(!shell.commandLineOpen)}
              />
            )}
            {/* The near-cursor prompt switch (`DYNPROMPT`). It is the same
                chrome-local flag the typed word and `DYNPROMPT 0|OFF` / `1|ON`
                set; the coordinate readout and the command window's prompt row
                are deliberately unaffected. */}
            {statusItems.dynamicPrompt && (
              <Toggle
                label={t('status.toggle.dynamic_prompt')}
                on={shell.status?.dynamicPrompt !== false}
                title={`${t('status.toggle.dynamic_prompt')} (DYNPROMPT)`}
                onClick={() => shell.setDynamicPrompt('toggle')}
              />
            )}
            {statusItems.cleanScreen && (
              <Toggle
                label={t('status.clean_screen')}
                on={shell.cleanScreen}
                title={`${t('status.clean_screen')} (Ctrl+0)`}
                onClick={() => shell.setCleanScreen(!shell.cleanScreen)}
              />
            )}
            {/* A `dom-canvas` carrier has no host-side document state for these two
                palettes to project, so their toggles are not offered at all — an
                absent toggle, never a chip that opens an empty panel. The carrier rule
                is the shared `palettesOffered` helper (the palette windows behind these
                chips ask the same one). Any other carrier (and an older chrome state
                without the flag) keeps them. */}
            {palettesOffered(shell) ? (
              <>
                {statusItems.properties && (
                  <Toggle
                    label={t('properties.panel')}
                    on={shell.propertiesOpen}
                    title={t('properties.panel')}
                    onClick={() => shell.setPropertiesOpen(!shell.propertiesOpen)}
                  />
                )}
                {statusItems.fileInfo && (
                  <Toggle
                    label={t('fileinfo.title')}
                    on={shell.fileInfoOpen}
                    title={t('fileinfo.title')}
                    onClick={() => shell.setFileInfoOpen(!shell.fileInfoOpen)}
                  />
                )}
                {statusItems.diagnostics && (
                  <Toggle
                    label={t('diagnostics.title')}
                    on={shell.diagnosticsOpen}
                    title={t('diagnostics.title')}
                    onClick={() => shell.setDiagnosticsOpen(!shell.diagnosticsOpen)}
                  />
                )}
              </>
            ) : null}
          </>
        ) : null}
        {/* The tray's own settings entry stays visible while the tray is hidden —
            it is the way back, and the typed word opens the same surface. */}
        <IconButton
          className="statusbar__tray-settings"
          icon="more"
          size="sm"
          iconSize={13}
          label={t('tray.title')}
          title={`${t('tray.title')} (TRAYSETTINGS)`}
          onClick={openTraySettings}
        />
        {/* AutoCAD's rightmost Customization entry: a real icon button opening
            the same status-bar customization menu as the right-click. The menu
            model and actions live in the shared hook; this only anchors it. */}
        <IconButton
          className="statusbar__customize"
          icon="menu"
          size="sm"
          iconSize={13}
          label={t('status.customize.title')}
          title={t('status.customize.title')}
          onClick={statusBarMenu.onCustomizeClick}
        />
      </div>
      {statusBarMenu.menu}
    </div>
  );
}

/**
 * The annotation-scale label: the host's real `activeScale.name`, or `null`
 * when the block is absent/null or its name is blank. Never a guessed default
 * (an older host without `activeScale` shows no readout).
 */
export function statusBarAnnotationScaleLabel(
  status: Parameters<typeof activeScaleOf>[0],
): string | null {
  const scale = activeScaleOf(status);
  if (!scale || typeof scale.name !== 'string') return null;
  const name = scale.name.trim();
  return name.length > 0 ? name : null;
}


/**
 * The grip badge's title: the mode, the real key that changes it, and — when the
 * active mode's commit is not implemented — the pending sentence naming why.
 *
 * The key sentence is the shell's own route (`Space`/`Enter` send the same
 * `CONFIRM` the command line does, `C` sends `GRIPCOPY` and `B` sends
 * `GRIPBASE`), so the title never promises a gesture the chrome does not send.
 */
export function statusBarGripTitle(
  badge: GripSessionBadge,
  t: (key: string, params?: Record<string, unknown> | null) => string,
): string {
  const mode = t(badge.labelKey);
  const head = t('status.grip_session.title', { mode, count: badge.hotCount });
  return badge.pendingKey === null ? head : `${head} — ${t(badge.pendingKey, { mode })}`;
}

/** The read-only viewer's compact status bar: state, coordinates, banner and
 * the properties toggle; no drafting/edit/command controls. */
function ViewerStatusBar() {
  const { t } = useI18n();
  const shell = useShell();
  const worldCursor = useSyncExternalStore(
    volatileStatusStore.subscribe,
    volatileStatusStore.getCursor,
    volatileStatusStore.getCursor,
  );
  const bannerText = shell.errorText ? statusBannerText(shell.errorText, t) : '';
  const stateLabel = shell.error && bannerTone(shell.error) === 'error'
    ? t('diagnostics.severity.error')
    : shell.pollError ? t('diagnostics.severity.error')
      : shell.loading ? t('import.panel')
        : shell.documentVisible ? t('status.ready') : t('plot.no_document');
  return (
    <div className="region region--status statusbar app-region" role="contentinfo">
      <span className="statusbar__state" aria-live="polite">{stateLabel}</span>
      <output className="statusbar__coords" title={t(worldCursor.hintKey)} aria-label={t('status.coordinates')}>
        <Icon name="snap" size={13} />
        <span className="mono">{worldCursor.text}</span>
      </output>
      <span className="statusbar__spacer" />
      {shell.errorText ? (
        <span
          className={`statusbar__notice statusbar__notice--${bannerTone(shell.errorText)}`}
          role="status"
          title={shell.errorText}
        >
          <Icon name="alert" size={13} />
          {bannerText}
        </span>
      ) : null}
      <div className="statusbar__group statusbar__group--end">
        <Toggle
          label={t('properties.panel')}
          on={shell.propertiesOpen}
          title={t('properties.panel')}
          onClick={() => shell.setPropertiesOpen(!shell.propertiesOpen)}
        />
      </div>
    </div>
  );
}
