// Display-only rows for the Entity Info panel's Info tab: the real Tag editor
// (select + swatch + status/error lines), the read-only official fields, and
// the neutral disabled toggle group. Every value and callback comes from the
// panel; this module owns no state, stores, commands or IPC.
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import {
  entityInfoFieldTitleKey,
  entityInfoTagFailureText,
  entityInfoTagMessageKey,
} from './entity-info.ts';
import type {
  EntityInfoField,
  EntityInfoTagFailure,
  EntityInfoTagField as EntityInfoTagFieldModel,
} from './entity-info.ts';

const EMPTY_VALUE = '\u2014';

// The four official Toggle glyphs are shown disabled until the host exposes
// real visibility / lock / shadow switches for the selection.
const TOGGLE_ICONS: readonly IconName[] = ['eye', 'lock', 'sun', 'view'];

export interface EntityInfoTagFieldProps {
  readonly baseId: string;
  readonly field: EntityInfoField;
  readonly tag: EntityInfoTagFieldModel;
  readonly tagBusy: boolean;
  readonly tagFailure: EntityInfoTagFailure | null;
  readonly onTagChange: (name: string) => void;
  readonly onRetry: () => void;
}

/** The real Tag editor row with its swatch, status line, retry and failure alert. */
export function EntityInfoTagField({
  baseId,
  field,
  tag,
  tagBusy,
  tagFailure,
  onTagChange,
  onRetry,
}: EntityInfoTagFieldProps) {
  const { t } = useI18n();
  const tagDisabled = !tag.editable || tagBusy;
  const tagReason = tag.readError ?? '';
  const localizeTag = (key: string | null): string | null => {
    if (key === null) return null;
    return key === 'concept.entity_info.tag_read_failed'
      ? t(key, { reason: tagReason })
      : t(key);
  };
  const tagTitle = tagBusy
    ? t('concept.entity_info.tag_busy')
    : tag.editable
      ? tag.display ?? undefined
      : localizeTag(tag.titleKey) ?? tag.display ?? undefined;
  const tagMessage = tag.readError !== null
    ? t('concept.entity_info.tag_read_failed', { reason: tag.readError })
    : localizeTag(entityInfoTagMessageKey(tag.status));
  const tagFailureMessage = entityInfoTagFailureText(t, tagFailure);
  const tagSwatch = tag.choices.find(option => option.name === tag.current)?.color ?? null;
  return (
    <div className="concept-entityinfo__tag-field">
      <label className="concept-entityinfo__row">
        <span className="concept-entityinfo__label">{t(field.labelKey)}</span>
        <span className="concept-entityinfo__tag-control">
          {tagSwatch !== null ? (
            <span
              className="concept-entityinfo__tag-swatch"
              style={{ background: tagSwatch }}
              title={tagSwatch}
              aria-hidden="true"
            />
          ) : null}
          <select
            id={`${baseId}-tag`}
            className={`concept-entityinfo__field concept-entityinfo__tag${tag.current === null ? ' is-empty' : ''}`}
            value={tag.current ?? ''}
            disabled={tagDisabled}
            aria-disabled={tagDisabled ? 'true' : undefined}
            aria-busy={tagBusy ? 'true' : undefined}
            aria-label={t(field.labelKey)}
            title={tagTitle}
            onChange={event => { onTagChange(event.currentTarget.value); }}
          >
            {tag.current === null ? <option value="">{EMPTY_VALUE}</option> : null}
            {tag.choices.map(option => (
              <option key={option.name} value={option.name}>{option.name}</option>
            ))}
          </select>
        </span>
      </label>
      {tagMessage !== null ? (
        <p className="concept-entityinfo__tag-message">
          {tagMessage}
          {tag.readError !== null || tag.status === 'read_failed' || tag.status === 'waiting' ? (
            <button
              type="button"
              className="concept-entityinfo__tag-retry"
              onClick={onRetry}
            >
              {t('concept.entity_info.tag_retry')}
            </button>
          ) : null}
        </p>
      ) : null}
      {tagFailureMessage !== null ? (
        <p
          className="concept-entityinfo__tag-message is-error"
          role="alert"
          title={tagFailure?.reason ?? undefined}
        >
          {tagFailureMessage}
        </p>
      ) : null}
    </div>
  );
}

export interface EntityInfoFieldValueProps {
  readonly field: EntityInfoField;
}

/** One read-only official field: real value when present, neutral em dash otherwise. */
export function EntityInfoFieldValue({ field }: EntityInfoFieldValueProps) {
  const { t } = useI18n();
  const empty = field.state !== 'value';
  const title = field.state === 'value'
    ? field.value ?? undefined
    : t(entityInfoFieldTitleKey(field.state) ?? 'concept.entity_info.unavailable');
  return (
    <label className="concept-entityinfo__row">
      <span className="concept-entityinfo__label">{t(field.labelKey)}</span>
      <input
        type="text"
        className={`concept-entityinfo__field${empty ? ' is-empty' : ''}`}
        value={field.state === 'value' ? field.value ?? '' : EMPTY_VALUE}
        readOnly
        disabled
        aria-disabled="true"
        title={title}
      />
    </label>
  );
}

/** The disabled toggle group with its neutral unavailable title and labels. */
export function EntityInfoToggles() {
  const { t } = useI18n();
  return (
    <div className="concept-entityinfo__row">
      <span className="concept-entityinfo__label">{t('concept.entity_info.field_toggles')}</span>
      <span className="concept-entityinfo__toggles" title={t('concept.entity_info.control_unavailable')}>
        {TOGGLE_ICONS.map(name => (
          <button
            key={name}
            type="button"
            className="concept-entityinfo__toggle"
            disabled
            aria-disabled="true"
            aria-label={t('concept.entity_info.control_unavailable')}
            title={t('concept.entity_info.control_unavailable')}
          >
            <Icon name={name} size={14} />
          </button>
        ))}
      </span>
    </div>
  );
}
