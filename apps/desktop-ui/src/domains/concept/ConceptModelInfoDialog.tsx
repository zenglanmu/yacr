// The Model Info window: a fixed overlay with the eleven-category sidebar and
// the selected page. The component gates itself on the open flag and is mounted
// by the host dialog layer. Real values come from `cad_status`; controls without
// a backing store or command stay disabled with a neutral title.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import {
  closeConceptModelInfoDialog,
  conceptModelInfoDialogOpen,
  subscribeConceptModelInfoDialog,
} from './model-info-dialog.ts';
import {
  CONCEPT_MODEL_INFO_CATEGORIES,
  modelInfoFile,
  modelInfoStatistics,
  modelInfoUnits,
} from './model-info.ts';
import type {
  ConceptModelInfoCategoryId,
  ModelInfoFileSource,
  ModelInfoStatusSource,
  ModelInfoValueRow,
} from './model-info.ts';
import './concept-model-info.css';

function Group({
  titleKey,
  t,
  children,
}: {
  readonly titleKey: string;
  readonly t: Translator;
  readonly children: React.ReactNode;
}) {
  return (
    <section className="concept-model-info__group" aria-label={t(titleKey)}>
      <h3 className="concept-model-info__group-title">{t(titleKey)}</h3>
      {children}
    </section>
  );
}

function DisabledCheck({ labelKey, t }: { readonly labelKey: string; readonly t: Translator }) {
  const title = t('concept.model_info.unavailable');
  return (
    <label className="concept-model-info__check is-disabled" title={title}>
      <input type="checkbox" disabled />
      <span>{t(labelKey)}</span>
    </label>
  );
}

function DisabledSpinbox({ labelKey, t }: { readonly labelKey: string; readonly t: Translator }) {
  const title = t('concept.model_info.unavailable');
  return (
    <span className="concept-model-info__spinbox" title={title}>
      <input
        type="text"
        className="concept-model-info__spin"
        value=""
        readOnly
        disabled
        aria-label={t(labelKey)}
      />
      <span className="concept-model-info__spin-buttons" aria-hidden="true">
        <span />
        <span />
      </span>
    </span>
  );
}

function DisabledButton({
  labelKey,
  t,
  className,
}: {
  readonly labelKey: string;
  readonly t: Translator;
  readonly className?: string;
}) {
  return (
    <button
      type="button"
      className={className ?? 'concept-model-info__button'}
      title={t('concept.model_info.unavailable')}
      disabled
    >
      {t(labelKey)}
    </button>
  );
}

function ValueField({ row, t }: { readonly row: ModelInfoValueRow; readonly t: Translator }) {
  const text = row.available
    ? row.valueKey !== undefined
      ? t(row.valueKey)
      : row.value ?? ''
    : '';
  const title = row.available
    ? t('concept.model_info.read_only')
    : t('concept.model_info.unavailable');
  return (
    <div className="concept-model-info__field">
      <span className="concept-model-info__field-label">{t(row.labelKey)}</span>
      <input
        type="text"
        className="concept-model-info__input"
        value={text}
        readOnly
        disabled
        title={title}
        aria-label={t(row.labelKey)}
      />
    </div>
  );
}

function AnimationPage({ t }: { readonly t: Translator }) {
  return (
    <>
      <Group titleKey="concept.model_info.animation.scene_transitions" t={t}>
        <DisabledCheck labelKey="concept.model_info.animation.enable_scene_transitions" t={t} />
        <div className="concept-model-info__row">
          <DisabledSpinbox labelKey="concept.model_info.animation.scene_transitions" t={t} />
          <span className="concept-model-info__unit">{t('concept.model_info.animation.seconds')}</span>
        </div>
      </Group>
      <Group titleKey="concept.model_info.animation.scene_delay" t={t}>
        <div className="concept-model-info__row">
          <DisabledSpinbox labelKey="concept.model_info.animation.scene_delay" t={t} />
          <span className="concept-model-info__unit">{t('concept.model_info.animation.seconds')}</span>
        </div>
      </Group>
    </>
  );
}

