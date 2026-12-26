// The mechanical Weldment tray panel.
//
// Seven already-typed host command families share this panel:
// `STRUCTURALMEMBER <size>`, `ENDCAP <thickness>`,
// `GUSSET <height> <thickness>`, `WELDBEAD <leg> <length>`,
// `ENDTRIM <angle>`, `WELDPROFILE ADD|RENAME|DELETE` and the read-only
// `WELDCUTLISTEXPORT <path.csv>` CSV export (the same cut-list rows the paper
// `WELDCUTLIST` table prints). The panel only builds
// each line through the pure builders in `weldment.ts` and dispatches it on the
// one `cad_command` funnel; the host validates the document, the current
// selection and the ranges, and its refusal is shown verbatim. The profile
// section renders the real catalog read from `cad_status.weldProfiles[]` (no
// local copy is kept); selecting a row only pre-fills the rename/delete
// fields, each row carries an inline rename entry (round 113: pre-fill the
// current name, clear the new name, focus the new-name input and dispatch
// nothing) and a two-step inline delete (Delete, then Confirm delete) that
// dispatches the same `WELDPROFILE DELETE` line only on the second click. No
// model result is fabricated after a successful dispatch.
import React, { useRef, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { weldProfilesOf } from '../../cad/cad-status-shape.ts';
import {
  endCapCommand,
  endTrimCommand,
  gussetCommand,
  structuralMemberCommand,
  weldBeadCommand,
  weldCutListExportCommand,
  weldProfileAddCommand,
  weldProfileDeleteCommand,
  weldProfileRenameCommand,
  weldProfileSummary,
  weldmentPanelInvalidKey,
} from './weldment.ts';
import './mechanical-weldment-panel.css';

type WeldProfileKind = 'RECT' | 'TUBE';

/** The host's own sentence for a non-ack answer, never a re-worded refusal. */
function refusalText(answer: unknown, command: string): string {
  if (answer && typeof answer === 'object') {
    const record = answer as Record<string, unknown>;
    for (const key of ['error', 'reason', 'message']) {
      const value = record[key];
      if (typeof value === 'string' && value !== '') return value;
    }
  }
  return command;
}

export function WeldmentPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const hasDocument = (shell.status?.documentLabel ?? null) !== null;
  const profiles = weldProfilesOf(shell.status);
  const [memberSize, setMemberSize] = useState('');
  const [capThickness, setCapThickness] = useState('');
  const [gussetHeight, setGussetHeight] = useState('');
  const [gussetThickness, setGussetThickness] = useState('');
  const [weldLeg, setWeldLeg] = useState('');
  const [weldLength, setWeldLength] = useState('');
  const [trimAngle, setTrimAngle] = useState('');
  const [profileName, setProfileName] = useState('');
  const [profileKind, setProfileKind] = useState<WeldProfileKind>('RECT');
  const [profileFirst, setProfileFirst] = useState('');
  const [profileSecond, setProfileSecond] = useState('');
  const [renameFrom, setRenameFrom] = useState('');
  const [renameTo, setRenameTo] = useState('');
  const renameToRef = useRef<HTMLInputElement | null>(null);
  const [deleteName, setDeleteName] = useState('');
  const [pendingDelete, setPendingDelete] = useState<string | null>(null);
  const [exportPath, setExportPath] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  const member = structuralMemberCommand(memberSize);
  const cap = endCapCommand(capThickness);
  const gusset = gussetCommand(gussetHeight, gussetThickness);
  const weld = weldBeadCommand(weldLeg, weldLength);
  const trim = endTrimCommand(trimAngle);
  const profileAdd = weldProfileAddCommand(profileName, profileKind, profileFirst, profileSecond);
  const profileRename = weldProfileRenameCommand(renameFrom, renameTo);
  const profileDelete = weldProfileDeleteCommand(deleteName);
  const cutExport = weldCutListExportCommand(exportPath);
  const profileFirstLabel = profileKind === 'RECT'
    ? 'weldment.panel.profile.width'
    : 'weldment.panel.profile.side';
  const profileSecondLabel = profileKind === 'RECT'
    ? 'weldment.panel.profile.height'
    : 'weldment.panel.profile.wall';
  const locked = !hasDocument || busy;

  const selectProfile = (name: string) => {
    setRenameFrom(name);
    setDeleteName(name);
    setPendingDelete(null);
    setError('');
  };

  // The inline rename entry pre-fills only the old name, clears the new name
  // and moves focus to the new-name input. React state updates are batched
  // until after the click handler returns, and the input is already mounted,
  // so calling focus() synchronously here is safe regardless of update order.
  // It dispatches no command and does not touch the delete name.
  const beginRenameRow = (name: string) => {
    setRenameFrom(name);
    setRenameTo('');
    setError('');
    setPendingDelete(null);
    renameToRef.current?.focus();
  };

  const run = async (command: string | null, invalidKey = 'weldment.panel.invalid') => {
    setError('');
    if (!hasDocument) {
      setError(t('weldment.panel.no_document'));
      return;
    }
    if (command === null) {
      setError(t(invalidKey));
      return;
    }
    setBusy(true);
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(refusalText(answer, command));
      }
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="assembly-mates weldment-panel">
      <p className="concept-panel__hint">{t('weldment.panel.hint')}</p>

      {!hasDocument ? (
        <p className="concept-panel__hint" role="status">{t('weldment.panel.no_document')}</p>
      ) : null}

      <fieldset className="weldment-panel__section" disabled={locked}>
        <legend>{t('weldment.panel.member.heading')}</legend>
        <p className="concept-panel__hint">{t('weldment.panel.member.hint')}</p>
        <label className="assembly-mates__field">
          <span>{t('weldment.panel.member.size')}</span>
          <input
            type="number"
            step="any"
            value={memberSize}
            onChange={event => setMemberSize(event.currentTarget.value)}
          />
        </label>
        <button
          type="button"
          className="assembly-mates__apply-button"
          onClick={() => void run(member, weldmentPanelInvalidKey('member'))}
        >
          {t('weldment.panel.member.apply')}
        </button>
      </fieldset>

      <fieldset className="weldment-panel__section" disabled={locked}>
        <legend>{t('weldment.panel.endcap.heading')}</legend>
        <p className="concept-panel__hint">{t('weldment.panel.endcap.hint')}</p>
        <label className="assembly-mates__field">
          <span>{t('weldment.panel.endcap.thickness')}</span>
          <input
            type="number"
            step="any"
            value={capThickness}
            onChange={event => setCapThickness(event.currentTarget.value)}
          />
        </label>
        <button
          type="button"
          className="assembly-mates__apply-button"
          onClick={() => void run(cap, weldmentPanelInvalidKey('endCap'))}
        >
          {t('weldment.panel.endcap.apply')}
        </button>
      </fieldset>

      <fieldset className="weldment-panel__section" disabled={locked}>
        <legend>{t('weldment.panel.gusset.heading')}</legend>
        <p className="concept-panel__hint">{t('weldment.panel.gusset.hint')}</p>
        <div className="weldment-panel__pair">
          <label className="assembly-mates__field">
            <span>{t('weldment.panel.gusset.height')}</span>
            <input
              type="number"
              step="any"
              value={gussetHeight}
              onChange={event => setGussetHeight(event.currentTarget.value)}
            />
          </label>
          <label className="assembly-mates__field">
            <span>{t('weldment.panel.gusset.thickness')}</span>
            <input
              type="number"
              step="any"
              value={gussetThickness}
              onChange={event => setGussetThickness(event.currentTarget.value)}
            />
          </label>
        </div>
        <button
          type="button"
          className="assembly-mates__apply-button"
          onClick={() => void run(gusset, weldmentPanelInvalidKey('gusset'))}
        >
          {t('weldment.panel.gusset.apply')}
        </button>
      </fieldset>

      <fieldset className="weldment-panel__section" disabled={locked}>
        <legend>{t('weldment.panel.weld.heading')}</legend>
        <p className="concept-panel__hint">{t('weldment.panel.weld.hint')}</p>
        <div className="weldment-panel__pair">
          <label className="assembly-mates__field">
            <span>{t('weldment.panel.weld.leg')}</span>
            <input
              type="number"
              step="any"
              value={weldLeg}
              onChange={event => setWeldLeg(event.currentTarget.value)}
            />
          </label>
          <label className="assembly-mates__field">
            <span>{t('weldment.panel.weld.length')}</span>
            <input
              type="number"
              step="any"
              value={weldLength}
              onChange={event => setWeldLength(event.currentTarget.value)}
            />
          </label>
        </div>
        <button
          type="button"
          className="assembly-mates__apply-button"
          onClick={() => void run(weld, weldmentPanelInvalidKey('weldBead'))}
        >
          {t('weldment.panel.weld.apply')}
        </button>
      </fieldset>

      <fieldset className="weldment-panel__section" disabled={locked}>
        <legend>{t('weldment.panel.trim.heading')}</legend>
        <p className="concept-panel__hint">{t('weldment.panel.trim.hint')}</p>
        <label className="assembly-mates__field">
          <span>{t('weldment.panel.trim.angle')}</span>
          <input
            type="number"
            step="any"
            value={trimAngle}
            onChange={event => setTrimAngle(event.currentTarget.value)}
          />
        </label>
        <button
          type="button"
          className="assembly-mates__apply-button"
          onClick={() => void run(trim, weldmentPanelInvalidKey('endTrim'))}
        >
          {t('weldment.panel.trim.apply')}
        </button>
      </fieldset>

      <fieldset className="weldment-panel__section" disabled={locked}>
        <legend>{t('weldment.panel.profile.heading')}</legend>
        <p className="concept-panel__hint">{t('weldment.panel.profile.hint')}</p>

        {hasDocument ? (
          profiles.length === 0 ? (
            <p className="concept-panel__hint">{t('weldment.panel.profile.empty')}</p>
          ) : (
            <div className="weldment-panel__group">
              <p className="concept-panel__hint">{t('weldment.panel.profile.list_label')}</p>
              <ul className="weldment-panel__profile-list">
                {profiles.map(profile => {
                  const summary = weldProfileSummary(profile, t);
                  return (
                    <li key={profile.name} className="weldment-panel__profile-row">
                      <span className="weldment-panel__profile-name" title={profile.name}>{profile.name}</span>
                      <span className="weldment-panel__profile-summary" title={summary}>{summary}</span>
                      <button
                        type="button"
                        className="assembly-mates__apply-button"
                        onClick={() => selectProfile(profile.name)}
                      >
                        {t('weldment.panel.profile.select')}
                      </button>
                      <button
                        type="button"
                        className="assembly-mates__apply-button weldment-panel__profile-rename"
                        aria-label={`${t('weldment.panel.profile.rename_row')} ${profile.name}`}
                        onClick={() => beginRenameRow(profile.name)}
                      >
                        {t('weldment.panel.profile.rename_row')}
                      </button>
                      {pendingDelete === profile.name ? (
                        <>
                          <button
                            type="button"
                            className="assembly-mates__apply-button"
                            aria-label={`${t('weldment.panel.profile.delete_confirm')} ${profile.name}`}
                            onClick={() => {
                              setPendingDelete(null);
                              void run(weldProfileDeleteCommand(profile.name), weldmentPanelInvalidKey('profileName'));
                            }}
                          >
                            {t('weldment.panel.profile.delete_confirm')}
                          </button>
                          <button
                            type="button"
                            className="assembly-mates__apply-button"
                            aria-label={`${t('weldment.panel.profile.delete_cancel')} ${profile.name}`}
                            onClick={() => setPendingDelete(null)}
                          >
                            {t('weldment.panel.profile.delete_cancel')}
                          </button>
                        </>
                      ) : (
                        <button
                          type="button"
                          className="assembly-mates__apply-button"
                          aria-label={`${t('weldment.panel.profile.delete_row')} ${profile.name}`}
                          onClick={() => setPendingDelete(profile.name)}
                        >
                          {t('weldment.panel.profile.delete_row')}
                        </button>
                      )}
                    </li>
                  );
                })}
              </ul>
              <p className="concept-panel__hint">{t('weldment.panel.profile.select_hint')}</p>
            </div>
          )
        ) : null}

        <label className="assembly-mates__field">
          <span>{t('weldment.panel.profile.name')}</span>
          <input
            type="text"
            value={profileName}
            onChange={event => setProfileName(event.currentTarget.value)}
          />
        </label>
        <label className="assembly-mates__field">
          <span>{t('weldment.panel.profile.kind')}</span>
          <select
            value={profileKind}
            onChange={event => setProfileKind(
              event.currentTarget.value === 'TUBE' ? 'TUBE' : 'RECT',
            )}
          >
            <option value="RECT">{t('weldment.panel.profile.kind.rect')}</option>
            <option value="TUBE">{t('weldment.panel.profile.kind.tube')}</option>
          </select>
        </label>
        <div className="weldment-panel__pair">
          <label className="assembly-mates__field">
            <span>{t(profileFirstLabel)}</span>
            <input
              type="number"
              step="any"
              value={profileFirst}
              onChange={event => setProfileFirst(event.currentTarget.value)}
            />
          </label>
          <label className="assembly-mates__field">
            <span>{t(profileSecondLabel)}</span>
            <input
              type="number"
              step="any"
              value={profileSecond}
              onChange={event => setProfileSecond(event.currentTarget.value)}
            />
          </label>
        </div>
        <button
          type="button"
          className="assembly-mates__apply-button"
          onClick={() => void run(profileAdd, weldmentPanelInvalidKey('profileAdd'))}
        >
          {t('weldment.panel.profile.add')}
        </button>

        <div className="weldment-panel__group">
          <label className="assembly-mates__field">
            <span>{t('weldment.panel.profile.old_name')}</span>
            <input
              type="text"
              value={renameFrom}
              onChange={event => setRenameFrom(event.currentTarget.value)}
            />
          </label>
          <label className="assembly-mates__field">
            <span>{t('weldment.panel.profile.new_name')}</span>
            <input
              type="text"
              ref={renameToRef}
              value={renameTo}
              onChange={event => setRenameTo(event.currentTarget.value)}
            />
          </label>
          <button
            type="button"
            className="assembly-mates__apply-button"
            onClick={() => void run(profileRename, weldmentPanelInvalidKey('profileName'))}
          >
            {t('weldment.panel.profile.rename')}
          </button>
        </div>

        <div className="weldment-panel__group">
          <label className="assembly-mates__field">
            <span>{t('weldment.panel.profile.delete_name')}</span>
            <input
              type="text"
              value={deleteName}
              onChange={event => setDeleteName(event.currentTarget.value)}
            />
          </label>
          <button
            type="button"
            className="assembly-mates__apply-button"
            onClick={() => void run(profileDelete, weldmentPanelInvalidKey('profileName'))}
          >
            {t('weldment.panel.profile.delete')}
          </button>
        </div>
      </fieldset>

      <fieldset className="weldment-panel__section" disabled={locked}>
        <legend>{t('weldment.panel.cutexport.heading')}</legend>
        <p className="concept-panel__hint">{t('weldment.panel.cutexport.hint')}</p>
        <label className="assembly-mates__field">
          <span>{t('weldment.panel.cutexport.path')}</span>
          <input
            type="text"
            value={exportPath}
            placeholder={t('weldment.panel.cutexport.placeholder')}
            aria-label={t('weldment.panel.cutexport.path')}
            onChange={event => setExportPath(event.currentTarget.value)}
          />
        </label>
        <button
          type="button"
          className="assembly-mates__apply-button"
          onClick={() => void run(cutExport, 'weldment.panel.cutexport.invalid')}
        >
          {t('weldment.panel.cutexport.apply')}
        </button>
      </fieldset>

      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
