// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Options dialog: the official 2024-style settings dialog (ADR 0021 D1 shape).
// Rendered inside `PopupOverlay` for `kind: 'options'`; the shared overlay chrome
// owns the title, the close button and Escape.
//
// Structure: the profile/drawing info line, a horizontal official 2024 tab bar
// (`Files → Display → Open and Save → Plot and Publish → System → User
// Preferences → Drafting → 3D Modeling → Selection → Profiles`, then this
// build's Plugins extension), the page content, then the footer in official
// order (OK / Cancel / Apply / Help, Help disabled with a pending reason).
// The settings controls are **staged**: `cad_settings` is the baseline, the
// controls edit a local draft, and only Apply/OK send the diff through
// `cad_set_setting` and re-read the snapshot. Cancel and Escape (owned by
// `PopupOverlay`) discard the staged draft and close. The Files path list is
// the one exception: each Add/Remove/Move writes the whole list once and
// confirms it by re-reading (it is not part of the staged Apply payload).
//
// Failure rules, deliberately explicit:
//
//   * a bad value is marked before submit (client-side mirror of the host's
//     ranges) and blocks Apply;
//   * a host refusal keeps the dialog open, marks the field that produced it and
//     shows catalog copy (`options.error.<code>`), never the bare code — the code
//     stays in the element's `title` for diagnostics;
//   * `cad_waiting` (no session yet) is a loading state that retries on a timer
//     while the window is open (never an error, never a fabricated default);
//   * a write that was accepted but not yet visible in the re-read is reported
//     as such instead of being called applied.
//
// The language control is not a `cad_settings` key: it persists through
// `storeLocale` (`localStorage['yacr.locale']`) and switches this dialog through
// the shared i18n context. The main window picks the value up through the
// storage event and a focus-time re-read (see `App.tsx`).
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { invoke } from '../host/invoke.ts';
import { Icon } from '../icons.tsx';
import { Button } from './primitives.tsx';
import { OptionsPlugins } from './OptionsPlugins.tsx';
import { OptionsRow } from './OptionsFields.tsx';
import { OptionControl } from './OptionControl.tsx';
import { useI18n, useShell } from '../context.ts';
import { storeLocale } from '../i18n.ts';
import type { Locale } from '../i18n.ts';
import { surfaceModeFromShell } from '../cad/surface.ts';
import { fontsDirKnown, fontsDirMissing, pickDirectory, pickerAvailable } from '../options/fonts-dir.ts';
import { THEME_SETTING_KEY, applyConfirmedTheme } from '../theme/theme.ts';
import {
  OPTIONS_FIELDS,
  OPTIONS_KEYS,
  OPTIONS_UNSET_VALUE,
  applyFailureView,
  applyPayload,
  dirtyFields,
  dirtyTabs,
  draftFromSettings,
  fieldById,
  fieldsForTab,
  fieldVisible,
  languageChanged,
  normalizeValue,
  optionsErrorView,
  optionsTabs,
  readSettings,
  resolveOptionsTabId,
  settleSettings,
  settingErrorCode,
  takeOptionsTab,
  validateDraft,
  validateField,
  writeAll,
} from '../options/options.ts';
import type { OptionTab, OptionsDraft, SettingsSnapshot } from '../options/options.ts';
import { pageHasRealFields, pendingTab } from '../options/options-pending.ts';
import { PendingPageView } from './OptionsPendingView.tsx';
import { OptionsFilesView } from './OptionsFilesView.tsx';
import { ProfilesPage } from './ProfilesPage.tsx';
import { profilesViewFromSettings } from '../options/profiles.ts';
import {
  DIALOG_FOOT,
  OPTIONS_CONTENT,
  OPTIONS_FOOT_ERROR,
  OPTIONS_STATE,
  OPTIONS_UNIT,
} from '../popup/popup-layout.ts';
import './options.css';

const PANEL_ID = 'cad-options-panel';