function ClassificationsPage({ t }: { readonly t: Translator }) {
  return (
    <Group titleKey="concept.model_info.classifications.group" t={t}>
      <div className="concept-model-info__row concept-model-info__row--stacked">
        <ul
          className="concept-model-info__list"
          aria-label={t('concept.model_info.classifications.list_label')}
          title={t('concept.model_info.unavailable')}
        >
          <li className="concept-model-info__list-item is-disabled">
            {t('concept.model_info.unavailable')}
          </li>
        </ul>
      </div>
      <div className="concept-model-info__button-row">
        <DisabledButton labelKey="concept.model_info.classifications.import" t={t} />
      </div>
    </Group>
  );
}

function ComponentsPage({ t }: { readonly t: Translator }) {
  return (
    <Group titleKey="concept.model_info.components.group" t={t}>
      <div className="concept-model-info__row concept-model-info__row--stacked">
        <DisabledCheck labelKey="concept.model_info.components.hide_rest" t={t} />
        <DisabledCheck labelKey="concept.model_info.components.hide_similar" t={t} />
        <DisabledCheck labelKey="concept.model_info.components.show_axes" t={t} />
      </div>
    </Group>
  );
}

function CreditsPage({ t }: { readonly t: Translator }) {
  return (
    <>
      <Group titleKey="concept.model_info.credits.model_credit" t={t}>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.credits.claim" t={t} />
        </div>
      </Group>
      <Group titleKey="concept.model_info.credits.authors" t={t}>
        <ul
          className="concept-model-info__list"
          aria-label={t('concept.model_info.credits.authors')}
          title={t('concept.model_info.unavailable')}
        >
          <li className="concept-model-info__list-item is-disabled">
            {t('concept.model_info.unavailable')}
          </li>
        </ul>
      </Group>
    </>
  );
}

function DimensionsPage({ t }: { readonly t: Translator }) {
  return (
    <>
      <Group titleKey="concept.model_info.dimensions.font" t={t}>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.dimensions.fonts" t={t} />
          <DisabledButton labelKey="concept.model_info.dimensions.color" t={t} />
        </div>
      </Group>
      <Group titleKey="concept.model_info.dimensions.leader" t={t}>
        <div className="concept-model-info__field">
          <span className="concept-model-info__field-label">
            {t('concept.model_info.dimensions.leader')}
          </span>
          <input
            type="text"
            className="concept-model-info__input"
            value=""
            readOnly
            disabled
            title={t('concept.model_info.unavailable')}
            aria-label={t('concept.model_info.dimensions.leader')}
          />
        </div>
      </Group>
      <Group titleKey="concept.model_info.dimensions.alignment" t={t}>
        <fieldset className="concept-model-info__radio-group" disabled>
          <label className="concept-model-info__radio" title={t('concept.model_info.unavailable')}>
            <input type="radio" name="concept-model-info-dimension-alignment" disabled />
            <span>{t('concept.model_info.dimensions.align_screen')}</span>
          </label>
          <label className="concept-model-info__radio" title={t('concept.model_info.unavailable')}>
            <input type="radio" name="concept-model-info-dimension-alignment" disabled />
            <span>{t('concept.model_info.dimensions.align_dimension')}</span>
          </label>
        </fieldset>
      </Group>
    </>
  );
}

function FilePage({
  t,
  source,
}: {
  readonly t: Translator;
  readonly source: ModelInfoFileSource | null;
}) {
  const file = modelInfoFile(source);
  return (
    <Group titleKey="concept.model_info.file.group" t={t}>
      {file.rows.map(row => (
        <ValueField key={row.id} row={row} t={t} />
      ))}
      {file.hasDocument ? null : (
        <p className="concept-model-info__empty">{t('concept.model_info.file.empty')}</p>
      )}
    </Group>
  );
}

function GeoPage({ t }: { readonly t: Translator }) {
  return (
    <>
      <Group titleKey="concept.model_info.geo.group" t={t}>
        <div className="concept-model-info__geo">
          <span className="concept-model-info__geo-icon" aria-hidden="true">
            <Icon name="pin" size={18} />
          </span>
          <span>{t('concept.model_info.geo.unavailable')}</span>
        </div>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.geo.add_location" t={t} />
        </div>
      </Group>
      <div className="concept-model-info__advanced">
        <h3 className="concept-model-info__advanced-title">
          {t('concept.model_info.geo.advanced')}
        </h3>
        <DisabledButton labelKey="concept.model_info.geo.set_manual" t={t} />
      </div>
    </>
  );
}

