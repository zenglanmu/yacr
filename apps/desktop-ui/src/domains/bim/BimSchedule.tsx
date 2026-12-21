// The BIM tray's live component schedule.
//
// It reads the **same** `cad_bim_query` answer the browse panel reads (the page
// and the document-wide facet summary ride one round trip), so the schedule has
// no second data path: grouping, counts and rows are the host's own values, and
// pressing a row asks the host to select that component's geometry ids.
//
// The panel is a report, not an editor. It never derives geometry, never counts
// a component the host did not list, and keeps every unavailable state explicit:
// `unsupported-runtime: bimQuery` is shown with its raw marker, `cad_waiting` is
// "still loading", and an empty document is distinct from an empty drill-down.
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import {
  BIM_PAGE_SIZE,
  BIM_UNSUPPORTED_MARKER,
  bimPageInfo,
} from '../../bim/bim-query.ts';
import { createBimStore } from '../../bim/bim-store.ts';
import type { BimStore } from '../../bim/bim-store.ts';
import { BIM_UNSET_KEY, bimTotalsView } from '../../bim/bim-view.ts';
import type { BimFacetGroupKind } from '../../bim/bim-query.ts';
import { activeSpaceOf } from '../../cad/cad-status.ts';
import {
  SCHEDULE_GROUPS,
  bimExportCommand,
  bimExportReady,
  bimTableCommand,
  bimTableReady,
  scheduleActiveKey,
  scheduleFilter,
  scheduleGroupLabelKey,
  scheduleGroups,
  scheduleRows,
} from './schedule-model.ts';

/** Render one optional field through the shared "unset" sentence. */
function fieldText(t: (key: string) => string, field: { readonly value: string; readonly unset: boolean }): string {
  return field.unset ? t(BIM_UNSET_KEY) : field.value;
}