/** Every stop the dialog's Tab cycle may land on (hidden controls excluded). */
const FOCUSABLE = [
  'button:not([disabled])',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[href]',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

/** How often the dialog re-reads `cad_settings` while the host has no session. */
const LOAD_RETRY_MS = 250;

/** The three load states of the dialog (the snapshot is the fourth, via `draft`). */
type Phase =
  | { readonly kind: 'loading' }
  | { readonly kind: 'ready' }
  | { readonly kind: 'failed'; readonly error: string };


/** What `PopupOverlay` hands the Options body. */
interface OptionsDialogProps {
  readonly onClose: () => void;
  /** A failed close, shown in the footer; empty when there is none. */
  readonly closeFailure: string;
}

export function OptionsDialog({ onClose, closeFailure }: OptionsDialogProps) {
  const { t, locale, setLocale } = useI18n();
  const { status, documentLabel } = useShell();
  // Which carrier the host reported — never the build target. A directory picker
  // is a native-shell capability, so the editable fonts row exists only on
  // `native-below`; on `dom-canvas` (Web, X11/XWayland) and on a mode the chrome
  // does not recognise, it is hidden and only the effective value is shown.
  const surfaceMode = surfaceModeFromShell({ status });
  const canPick = pickerAvailable(surfaceMode);
  const tabs = useMemo(() => optionsTabs(), []);
  const [phase, setPhase] = useState<Phase>({ kind: 'loading' });
  const [settings, setSettings] = useState<SettingsSnapshot | null>(null);
  const [draft, setDraft] = useState<OptionsDraft | null>(null);
  const [baselineLocale, setBaselineLocale] = useState<Locale>(locale);
  // A shell entry (File > Plugins) can ask for one page before this dialog
  // mounts. The request is read once and resolved through the alias table; an
  // id this build does not know falls back to the first tab instead of
  // rendering an empty panel.
  const [activeTab, setActiveTab] = useState<string | null>(() => {
    const requested = resolveOptionsTabId(takeOptionsTab());
    return requested && tabs.some(entry => entry.id === requested) ? requested : tabs[0]?.id ?? null;
  });
  const [fieldErrors, setFieldErrors] = useState<Record<string, string>>({});
  const [notice, setNotice] = useState<{ readonly code?: string; readonly text: string } | null>(null);
  const [busy, setBusy] = useState(false);

  const alive = useRef(true);
  const retryTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const localeRef = useRef<Locale>(locale);
  const dirtyRef = useRef(false);
  // The synchronous half of the busy gate: two clicks in the same tick must not
  // both reach `writeAll`, because the React state update is not visible yet.
  const committingRef = useRef(false);
  const dialogRef = useRef<HTMLDivElement>(null);
  // The host's latest `cad_status.error`, read only when an apply did not become
  // visible: a durable-store refusal is reported there (the queue acknowledgement
  // cannot carry it, and the host rolls the value back).
  const statusErrorRef = useRef<string | null>(null);

  useEffect(() => { localeRef.current = locale; });
  useEffect(() => {
    const error = status?.error;
    statusErrorRef.current = typeof error === 'string' && error.length > 0 ? error : null;
  }, [status?.error]);

  /**
   * Read the snapshot, retrying while the host reports `cad_waiting`.
   *
   * The recursion goes through a local timeout so an unmount or a successful
   * read always clears the only pending timer. The draft is seeded from the
   * host snapshot, never from a local default table.
   */
  const load = useCallback(async function run() {
    clearTimeout(retryTimer.current);
    retryTimer.current = undefined;
    setPhase({ kind: 'loading' });
    const result = await readSettings(invoke);
    if (!alive.current) return;
    if (result.kind === 'ok') {
      setSettings(result.settings);
      setDraft(draftFromSettings(result.settings, localeRef.current));
      setBaselineLocale(localeRef.current);
      setFieldErrors({});
      setNotice(null);
      setPhase({ kind: 'ready' });
      return;
    }
    if (result.kind === 'waiting') {
      retryTimer.current = setTimeout(() => { void run(); }, LOAD_RETRY_MS);
      return;
    }
    setPhase({ kind: 'failed', error: result.error });
  }, []);

  useEffect(() => {
    alive.current = true;
    void load();
    return () => {
      alive.current = false;
      clearTimeout(retryTimer.current);
    };
  }, [load]);

  // Move focus into the dialog once on mount (the selected tab is its natural
  // first stop) and hand it back to the opener on unmount when that element is
  // still connected. Without this the overlay leaves focus on the page behind
  // it, and closing the dialog drops the keyboard user at the top of the shell.
  useEffect(() => {
    const previous = document.activeElement;
    const selected = activeTab === null ? null : document.getElementById(`options-tab-${activeTab}`);
    const card = dialogRef.current?.closest<HTMLElement>('[role="dialog"]') ?? dialogRef.current;
    (selected ?? card)?.focus({ preventScroll: true });
    return () => {
      if (previous instanceof HTMLElement && previous.isConnected) {
        previous.focus({ preventScroll: true });
      }
    };
    // The initial tab is fixed by the first render; the effect is mount/unmount only.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Tab stays inside the dialog card. The overlay chrome (the header close
  // button) is part of the card but outside this shell, so the cycle is computed
  // on the nearest `role="dialog"` ancestor and a focus that has fallen outside
  // is pulled back to the first (or last, with Shift) stop.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Tab' || event.defaultPrevented) return;
      if (event.isComposing || event.keyCode === 229) return;
      const root = dialogRef.current;
      if (root === null) return;
      const card = root.closest<HTMLElement>('[role="dialog"]') ?? root;
      const focusable = Array.from(card.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        card.querySelector<HTMLElement>('[role="tabpanel"]')?.focus({ preventScroll: true });
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement;
      const inside = active !== null && card.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        first.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, []);

  const update = useCallback((id: string, value: string | boolean) => {
    setDraft(prev => (prev ? { ...prev, [id]: value } : prev));
    setNotice(null);
    setFieldErrors(prev => {
      const next = { ...prev };
      delete next[id];
      const code = validateField(id, value);
      if (code) next[id] = code;
      return next;
    });
  }, []);

  /**
   * Ask the host for a directory and stage it as the row's value.
   *
   * A cancelled picker (`null`) stages **nothing** — the previous value stays
   * exactly as it was. A refusal is the host's sentence, reported in the footer
   * through the same `options.error.<code>` lookup a refused write uses; it is
   * never folded into "cancelled".
   */
  const browse = useCallback(async (id: string) => {
    if (!canPick) return;
    try {
      const picked = await pickDirectory(invoke);
      if (!alive.current || picked === null) return;
      update(id, picked);
    } catch (error) {
      if (!alive.current) return;
      setNotice(optionsErrorView(settingErrorCode(error), t));
    }
  }, [alive, canPick, t, update]);

  const dirty = useMemo(
    () => (draft && phase.kind === 'ready' ? dirtyFields(draft, settings, baselineLocale) : []),
    [draft, settings, baselineLocale, phase.kind],
  );
  useEffect(() => { dirtyRef.current = dirty.length > 0; }, [dirty.length]);

  /**
   * Re-read `cad_settings` and adopt it into the dialog.
   *
   * The Profiles page calls this after every host action (and once after a
   * refusal, so a partial `setCurrent` application is shown honestly). The
   * settings snapshot always follows the host; the staged draft is rebuilt only
   * when it was clean — the page disables its actions while the draft is dirty,
   * so a refresh cannot silently discard unsaved edits.
   */
  const refreshSettingsFromHost = useCallback(async (): Promise<SettingsSnapshot | null> => {
    const read = await readSettings(invoke);
    if (!alive.current || read.kind !== 'ok') return null;
    setSettings(read.settings);
    setDraft(previous => (
      dirtyRef.current ? previous : draftFromSettings(read.settings, localeRef.current)
    ));
    return read.settings;
  }, []);

  /**
   * `after: 'apply'` stays open, `after: 'close'` closes on success (OK).
   *
   * The writes are sequential and stop at the first refusal, so the field that
   * failed is exact. The language is committed only after every settings write
   * was accepted, and the re-read is awaited before either outcome: no branch
   * claims success the host has not confirmed.
   */
  const commit = useCallback(async (after: 'apply' | 'close') => {
    if (!draft || !settings || busy || committingRef.current) return;
    const errors = validateDraft(draft);
    const firstInvalid = OPTIONS_FIELDS.find(field => errors[field.id]);
    if (firstInvalid) {
      setFieldErrors(errors);
      setNotice(optionsErrorView(errors[firstInvalid.id], t));
      return;
    }
    const entries = applyPayload(draft, settings);
    const languageValue = languageChanged(draft, baselineLocale)
      ? normalizeValue('language', draft.language)
      : null;
    const language = typeof languageValue === 'string' ? languageValue : null;
    if (entries.length === 0 && !language) {
      if (after === 'close') onClose();
      return;
    }
    committingRef.current = true;
    setBusy(true);
    setNotice(null);
    setFieldErrors({});
    const written = await writeAll(invoke, entries);
    if (!alive.current) {
      committingRef.current = false;
      return;
    }
    if (written.kind === 'failed') {
      committingRef.current = false;
      setBusy(false);
      setFieldErrors({ [written.field]: written.code });
      setNotice(optionsErrorView(written.code, t));
      return;
    }
    if (language) {
      // A blocked storage is a silent no-op by contract; the running document
      // still switches, and the next start falls back to the host locale.
      storeLocale(language);
      setLocale(language as Locale);
      setBaselineLocale(language as Locale);
    }
    const settled = await settleSettings(invoke, entries);
    if (!alive.current) {
      committingRef.current = false;
      return;
    }
    committingRef.current = false;
    setBusy(false);
    if (settled.kind !== 'ok') {
      // The writes were accepted but the snapshot does not show them (or could
      // not be read). Stay open and say so: closing here would claim a result
      // nobody verified. A durable-store refusal is rolled back by the host and
      // reported through `cad_status.error`, so that reason is preferred over a
      // generic "not visible" — the user needs to know the value was not saved.
      setNotice(applyFailureView(
        statusErrorRef.current,
        settled.kind === 'failed' ? settled.error : null,
        t,
      ));
      return;
    }
    setSettings(settled.settings);
    // A confirmed theme write is applied now through the same DOM/cache
    // mechanism the shell and the theme toggle use. Staging, a refused write or
    // an invisible read-back never reaches this point, so the interface cannot
    // switch before the host has confirmed the value.
    if (entries.some(entry => entry.key === THEME_SETTING_KEY)) {
      applyConfirmedTheme(settled.settings.theme);
    }
    setDraft(draftFromSettings(settled.settings, language ?? baselineLocale));
    setFieldErrors({});
    setNotice(null);
    if (after === 'close') onClose();
  }, [baselineLocale, busy, draft, onClose, setLocale, settings, t]);

  // Roving-tab keyboard support for the horizontal tab list: Left/Right move
  // the selection, Home/End jump to the ends. Focus follows, so the tab bar is
  // usable without a pointer.
  const moveTab = useCallback((target: OptionTab | undefined, focus: boolean) => {
    if (!target) return;
    setActiveTab(target.id);
    if (focus) document.getElementById(`options-tab-${target.id}`)?.focus();
  }, []);

  const onTabListKeyDown = useCallback((event: React.KeyboardEvent<HTMLDivElement>) => {
    const index = tabs.findIndex(tab => tab.id === activeTab);
    if (index === -1) return;
    const last = tabs.length - 1;
    if (event.key === 'ArrowRight') {
      event.preventDefault();
      moveTab(tabs[index === last ? 0 : index + 1], true);
    } else if (event.key === 'ArrowLeft') {
      event.preventDefault();
      moveTab(tabs[index === 0 ? last : index - 1], true);
    } else if (event.key === 'Home') {
      event.preventDefault();
      moveTab(tabs[0], true);
    } else if (event.key === 'End') {
      event.preventDefault();
      moveTab(tabs[last], true);
    }
  }, [activeTab, moveTab, tabs]);

  const tab = tabs.some(entry => entry.id === activeTab) ? activeTab : tabs[0]?.id ?? null;
  // The editable fonts row always renders, but only as an *editor* where a
  // directory picker can open and the host names a directory; elsewhere it keeps
  // the disabled/missing shape, so a carrier that would refuse the write never
  // shows an empty editable field. The effective row below it always renders, so
  // the user still sees the directory in use (or that there is none).
  const fields = tab ? fieldsForTab(tab).filter(field => fieldVisible(field, draft)) : [];
  // The host's own verdict on the saved choice, and whether it can name any
  // directory at all. Both come from the snapshot: the warning is never derived
  // from comparing the two paths (a `--fonts-dir` value legitimately wins).
  const missingDir = fontsDirMissing(settings);
  const fontsAvailable = fontsDirKnown(settings);
  const ready = phase.kind === 'ready' && draft !== null;
  const dirtyCount = dirty.length;
  const modifiedTabs = useMemo(() => new Set(dirtyTabs(dirty)), [dirty]);
  const hasLocalErrors = Object.keys(fieldErrors).length > 0;
  const failure = notice ?? (closeFailure ? { code: 'popup.close_failed', text: closeFailure } : null);

  const onCommit = useCallback((after: 'apply' | 'close') => {
    void commit(after);
  }, [commit]);

  const tabEntry = tab ? tabs.find(entry => entry.id === tab) ?? null : null;
  const pluginsTab = tab === 'plugins';
  const profilesTab = tab === 'profiles';
  const filesTab = tab === 'files';
  // The Files page writes the Support File Search Path list itself (whole-list
  // writes confirmed by a read-back); adopting the fresh snapshot keeps the
  // dialog baseline in step without disturbing any staged draft on other pages.
  const adoptSettings = useCallback((next: SettingsSnapshot) => {
    setSettings(next);
  }, []);
  // An unmodelled shell tab owns no settings field and renders only its
  // pending statement, so it must not wait for (or fail with) `cad_settings`.
  const shellTab = tabEntry?.pending === true;
  const pendingEntry = pendingTab(tab);
  // One real settings row, built from the staged draft exactly like the flat
  // list below; the grouped parity layouts call it back from the official group
  // positions so no read/write/validation path is duplicated.
  const renderRealField = (fieldId: string): React.ReactNode => {
    const field = fieldById(fieldId);
    if (!field || !draft || !fieldVisible(field, draft)) return null;
    const error = fieldErrors[field.id] ? optionsErrorView(fieldErrors[field.id], t) : null;
    // On a carrier without local directories the effective row says so: the
    // stored help sentence describes a picker that is not rendered here.
    const fontsRow = field.id === 'fontsDir' || field.id === 'fontsDirEffective';
    const helpKey = fontsRow && (!canPick || !fontsAvailable)
      ? 'options.help.fontsDirUnavailable'
      : undefined;
    return (
      <OptionsRow field={field} error={error} first={false} t={t} helpKey={helpKey}>
        <OptionControl
          field={field}
          draft={draft}
          fieldErrors={fieldErrors}
          canPick={canPick}
          missingDir={missingDir}
          fontsAvailable={fontsAvailable}
          onUpdate={update}
          onBrowse={browse}
        />
      </OptionsRow>
    );
  };
  // The pending page body is a disabled official layout: `system` renders only
  // it. Files has its own category-tree view with the
  // product font rows in an Additional Settings group, and the seven parity
  // pages (including `modeling3d`) render their real rows inside the grouped
  // layout through `renderRealField`.
  const pending = pendingEntry ? (
    <PendingPageView
      page={pendingEntry.page}
      tabLabel={tabEntry ? t(tabEntry.labelKey) : ''}
      t={t}
      renderReal={pageHasRealFields(pendingEntry.page) ? renderRealField : undefined}
    />
  ) : null;
  const groupedPage = pendingEntry ? pageHasRealFields(pendingEntry.page) : false;
  const drawingName = typeof documentLabel === 'string' && documentLabel.trim().length > 0
    ? documentLabel
    : null;
  const profilesView = useMemo(() => profilesViewFromSettings(settings), [settings]);
  const profileValue = profilesView ? profilesView.current : OPTIONS_UNSET_VALUE;
  const label = t(OPTIONS_KEYS.title);

  return (
    <>
      <div className="options-shell options-body" ref={dialogRef}>
        <div className="options-info">
          <div className="options-info__item">
            <Icon name="app" size={14} />
            <span className="options-info__label">{t(OPTIONS_KEYS.currentProfile)}</span>
            <span className="options-info__value" title={profileValue}>{profileValue}</span>
          </div>
          <div className="options-info__item">
            <Icon name="new" size={14} />
            <span className="options-info__label">{t(OPTIONS_KEYS.currentDrawing)}</span>
            <span className="options-info__value" title={drawingName ?? undefined}>
              {drawingName ?? OPTIONS_UNSET_VALUE}
            </span>
          </div>
        </div>
        <div
          role="tablist"
          aria-orientation="horizontal"
          aria-label={label}
          className="options-rail options-tabs"
          onKeyDown={onTabListKeyDown}
        >
          {tabs.map(entry => {
            const selected = entry.id === tab;
            const modified = modifiedTabs.has(entry.id);
            return (
              <button
                key={entry.id}
                id={`options-tab-${entry.id}`}
                type="button"
                role="tab"
                aria-selected={selected}
                aria-controls={PANEL_ID}
                tabIndex={selected ? 0 : -1}
                className="options-tab"
                aria-label={modified
                  ? t('options.tab.modified_aria', { tab: t(entry.labelKey) })
                  : undefined}
                title={modified ? t('options.tab.modified') : undefined}
                onClick={() => setActiveTab(entry.id)}
              >
                <span className="ui-button__label">{t(entry.labelKey)}</span>
                {modified ? <span className="options-tab__dirty" aria-hidden="true" /> : null}
              </button>
            );
          })}
        </div>
        <div
          id={PANEL_ID}
          role="tabpanel"
          aria-labelledby={tab ? `options-tab-${tab}` : undefined}
          aria-label={tab ? undefined : label}
          aria-busy={busy || undefined}
          tabIndex={-1}
          className="options-content"
          style={OPTIONS_CONTENT}
        >
          {pluginsTab ? (
            <OptionsPlugins />
          ) : shellTab ? (
            pending
          ) : phase.kind === 'loading' ? (
            <div style={OPTIONS_STATE} role="status" aria-live="polite">
              <Icon name="spinner" size={20} className="spin" />
              <p style={{ margin: 0, fontSize: 12, color: 'var(--text-dim)' }}>
                {t(OPTIONS_KEYS.loading)}
              </p>
            </div>
          ) : phase.kind === 'failed' ? (
            <div style={OPTIONS_STATE}>
              <Icon name="alert" size={22} style={{ color: 'var(--danger)' }} />
              <p
                role="alert"
                style={{ margin: 0, fontSize: 12, lineHeight: 1.5, color: 'var(--text-dim)' }}
                title={phase.error}
              >
                {t(OPTIONS_KEYS.errorLoad)}
              </p>
              <Button icon="undo" onClick={() => { void load(); }}>{t(OPTIONS_KEYS.retry)}</Button>
            </div>
          ) : filesTab ? (
            <OptionsFilesView
              settings={settings ?? {}}
              canPick={canPick}
              renderReal={renderRealField}
              onSettingsAdopted={adoptSettings}
              readHostError={() => statusErrorRef.current}
            />
          ) : profilesTab ? (
            <ProfilesPage
              settings={settings ?? {}}
              dirty={dirty.length > 0}
              canPick={canPick}
              onRefresh={refreshSettingsFromHost}
              readHostError={() => statusErrorRef.current}
            />
          ) : groupedPage ? (
            pending
          ) : (
            <>
              {fields.map((field, index) => {
                const error = fieldErrors[field.id] ? optionsErrorView(fieldErrors[field.id], t) : null;
                // On a carrier without local directories the effective row says
                // so: the stored help sentence describes a picker that is not
                // rendered on this carrier.
                // Both fonts rows describe a directory this carrier cannot offer
                // (no picker, or the host names none), so neither keeps the
                // "pick a directory" sentence that would describe a dead action.
                const fontsRow = field.id === 'fontsDir' || field.id === 'fontsDirEffective';
                const helpKey = fontsRow && (!canPick || !fontsAvailable)
                  ? 'options.help.fontsDirUnavailable'
                  : undefined;
                return (
                  <OptionsRow
                    key={field.id}
                    field={field}
                    error={error}
                    first={index === 0}
                    t={t}
                    helpKey={helpKey}
                  >
                    <OptionControl
                      field={field}
                      draft={draft}
                      fieldErrors={fieldErrors}
                      canPick={canPick}
                      missingDir={missingDir}
                      fontsAvailable={fontsAvailable}
                      onUpdate={update}
                      onBrowse={browse}
                    />
                  </OptionsRow>
                );
              })}
              {pending}
            </>
          )}
        </div>
      </div>
      <footer style={DIALOG_FOOT}>
        {failure ? (
          <p
            className="palette__error"
            role="alert"
            title={failure.code}
            style={OPTIONS_FOOT_ERROR}
          >
            {failure.text}
          </p>
        ) : null}
        {busy ? (
          <span role="status" aria-live="polite" style={OPTIONS_UNIT}>
            {t(OPTIONS_KEYS.saving)}
          </span>
        ) : null}
        <Button
          variant="solid"
          // OK keeps closing when the settings snapshot could not be read: the
          // Plugins tab is usable on its own and must not trap the dialog open.
          disabled={busy || (!pluginsTab && !ready)}
          aria-busy={busy || undefined}
          onClick={() => {
            // The Plugins tab is usable while `cad_settings` is still loading or
            // failed; `commit` would return early with no draft and leave the
            // dialog open forever, so that case closes directly.
            if (pluginsTab && !ready) {
              onClose();
              return;
            }
            onCommit('close');
          }}
        >
          {t(OPTIONS_KEYS.ok)}
        </Button>
        <Button onClick={onClose}>{t(OPTIONS_KEYS.cancel)}</Button>
        <Button
          icon="check"
          iconSize={14}
          // Apply stays the global staged-settings action. On the Plugins tab
          // it is disabled only because no settings draft is dirty; it is never
          // repurposed to apply plugin changes (those are already saved).
          disabled={!ready || busy || dirtyCount === 0 || hasLocalErrors}
          aria-busy={busy || undefined}
          onClick={() => { void commit('apply'); }}
        >
          {t(OPTIONS_KEYS.apply)}
        </Button>
        <Button disabled title={t(OPTIONS_KEYS.helpPending)}>{t(OPTIONS_KEYS.help)}</Button>
      </footer>
    </>
  );
}
