// SelectionCyclingList: the overlap candidate list box (`SELECTIONCYCLING = 1`)
// and the floating candidate dialog (`SELECTIONCYCLING = 2`).
//
// The rows are the host's real candidate labels (`cad_status.selectionCycling
// .candidateRows`), drawn only while the display options are on and the real
// stack holds more than one object. The row at the host's live `index` is
// highlighted. Value 2 opens the floating dialog; values 0/1 keep the
// simplified list box, and a host without real `candidateRows` renders nothing
// rather than an invented placeholder.
//
// This session has no direct candidate-select wire: the only real path is the
// `cycle_selection` input `Shift+Space` sends (the host resolves the next real
// candidate itself). Clicking/double-clicking a row, pressing Enter, and
// Shift+Space all send that same input; activating a row therefore steps the
// host's stack instead of selecting an arbitrary row by injected identity, and
// the dialog copy says so. Escape closes the dialog without sending anything,
// so the selection is unchanged.
//
// The box/dialog takes no focus, is never a tab stop and never removes keys
// from the command line: row presses are prevented from moving focus, and the
// dialog's Enter/Escape listener (`shell/use-selection-cycle-dialog.ts`)
// ignores text-entry targets and host popups. A click that the session lane
// refuses reports read-only instead of pretending a step happened.
import { useEffect, useId, useState } from 'react';
import type { MouseEvent } from 'react';
import { useI18n, useShell } from '../context.ts';
import {
  selectionCycleStepsTo,
  selectionCyclingList,
  selectionCyclingModal,
} from '../cad/cad-status-shape.ts';
import { selectionCycleCandidateLabel } from '../cad/selection-cycle-list.ts';
import { useSelectionCycleDialogKeys } from '../shell/use-selection-cycle-dialog.ts';
import './selection-cycle-list.css';

