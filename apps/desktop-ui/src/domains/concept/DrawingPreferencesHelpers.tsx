// Preferences > Drawing: the Display helpers group.
//
// The five switches bind the same-named root booleans (`axes`,
// `selectionHighlight`, `snapHints`, `snapEnabled` and `hoverPreview`) through
// the window draft; the label and help copy reuses the Options keys. This
// module only renders the staged draft and forwards edits to the window
// callbacks; a missing setting is disabled with the neutral reason. No state,
// host access, command or write lives here.
import React from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import { unavailable } from './ConceptPreferencesStaticPages.tsx';

export function DrawingPreferencesHelpers({
  t,
  draft,
  busy,
  settingsReady,
  onAxes,
  onSelectionHighlight,
  onSnapHints,
  onSnapEnabled,
  onHoverPreview,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onAxes: (value: boolean) => void;
  readonly onSelectionHighlight: (value: boolean) => void;
  readonly onSnapHints: (value: boolean) => void;
  readonly onSnapEnabled: (value: boolean) => void;
  readonly onHoverPreview: (value: boolean) => void;
}) {
  const axesAvailable = settingsReady && draft.axes !== null;
  const selectionHighlightAvailable = settingsReady && draft.selectionHighlight !== null;
  const snapHintsAvailable = settingsReady && draft.snapHints !== null;
  const snapEnabledAvailable = settingsReady && draft.snapEnabled !== null;
  const hoverPreviewAvailable = settingsReady && draft.hoverPreview !== null;
  const axesTitle = axesAvailable ? t('options.help.axes') : unavailable(t);
  const selectionHighlightTitle = selectionHighlightAvailable
    ? t('options.help.selectionHighlight')
    : unavailable(t);
  const snapHintsTitle = snapHintsAvailable ? t('options.help.snapHints') : unavailable(t);
  const snapEnabledTitle = snapEnabledAvailable ? t('options.help.snapEnabled') : unavailable(t);
  const hoverPreviewTitle = hoverPreviewAvailable ? t('options.help.hoverPreview') : unavailable(t);
  return (
    <section className="concept-preferences__group">
      <h3 className="concept-preferences__group-title">{t('concept.preferences.drawing.display_helpers')}</h3>
      <div className="concept-preferences__row">
        <input
          id="concept-preferences-axes"
          type="checkbox"
          className="concept-preferences__check"
          checked={draft.axes === true}
          disabled={!axesAvailable || busy}
          title={axesTitle}
          onChange={event => onAxes(event.target.checked)}
        />
        <label
          htmlFor="concept-preferences-axes"
          className={`concept-preferences__label${axesAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={axesTitle}
        >
          {t('options.field.axes')}
        </label>
      </div>
      <div className="concept-preferences__row">
        <input
          id="concept-preferences-selection-highlight"
          type="checkbox"
          className="concept-preferences__check"
          checked={draft.selectionHighlight === true}
          disabled={!selectionHighlightAvailable || busy}
          title={selectionHighlightTitle}
          onChange={event => onSelectionHighlight(event.target.checked)}
        />
        <label
          htmlFor="concept-preferences-selection-highlight"
          className={`concept-preferences__label${selectionHighlightAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={selectionHighlightTitle}
        >
          {t('options.field.selectionHighlight')}
        </label>
      </div>
      <div className="concept-preferences__row">
        <input
          id="concept-preferences-snap-hints"
          type="checkbox"
          className="concept-preferences__check"
          checked={draft.snapHints === true}
          disabled={!snapHintsAvailable || busy}
          title={snapHintsTitle}
          onChange={event => onSnapHints(event.target.checked)}
        />
        <label
          htmlFor="concept-preferences-snap-hints"
          className={`concept-preferences__label${snapHintsAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={snapHintsTitle}
        >
          {t('options.field.snapHints')}
        </label>
      </div>
      <div className="concept-preferences__row">
        <input
          id="concept-preferences-snap-enabled"
          type="checkbox"
          className="concept-preferences__check"
          checked={draft.snapEnabled === true}
          disabled={!snapEnabledAvailable || busy}
          title={snapEnabledTitle}
          onChange={event => onSnapEnabled(event.target.checked)}
        />
        <label
          htmlFor="concept-preferences-snap-enabled"
          className={`concept-preferences__label${snapEnabledAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={snapEnabledTitle}
        >
          {t('options.field.snapEnabled')}
        </label>
      </div>
      <div className="concept-preferences__row">
        <input
          id="concept-preferences-hover-preview"
          type="checkbox"
          className="concept-preferences__check"
          checked={draft.hoverPreview === true}
          disabled={!hoverPreviewAvailable || busy}
          title={hoverPreviewTitle}
          onChange={event => onHoverPreview(event.target.checked)}
        />
        <label
          htmlFor="concept-preferences-hover-preview"
          className={`concept-preferences__label${hoverPreviewAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={hoverPreviewTitle}
        >
          {t('options.field.hoverPreview')}
        </label>
      </div>
    </section>
  );
}