export function BimScheduleBody() {
  const { t } = useI18n();
  const shell = useShell();
  const storeRef = useRef<BimStore | null>(null);
  if (!storeRef.current) storeRef.current = createBimStore(invoke);
  const store = storeRef.current;
  const state = useSyncExternalStore(store.subscribe, store.getState);
  const [kind, setKind] = useState<BimFacetGroupKind>('category');
  const [exportPath, setExportPath] = useState('');
  const [tableX, setTableX] = useState('35');
  const [tableY, setTableY] = useState('200');

  useEffect(() => {
    void store.load();
    return () => store.dispose();
  }, [store]);

  // A different drawing is the only honest "these counts describe another
  // document" signal. The status poll itself must not re-read.
  const documentLabel = shell.documentLabel ?? null;
  const seenDocument = useRef(documentLabel);
  useEffect(() => {
    if (seenDocument.current === documentLabel) return;
    seenDocument.current = documentLabel;
    store.reset();
    void store.load();
  }, [documentLabel, store]);

  const groups = useMemo(() => scheduleGroups(state.summary, kind), [state.summary, kind]);
  const rows = useMemo(() => scheduleRows(state.rows, kind), [state.rows, kind]);
  const active = scheduleActiveKey(state.filter, kind);
  const totals = bimTotalsView(state.summary?.total ?? null, state.filter, state.page, state.queriedFilter);
  const info = bimPageInfo(state.page?.total ?? 0, state.page?.offset ?? 0, state.page?.limit ?? BIM_PAGE_SIZE);
  const busy = state.busy;
  const firstRead = (state.phase === 'idle' || state.phase === 'loading') && state.page === null;

  const chooseKind = (next: BimFacetGroupKind) => {
    setKind(next);
    // A new grouping shows every component again: keeping the old field's facet
    // would label the table with a value from a column that is no longer shown.
    store.setFilter(scheduleFilter(next, null));
  };

  const chooseGroup = (key: string | null) => {
    store.setFilter(scheduleFilter(kind, key));
  };

  const refresh = () => {
    if (!busy) void store.refresh();
  };

  // The export is document-wide (empty filter, every BIM component), so the
  // disabled reason uses the document summary total, never the drill-down's
  // matched rows. The button only builds the typed line; the one command funnel
  // owns admission and the host owns the write and its refusal.
  const exportCommand = bimExportCommand(exportPath);
  const exportTotal = state.summary?.total ?? null;
  const exportAdmitted = shell.canCommand('BIMEXPORT');
  const canExport = bimExportReady({
    path: exportPath,
    documentOpen: documentLabel !== null,
    commandAdmitted: exportAdmitted,
    componentTotal: exportTotal,
  });
  const exportPathInvalid = exportPath.trim() !== '' && exportCommand === null;
  const runExport = () => {
    if (!canExport || exportCommand === null) return;
    shell.runCommand(exportCommand);
  };

  // One static paper table on the active sheet, derived from the document-wide
  // BIM rows (never the current drill-down). It is a snapshot, not a schedule
  // object: nothing updates it later and it creates no BIM row. The paper-space
  // gate, the empty-document gate and the coordinate grammar only disable the
  // button; the host still owns every semantic refusal and the one funnel shows
  // its sentence.
  const paperSpace = activeSpaceOf(shell.status).kind === 'paper';
  const tableCommand = bimTableCommand(tableX, tableY);
  const tableAdmitted = shell.canCommand('BIMTABLE');
  const canWriteTable = bimTableReady({
    x: tableX,
    y: tableY,
    documentOpen: documentLabel !== null,
    paperSpace,
    commandAdmitted: tableAdmitted,
    componentTotal: exportTotal,
  });
  const tableInvalid = tableCommand === null;
  const runTable = () => {
    if (!canWriteTable || tableCommand === null) return;
    shell.runCommand(tableCommand);
  };

  return (
    <div className="bim-schedule">
      <div className="bim-schedule__head">
        <label className="bim-schedule__group">
          <span>{t('bim.schedule.group_by')}</span>
          <select
            className="bim-schedule__select"
            value={kind}
            aria-label={t('bim.schedule.group_by')}
            onChange={event => chooseKind(event.currentTarget.value as BimFacetGroupKind)}
          >
            {SCHEDULE_GROUPS.map(group => (
              <option key={group} value={group}>{t(scheduleGroupLabelKey(group))}</option>
            ))}
          </select>
        </label>
        <button
          type="button"
          className="concept-panel__action"
          disabled={busy}
          onClick={refresh}
        >
          {t('bim.refresh')}
        </button>
      </div>

      <div className="bim-schedule__export">
        <label className="bim-schedule__export-path">
          <span>{t('bim.schedule.export_path')}</span>
          <input
            type="text"
            className="bim-schedule__input"
            value={exportPath}
            placeholder={t('bim.schedule.export_placeholder')}
            aria-label={t('bim.schedule.export_path')}
            onChange={event => setExportPath(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key !== 'Enter') return;
              event.preventDefault();
              runExport();
            }}
          />
        </label>
        <button
          type="button"
          className="concept-panel__action"
          disabled={!canExport}
          onClick={runExport}
        >
          {t('bim.schedule.export')}
        </button>
      </div>
      <p className="concept-panel__hint">{t('bim.schedule.export_hint')}</p>
      {documentLabel === null ? (
        <p className="concept-panel__hint">{t('bim.schedule.export_no_document')}</p>
      ) : null}
      {documentLabel !== null && !exportAdmitted ? (
        <p className="concept-panel__hint">{t('bim.schedule.export_unavailable')}</p>
      ) : null}
      {documentLabel !== null && exportPathInvalid ? (
        <p className="concept-panel__hint" role="alert">{t('bim.schedule.export_path_invalid')}</p>
      ) : null}
      {documentLabel !== null && exportTotal === 0 ? (
        <p className="concept-panel__hint">{t('bim.schedule.export_empty')}</p>
      ) : null}

      <div className="bim-schedule__export">
        <label className="bim-schedule__export-path">
          <span>{t('bim.schedule.table_x')}</span>
          <input
            type="number"
            step="any"
            className="bim-schedule__input"
            value={tableX}
            aria-label={t('bim.schedule.table_x')}
            onChange={event => setTableX(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key !== 'Enter') return;
              event.preventDefault();
              runTable();
            }}
          />
        </label>
        <label className="bim-schedule__export-path">
          <span>{t('bim.schedule.table_y')}</span>
          <input
            type="number"
            step="any"
            className="bim-schedule__input"
            value={tableY}
            aria-label={t('bim.schedule.table_y')}
            onChange={event => setTableY(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key !== 'Enter') return;
              event.preventDefault();
              runTable();
            }}
          />
        </label>
        <button
          type="button"
          className="concept-panel__action"
          disabled={!canWriteTable}
          onClick={runTable}
        >
          {t('bim.schedule.table')}
        </button>
      </div>
      <p className="concept-panel__hint">{t('bim.schedule.table_hint')}</p>
      {documentLabel === null ? (
        <p className="concept-panel__hint">{t('bim.schedule.table_no_document')}</p>
      ) : null}
      {documentLabel !== null && !paperSpace ? (
        <p className="concept-panel__hint">{t('bim.schedule.table_no_sheet')}</p>
      ) : null}
      {documentLabel !== null && !tableAdmitted ? (
        <p className="concept-panel__hint">{t('bim.schedule.table_unavailable')}</p>
      ) : null}
      {documentLabel !== null && tableInvalid ? (
        <p className="concept-panel__hint" role="alert">{t('bim.schedule.table_invalid')}</p>
      ) : null}
      {documentLabel !== null && exportTotal === 0 ? (
        <p className="concept-panel__hint">{t('bim.schedule.table_empty')}</p>
      ) : null}

      {state.phase === 'unsupported' ? (
        <p className="concept-panel__hint" role="status">
          {t('bim.schedule.unsupported')}
          {' '}
          <code>{state.error?.reason ?? BIM_UNSUPPORTED_MARKER}</code>
        </p>
      ) : null}

      {state.phase === 'waiting' ? (
        <p className="concept-panel__hint" role="status">{t('bim.schedule.waiting')}</p>
      ) : null}

      {state.phase === 'error' && state.summary === null && state.rows.length === 0 ? (
        <p className="concept-panel__hint" role="alert">
          {t('bim.read_failed', { reason: state.error?.reason ?? '' })}
        </p>
      ) : null}

      {!firstRead && state.phase !== 'unsupported' && state.phase !== 'waiting'
        && !(state.phase === 'error' && state.summary === null && state.rows.length === 0) ? (
          <>
            <p className="concept-panel__hint">
              {t('bim.summary.total', { count: totals.total })}
              {totals.matched !== null ? ` · ${t('bim.summary.matched', { count: totals.matched })}` : ''}
            </p>

            <div className="bim-schedule__groups" role="group" aria-label={t(scheduleGroupLabelKey(kind))}>
              <button
                type="button"
                className={['bim-schedule__group-row', active === null ? 'is-on' : ''].filter(Boolean).join(' ')}
                aria-pressed={active === null}
                onClick={() => chooseGroup(null)}
              >
                <span>{t('bim.schedule.all')}</span>
                <span className="bim-schedule__count">{totals.total}</span>
              </button>
              {groups.map(group => {
                const on = active === group.key;
                const name = group.name ?? t(BIM_UNSET_KEY);
                return (
                  <button
                    key={group.key}
                    type="button"
                    className={['bim-schedule__group-row', on ? 'is-on' : ''].filter(Boolean).join(' ')}
                    aria-pressed={on}
                    title={t(on ? 'bim.facet.remove' : 'bim.facet.filter_hint', { name })}
                    onClick={() => chooseGroup(on ? null : group.key)}
                  >
                    <span>{name}</span>
                    <span className="bim-schedule__count">{group.count}</span>
                  </button>
                );
              })}
            </div>

            {state.phase === 'empty' || state.phase === 'filtered-empty' ? (
              <p className="concept-panel__hint">
                {state.phase === 'filtered-empty' ? t('bim.no_match') : t('bim.empty')}
                {' '}
                {state.phase === 'filtered-empty' ? t('bim.no_match_hint') : t('bim.empty_hint')}
              </p>
            ) : null}

            {state.selectionError !== null ? (
              <p className="concept-panel__hint" role="alert">
                {t('bim.select_failed', { reason: state.selectionError })}
              </p>
            ) : null}

            {rows.length > 0 ? (
              <ul className="concept-rows bim-schedule__rows">
                {rows.map(row => (
                  <li key={row.key}>
                    <span className="concept-rows__label">
                      {fieldText(t, row.view.name)}
                      {' · '}
                      {fieldText(t, row.group)}
                    </span>
                    <span className="concept-rows__value">
                      {fieldText(t, row.view.level)}
                      {' · '}
                      {fieldText(t, row.view.type)}
                      {' · '}
                      {fieldText(t, row.view.material)}
                    </span>
                    <button
                      type="button"
                      className="concept-panel__action"
                      title={t('bim.row.select_hint')}
                      disabled={row.entityIds.length === 0}
                      onClick={() => { void store.select(row.entityIds); }}
                    >
                      {t('bim.schedule.select')}
                    </button>
                  </li>
                ))}
              </ul>
            ) : null}

            {info.total > 0 ? (
              <div className="bim-schedule__pager">
                <button
                  type="button"
                  className="concept-panel__action"
                  disabled={busy || !info.hasPrev}
                  onClick={() => store.setPage(Math.max(0, (state.page?.offset ?? 0) - (state.page?.limit ?? BIM_PAGE_SIZE)))}
                >
                  {t('bim.page.prev')}
                </button>
                <span className="concept-panel__hint">
                  {t('bim.page.range', { first: info.first, last: info.last, total: info.total })}
                </span>
                <button
                  type="button"
                  className="concept-panel__action"
                  disabled={busy || !info.hasNext}
                  onClick={() => store.setPage((state.page?.offset ?? 0) + (state.page?.limit ?? BIM_PAGE_SIZE))}
                >
                  {t('bim.page.next')}
                </button>
              </div>
            ) : null}

            <p className="concept-panel__hint">{t('bim.schedule.hint')}</p>
          </>
        ) : null}
    </div>
  );
}
