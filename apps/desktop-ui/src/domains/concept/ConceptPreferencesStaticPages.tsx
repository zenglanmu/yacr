// Preferences > Accessibility, Applications, Graphics and Template: the
// static pages whose rows stay disabled with the neutral unavailable title.
//
// The shared `DisabledCheck` helper also renders the disabled rows on the
// live General and Compatibility pages; those pages keep their staged draft
// state in the window and pass only the translator down to these controls.
import React from 'react';
import type { Translator } from '../../i18n.ts';

export function unavailable(t: Translator): string {
  return t('concept.preferences.unavailable');
}

export function DisabledCheck({
  t,
  id,
  labelKey,
  checked = false,
  indent = false,
  name,
  type = 'checkbox',
}: {
  readonly t: Translator;
  readonly id: string;
  readonly labelKey: string;
  readonly checked?: boolean;
  readonly indent?: boolean;
  readonly name?: string;
  readonly type?: 'checkbox' | 'radio';
}) {
  return (
    <div className={`concept-preferences__row${indent ? ' concept-preferences__row--indent' : ''}`}>
      <input
        id={id}
        type={type}
        name={name}
        className="concept-preferences__check"
        checked={checked}
        readOnly
        disabled
        title={unavailable(t)}
      />
      <label htmlFor={id} className="concept-preferences__label concept-preferences__label--disabled" title={unavailable(t)}>
        {t(labelKey)}
      </label>
    </div>
  );
}

export function AccessibilityPage({ t }: { readonly t: Translator }) {
  const colors: readonly { readonly id: string; readonly labelKey: string; readonly swatch: string }[] = [
    { id: 'x', labelKey: 'concept.preferences.accessibility.axis_x', swatch: 'x' },
    { id: 'y', labelKey: 'concept.preferences.accessibility.axis_y', swatch: 'y' },
    { id: 'z', labelKey: 'concept.preferences.accessibility.axis_z', swatch: 'z' },
  ];
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.accessibility.axis_colors')}</h3>
        {colors.map(entry => (
          <div key={entry.id} className="concept-preferences__row">
            <span className="concept-preferences__label" title={unavailable(t)}>
              {t(entry.labelKey)}
            </span>
            <button
              type="button"
              className={`concept-preferences__swatch concept-preferences__swatch--${entry.swatch}`}
              aria-label={t(entry.labelKey)}
              title={unavailable(t)}
              disabled
            />
          </div>
        ))}
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.accessibility.other_colors')}</h3>
        <div className="concept-preferences__row">
          <span className="concept-preferences__label" title={unavailable(t)}>
            {t('concept.preferences.accessibility.parallel')}
          </span>
          <button
            type="button"
            className="concept-preferences__swatch concept-preferences__swatch--parallel"
            aria-label={t('concept.preferences.accessibility.parallel')}
            title={unavailable(t)}
            disabled
          />
        </div>
        <div className="concept-preferences__row">
          <span className="concept-preferences__label" title={unavailable(t)}>
            {t('concept.preferences.accessibility.tangents')}
          </span>
          <button
            type="button"
            className="concept-preferences__swatch concept-preferences__swatch--tangent"
            aria-label={t('concept.preferences.accessibility.tangents')}
            title={unavailable(t)}
            disabled
          />
        </div>
        <div className="concept-preferences__row concept-preferences__row--flush">
          <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
            {t('concept.preferences.accessibility.reset_all')}
          </button>
        </div>
      </section>
    </div>
  );
}

export function ApplicationsPage({ t }: { readonly t: Translator }) {
  return (
    <section className="concept-preferences__group">
      <h3 className="concept-preferences__group-title">{t('concept.preferences.applications.image_editor')}</h3>
      <div className="concept-preferences__row">
        <span className="concept-preferences__label" title={unavailable(t)}>
          {t('concept.preferences.applications.editor_label')}
        </span>
        <input
          type="text"
          className="concept-preferences__input"
          aria-label={t('concept.preferences.applications.editor_label')}
          title={unavailable(t)}
          readOnly
          disabled
        />
        <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
          {t('concept.preferences.applications.choose')}
        </button>
      </div>
    </section>
  );
}

export function GraphicsPage({ t }: { readonly t: Translator }) {
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.settings')}</h3>
        <div className="concept-preferences__row">
          <span className="concept-preferences__label" title={unavailable(t)}>
            {t('concept.preferences.graphics.multisample')}
          </span>
          <select className="concept-preferences__select" aria-label={t('concept.preferences.graphics.multisample')} title={unavailable(t)} disabled />
        </div>
        <DisabledCheck t={t} id="concept-preferences-fast-feedback" labelKey="concept.preferences.graphics.fast_feedback" />
        <DisabledCheck t={t} id="concept-preferences-max-texture" labelKey="concept.preferences.graphics.max_texture" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.capabilities')}</h3>
        <div className="concept-preferences__row">
          <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
            {t('concept.preferences.graphics.engine_details')}
          </button>
          <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
            {t('concept.preferences.graphics.show_log')}
          </button>
        </div>
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.engine')}</h3>
        <DisabledCheck t={t} type="radio" name="concept-preferences-engine" id="concept-preferences-engine-new" labelKey="concept.preferences.graphics.engine_new" />
        <DisabledCheck t={t} type="radio" name="concept-preferences-engine" id="concept-preferences-engine-classic" labelKey="concept.preferences.graphics.engine_classic" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.gpu_selection')}</h3>
        <div
          className="concept-preferences__listbox"
          role="listbox"
          aria-label={t('concept.preferences.graphics.gpu_selection')}
          title={unavailable(t)}
        />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.enhance')}</h3>
        <DisabledCheck t={t} id="concept-preferences-metalness" labelKey="concept.preferences.graphics.metalness" />
        <DisabledCheck t={t} id="concept-preferences-roughness" labelKey="concept.preferences.graphics.roughness" />
        <div className="concept-preferences__row">
          <input
            type="range"
            className="concept-preferences__slider"
            aria-label={t('concept.preferences.graphics.metalness')}
            title={unavailable(t)}
            disabled
          />
          <input
            type="range"
            className="concept-preferences__slider"
            aria-label={t('concept.preferences.graphics.roughness')}
            title={unavailable(t)}
            disabled
          />
        </div>
      </section>
    </div>
  );
}

export function TemplatePage({ t }: { readonly t: Translator }) {
  return (
    <section className="concept-preferences__group">
      <h3 className="concept-preferences__group-title">{t('concept.preferences.template.title')}</h3>
      <div className="concept-preferences__row">
        <span className="concept-preferences__label" title={unavailable(t)}>
          {t('concept.preferences.template.default_template')}
        </span>
      </div>
      <div
        className="concept-preferences__listbox"
        role="listbox"
        aria-label={t('concept.preferences.template.list')}
        title={unavailable(t)}
      />
    </section>
  );
}