function RenderingPage({ t }: { readonly t: Translator }) {
  return (
    <Group titleKey="concept.model_info.rendering.group" t={t}>
      <DisabledCheck labelKey="concept.model_info.rendering.anti_aliased" t={t} />
    </Group>
  );
}

function StatisticsPage({
  t,
  status,
}: {
  readonly t: Translator;
  readonly status: ModelInfoStatusSource | null;
}) {
  const rows = modelInfoStatistics(status);
  return (
    <Group titleKey="concept.model_info.statistics.entire_model" t={t}>
      <DisabledCheck labelKey="concept.model_info.statistics.show_nested" t={t} />
      <table className="concept-model-info__table">
        <thead>
          <tr>
            <th scope="col">{t('concept.model_info.statistics.name')}</th>
            <th scope="col" className="concept-model-info__count-cell">
              {t('concept.model_info.statistics.count')}
            </th>
          </tr>
        </thead>
        <tbody>
          {rows.map(row => (
            <tr key={row.id}>
              <td>{t(row.labelKey)}</td>
              <td className="concept-model-info__count-cell">{row.count}</td>
            </tr>
          ))}
          {rows.length === 0 ? (
            <tr className="is-placeholder">
              <td colSpan={2}>{t('concept.model_info.statistics.empty')}</td>
            </tr>
          ) : null}
        </tbody>
      </table>
      <div className="concept-model-info__button-row">
        <DisabledButton labelKey="concept.model_info.statistics.purge" t={t} />
        <DisabledButton labelKey="concept.model_info.statistics.fix" t={t} />
      </div>
    </Group>
  );
}

function TextPage({ t }: { readonly t: Translator }) {
  return (
    <>
      <Group titleKey="concept.model_info.text.screen" t={t}>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.text.fonts" t={t} />
          <DisabledButton labelKey="concept.model_info.text.color" t={t} />
        </div>
      </Group>
      <Group titleKey="concept.model_info.text.leader" t={t}>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.text.fonts" t={t} />
          <DisabledButton labelKey="concept.model_info.text.color" t={t} />
        </div>
      </Group>
    </>
  );
}

function UnitsPage({
  t,
  status,
}: {
  readonly t: Translator;
  readonly status: ModelInfoStatusSource | null;
}) {
  const units = modelInfoUnits(status);
  return (
    <>
      <Group titleKey="concept.model_info.units.format" t={t}>
        {units.formatRows.map(row => (
          <ValueField key={row.id} row={row} t={t} />
        ))}
        <DisabledCheck labelKey="concept.model_info.units.enable_length_snapping" t={t} />
      </Group>
      <Group titleKey="concept.model_info.units.angle" t={t}>
        {units.angleRows.map(row => (
          <ValueField key={row.id} row={row} t={t} />
        ))}
        <DisabledCheck labelKey="concept.model_info.units.enable_angle_snapping" t={t} />
      </Group>
      {units.available ? null : (
        <p className="concept-model-info__empty">{t('concept.model_info.units.unavailable')}</p>
      )}
    </>
  );
}

function renderPage(
  id: ConceptModelInfoCategoryId,
  t: Translator,
  status: ModelInfoStatusSource | null,
  fileSource: ModelInfoFileSource | null,
): React.ReactNode {
  switch (id) {
    case 'animation':
      return <AnimationPage t={t} />;
    case 'classifications':
      return <ClassificationsPage t={t} />;
    case 'components':
      return <ComponentsPage t={t} />;
    case 'credits':
      return <CreditsPage t={t} />;
    case 'dimensions':
      return <DimensionsPage t={t} />;
    case 'file':
      return <FilePage t={t} source={fileSource} />;
    case 'geo-location':
      return <GeoPage t={t} />;
    case 'rendering':
      return <RenderingPage t={t} />;
    case 'statistics':
      return <StatisticsPage t={t} status={status} />;
    case 'text':
      return <TextPage t={t} />;
    case 'units':
      return <UnitsPage t={t} status={status} />;
  }
}

const EMPTY_TAB_REFS: Record<ConceptModelInfoCategoryId, HTMLButtonElement | null> = {
  animation: null,
  classifications: null,
  components: null,
  credits: null,
  dimensions: null,
  file: null,
  'geo-location': null,
  rendering: null,
  statistics: null,
  text: null,
  units: null,
};

