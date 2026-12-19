// SelectionCyclingList: the simplified overlap candidate list box.
//
// The rows are the host's real candidate labels (`cad_status.selectionCycling
// .candidateRows`), drawn only while the display options are on and the real
// stack holds more than one object. The row at the host's live `index` is
// highlighted; clicking any row sends the **same** `cycle_selection` input
// `Shift+Space` sends (the host resolves the next real candidate itself — this
// list never selects by injected identity).
//
// Keyboard: the box takes no focus and no key handler. Rows are not tab stops
// and a press is prevented from moving focus, so typing in the command line
// never loses a keystroke to the list. When the shell has no session input
// channel (or the lane refuses a click) the box says it is read-only instead
// of pretending a step happened.
import { useEffect, useState } from 'react';
import { useI18n, useShell } from '../context.ts';
import { selectionCyclingList } from '../cad/cad-status-shape.ts';
import { selectionCycleCandidateLabel } from '../cad/selection-cycle-list.ts';
import './selection-cycle-list.css';

export function SelectionCycleList() {
  const { t } = useI18n();
  const shell = useShell();
  const list = selectionCyclingList(shell.status);
  const cycleSelection = shell.cycleSelection;
  const [channelUnavailable, setChannelUnavailable] = useState(false);
  const signature = list === null
    ? ''
    : `${list.index ?? '-'}:${list.rows.map(row => row.index).join(',')}`;
  useEffect(() => {
    setChannelUnavailable(false);
  }, [signature]);
  // No real candidate stack, or a carrier/layout without desktop chrome: the
  // box is absent, never an empty placeholder.
  if (list === null || shell.mobile || shell.viewerMode) return null;
  const readOnly = cycleSelection === null || channelUnavailable;
  const cycleOnce = () => {
    if (cycleSelection === null) return;
    setChannelUnavailable(!cycleSelection());
  };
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
        <span className="mono selection-cycle-list__count">
          {list.index === null
            ? t('status.selection_cycling.badge_idle', { count: list.rows.length })
            : t('status.selection_cycling.badge', {
              index: list.index + 1,
              count: list.rows.length,
            })}
        </span>
      </div>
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
                data-candidate-index={row.index}
                data-active={active ? 'true' : 'false'}
                disabled={cycleSelection === null}
                title={label}
                onMouseDown={event => { event.preventDefault(); }}
                onClick={cycleOnce}
              >
                <span className="mono selection-cycle-list__index">{row.index + 1}</span>
                <span className="selection-cycle-list__label">{label}</span>
              </button>
            </li>
          );
        })}
      </ul>
      {readOnly ? (
        <p className="selection-cycle-list__readonly" role="note">
          {t('status.selection_cycling.read_only')}
        </p>
      ) : null}
    </div>
  );
}