export function SelectionCycleList() {
  const { t } = useI18n();
  const shell = useShell();
  const titleId = useId();
  const hintId = useId();
  const list = selectionCyclingList(shell.status);
  const modal = selectionCyclingModal(shell.status);
  const cycleSelection = shell.cycleSelection;
  const [channelUnavailable, setChannelUnavailable] = useState(false);
  const [dismissed, setDismissed] = useState(false);
  const value = shell.status?.selectionCycling?.value;
  const signature = list === null
    ? ''
    : `${value ?? ''}:${list.index ?? '-'}:${list.rows.map(row =>
      `${row.index}/${row.kind}/${row.layer}/${row.handle ?? ''}/${row.instance ?? ''}/${row.subElement ?? ''}`,
    ).join('|')}`;
  useEffect(() => {
    setChannelUnavailable(false);
    setDismissed(false);
  }, [signature]);
  // Activate a row (or Enter with no event) through the one real input channel.
  // A clicked row cycles the host's stack forward to that row with the same
  // `cycle_selection` step `Shift+Space` sends (there is no direct-select
  // wire); Enter advances one step. A double click emits two clicks; the first
  // one already stepped, so a later detail ignores this press instead of
  // cycling twice. `false` reports the lane refused (read-only).
  const cycleOnce = (event?: MouseEvent<HTMLButtonElement>): boolean => {
    if (event?.detail !== undefined && event.detail > 1) return false;
    if (cycleSelection === null) return false;
    const rowTarget = event?.currentTarget?.dataset?.candidateIndex;
    const target = rowTarget === undefined ? null : Number(rowTarget);
    const steps = target === null || list === null
      ? 1
      : (selectionCycleStepsTo(list, target) ?? 1);
    if (steps <= 0) return true;
    let accepted = true;
    for (let step = 0; step < steps; step += 1) {
      if (!cycleSelection()) { accepted = false; break; }
    }
    setChannelUnavailable(!accepted);
    return accepted;
  };
  const isModal = modal !== null;
  useSelectionCycleDialogKeys({
    active: isModal && !dismissed && list !== null && !shell.mobile && !shell.viewerMode,
    popupOpen: shell.popupOpen,
    canCycle: cycleSelection !== null,
    onCycle: cycleOnce,
    onClose: () => setDismissed(true),
  });
  // No real candidate stack, or a carrier/layout without desktop chrome: the
  // box/dialog is absent, never an empty placeholder.
  if (list === null || shell.mobile || shell.viewerMode) return null;
  // Escape closes the value-2 dialog locally until the host reports a new
  // candidate state (new stack or live index).
  if (isModal && dismissed) return null;
  const readOnly = cycleSelection === null || channelUnavailable;
  const countText = list.index === null
    ? t('status.selection_cycling.badge_idle', { count: list.rows.length })
    : t('status.selection_cycling.badge', {
      index: list.index + 1,
      count: list.rows.length,
    });
  const rows = (
    <ul
      className="selection-cycle-list__rows"
      role="listbox"
      aria-label={t('status.selection_cycling.list_aria', { count: list.rows.length })}
    >
      {list.rows.map(row => {
        const active = list.index === row.index;
        const label = selectionCycleCandidateLabel(row, t);
        return (
          <li key={row.index} className="selection-cycle-list__item" role="presentation">
            <button
              type="button"
              role="option"
              className={[
                'selection-cycle-list__row',
                active ? 'is-active' : '',
              ].filter(Boolean).join(' ')}
              tabIndex={-1}
              aria-selected={active}
              aria-current={active ? 'true' : undefined}
              aria-label={label}
              data-candidate-index={row.index}
              data-active={active ? 'true' : 'false'}
              disabled={cycleSelection === null}
              title={label}
              onMouseDown={event => { event.preventDefault(); }}
              onClick={cycleOnce}
              onDoubleClick={event => { event.preventDefault(); }}
            >
              <span className="mono selection-cycle-list__index">{row.index + 1}</span>
              <span className="selection-cycle-list__label">{label}</span>
            </button>
          </li>
        );
      })}
    </ul>
  );
  if (isModal) {
    return (
      <div
        className="selection-cycle-list selection-cycle-list--dialog"
        role="dialog"
        aria-modal="false"
        aria-labelledby={titleId}
        aria-describedby={hintId}
        data-selection-cycle-list=""
        data-selection-cycle-modal=""
        data-selection-cycle-readonly={readOnly ? 'true' : undefined}
        onMouseDown={event => { event.preventDefault(); }}
      >
        <div className="selection-cycle-list__head">
          <span id={titleId} className="selection-cycle-list__title">
            {t('status.selection_cycling.list_title')}
          </span>
          <span className="mono selection-cycle-list__count">{countText}</span>
          <button
            type="button"
            className="selection-cycle-list__close"
            tabIndex={-1}
            aria-label={t('status.selection_cycling.dialog_close')}
            title={t('status.selection_cycling.dialog_close')}
            onMouseDown={event => { event.preventDefault(); }}
            onClick={() => setDismissed(true)}
          >
            <span aria-hidden="true">×</span>
          </button>
        </div>
        <p id={hintId} className="selection-cycle-list__hint">
          {t('status.selection_cycling.dialog_hint')}
        </p>
        {rows}
        {readOnly ? (
          <p className="selection-cycle-list__readonly" role="note">
            {t('status.selection_cycling.read_only')}
          </p>
        ) : null}
      </div>
    );
  }
  return (
    <div
      className="selection-cycle-list"
      role="group"
      aria-label={t('status.selection_cycling.list_label')}
      data-selection-cycle-list=""
      data-selection-cycle-readonly={readOnly ? 'true' : undefined}
    >
      <div className="selection-cycle-list__head">
        <span className="selection-cycle-list__title">
          {t('status.selection_cycling.list_title')}
        </span>
        <span className="mono selection-cycle-list__count">{countText}</span>
      </div>
      {rows}
      {readOnly ? (
        <p className="selection-cycle-list__readonly" role="note">
          {t('status.selection_cycling.read_only')}
        </p>
      ) : null}
    </div>
  );
}