export function ConceptModelInfoDialog() {
  const { t } = useI18n();
  const shell = useShell();
  const open = useSyncExternalStore(
    subscribeConceptModelInfoDialog,
    conceptModelInfoDialogOpen,
    conceptModelInfoDialogOpen,
  );
  const [active, setActive] = useState<ConceptModelInfoCategoryId>('animation');
  const activeRef = useRef<ConceptModelInfoCategoryId>(active);
  activeRef.current = active;
  const tabRefs = useRef<Record<ConceptModelInfoCategoryId, HTMLButtonElement | null>>({
    ...EMPTY_TAB_REFS,
  });

  // Move focus into the window when it opens; Escape closes it and the opener
  // gets focus back when the window closes again.
  useEffect(() => {
    if (!open) return;
    const previous = document.activeElement;
    tabRefs.current[activeRef.current]?.focus();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      closeConceptModelInfoDialog();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      window.removeEventListener('keydown', onKeyDown, true);
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, [open]);

  if (!open) return null;

  function focusCategory(index: number): void {
    const count = CONCEPT_MODEL_INFO_CATEGORIES.length;
    const next = CONCEPT_MODEL_INFO_CATEGORIES[(index + count) % count];
    setActive(next.id);
    tabRefs.current[next.id]?.focus();
  }

  function onCategoryKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, index: number): void {
    if (event.key === 'ArrowDown' || event.key === 'ArrowRight') {
      event.preventDefault();
      focusCategory(index + 1);
    } else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') {
      event.preventDefault();
      focusCategory(index - 1);
    } else if (event.key === 'Home') {
      event.preventDefault();
      focusCategory(0);
    } else if (event.key === 'End') {
      event.preventDefault();
      focusCategory(CONCEPT_MODEL_INFO_CATEGORIES.length - 1);
    }
  }

  const status = shell.status as unknown as ModelInfoStatusSource | null;
  const fileSource: ModelInfoFileSource = {
    documentLabel: shell.documentLabel ?? status?.documentLabel ?? null,
    documentProperties: status?.documentProperties ?? null,
  };

  return (
    <div
      className="concept-model-info-layer"
      onPointerDown={event => {
        if (event.target === event.currentTarget) closeConceptModelInfoDialog();
      }}
    >
      <section
        className="concept-model-info"
        role="dialog"
        aria-modal="true"
        aria-labelledby="concept-model-info-title"
      >
        <header className="concept-model-info__titlebar">
          <span className="concept-model-info__title-icon" aria-hidden="true">
            <Icon name="info" size={16} />
          </span>
          <h2 id="concept-model-info-title" className="concept-model-info__title">
            {t('concept.model_info.title')}
          </h2>
          <button
            type="button"
            className="concept-model-info__close-x"
            aria-label={t('concept.model_info.close')}
            title={t('concept.model_info.close')}
            onClick={closeConceptModelInfoDialog}
          >
            <Icon name="close" size={14} />
          </button>
        </header>
        <div className="concept-model-info__body">
          <div
            className="concept-model-info__categories"
            role="tablist"
            aria-orientation="vertical"
            aria-label={t('concept.model_info.categories')}
          >
            {CONCEPT_MODEL_INFO_CATEGORIES.map((category, index) => {
              const selected = category.id === active;
              return (
                <button
                  key={category.id}
                  ref={node => { tabRefs.current[category.id] = node; }}
                  type="button"
                  role="tab"
                  id={`concept-model-info-tab-${category.id}`}
                  className={`concept-model-info__category${selected ? ' is-active' : ''}`}
                  aria-selected={selected}
                  aria-controls={`concept-model-info-panel-${category.id}`}
                  tabIndex={selected ? 0 : -1}
                  onClick={() => setActive(category.id)}
                  onKeyDown={event => onCategoryKeyDown(event, index)}
                >
                  {t(category.labelKey)}
                </button>
              );
            })}
          </div>
          <div
            className="concept-model-info__content"
            role="tabpanel"
            id={`concept-model-info-panel-${active}`}
            aria-labelledby={`concept-model-info-tab-${active}`}
          >
            {renderPage(active, t, status, fileSource)}
          </div>
        </div>
      </section>
    </div>
  );
}
