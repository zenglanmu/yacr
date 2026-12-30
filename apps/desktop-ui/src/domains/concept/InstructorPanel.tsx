// The concept Instructor tray body in the reference panel shape: the active
// tool's icon and name at the top, its real one-line hint, a "Tool Operation"
// section with the host's current step prompt, a media slot, step navigation
// and a learn-more link.
//
// The host owns the active tool; the panel only reads `cad_status.tool` and
// maps it through existing catalog keys and the shared step resolver. There is
// no animation, video or photo to show in this build, so the media slot is an
// honest empty frame and step navigation stays disabled with a neutral title.
// The learn-more control opens the local Help Center at the current tool's
// real reference row; a tool with no matching row keeps it disabled instead of
// fabricating a link.
import React from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { openConceptHelpDialog } from './help-dialog.ts';
import { instructorHelpCommand, instructorToolModel } from './instructor-panel.ts';
import './concept-utility-panels.css';

export function InstructorPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  if (documentLabel === null) {
    return (
      <div className="concept-utility concept-instructor" data-state="empty">
        <p className="concept-utility__empty">{t('concept.panels.no_document')}</p>
      </div>
    );
  }
  const tool = shell.status?.tool ?? null;
  const model = instructorToolModel(tool, key => t(key) !== key);
  const helpCommand = instructorHelpCommand(tool);
  if (model.kind === 'idle') {
    return (
      <div className="concept-utility concept-instructor" data-state="idle">
        <div className="concept-utility__idle">
          <span className="concept-utility__idle-icon" aria-hidden="true">
            <Icon name="info" size={22} />
          </span>
          <p className="concept-utility__hint">{t('concept.instructor.idle')}</p>
        </div>
      </div>
    );
  }
  if (model.kind === 'empty') {
    return (
      <div className="concept-utility concept-instructor" data-state="empty">
        <p className="concept-utility__empty">{t('concept.instructor.unknown')}</p>
      </div>
    );
  }
  const name = model.nameKey === null ? t('concept.instructor.unnamed') : t(model.nameKey);
  const stepText = model.stepKey === null ? null : t(model.stepKey);
  return (
    <div className="concept-utility concept-instructor" data-state="active">
      <header className="concept-utility__header">
        <span className="concept-utility__icon" aria-hidden="true">
          <Icon name={model.icon} size={20} />
        </span>
        <div className="concept-utility__heading">
          <p className="concept-utility__title">{name}</p>
          {model.hintKey !== null ? (
            <p className="concept-utility__hint">{t(model.hintKey)}</p>
          ) : null}
        </div>
      </header>
      <section className="concept-utility__section">
        <h3 className="concept-utility__section-title">{t('concept.instructor.operation')}</h3>
        {stepText !== null ? (
          <div className="concept-utility__step">
            <span className="concept-utility__step-badge">{t('concept.instructor.next_step')}</span>
            <p className="concept-utility__step-text" role="status">{stepText}</p>
          </div>
        ) : (
          <p className="concept-utility__hint" role="status">{t('concept.instructor.active')}</p>
        )}
      </section>
      <section className="concept-utility__section">
        <h3 className="concept-utility__section-title">{t('concept.instructor.keys')}</h3>
        <p className="concept-utility__keys">
          {t('tool.prompt.confirm')} · {t('tool.prompt.cancel')}
        </p>
      </section>
      <div className="concept-utility__media">
        <Icon name="image" size={24} />
        <span>{t('concept.instructor.media_unavailable')}</span>
      </div>
      <div className="concept-utility__nav">
        <button
          type="button"
          className="concept-panel__action concept-utility__nav-button"
          disabled
          title={t('concept.instructor.nav_unavailable')}
        >
          <Icon name="chevronLeft" size={12} />
          {t('concept.instructor.previous')}
        </button>
        <button
          type="button"
          className="concept-panel__action concept-utility__nav-button"
          disabled
          title={t('concept.instructor.nav_unavailable')}
        >
          {t('concept.instructor.next')}
          <Icon name="chevronRight" size={12} />
        </button>
      </div>
      <button
        type="button"
        className="concept-utility__link"
        disabled={helpCommand === null}
        title={helpCommand === null ? t('concept.instructor.learn_more_unavailable') : undefined}
        aria-haspopup={helpCommand === null ? undefined : 'dialog'}
        onClick={helpCommand === null ? undefined : () => openConceptHelpDialog(helpCommand)}
      >
        {t('concept.instructor.learn_more')}
      </button>
    </div>
  );
}
