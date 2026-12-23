// The Model Info > Statistics page: the real host row counts plus the shared
// Purge and detect-only Audit entries. Admission, the window close and the
// command dispatch stay in the dialog; this page only renders the rows and
// the callbacks it receives.
import type { Translator } from '../../i18n.ts';
import type { ModelInfoStatRow } from './model-info.ts';
import { DisabledButton, DisabledCheck, Group } from './ConceptModelInfoControls.tsx';

export function ConceptModelInfoStatisticsPage({
  t,
  rows,
  purgeAdmitted,
  purgeTitle,
  auditAdmitted,
  auditTitle,
  runPurge,
  runAudit,
}: {
  readonly t: Translator;
  readonly rows: readonly ModelInfoStatRow[];
  readonly purgeAdmitted: boolean;
  readonly purgeTitle: string;
  readonly auditAdmitted: boolean;
  readonly auditTitle: string;
  readonly runPurge: () => void;
  readonly runAudit: () => void;
}) {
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
        <button
          type="button"
          className="concept-model-info__button"
          disabled={!purgeAdmitted}
          title={purgeTitle}
          onClick={runPurge}
        >
          {t('concept.model_info.statistics.purge')}
        </button>
        <button
          type="button"
          className="concept-model-info__button"
          disabled={!auditAdmitted}
          title={auditTitle}
          aria-label={t('concept.model_info.statistics.audit')}
          onClick={runAudit}
        >
          {t('concept.model_info.statistics.audit')}
        </button>
        {/* No repair command exists: the drawing audit is detect-only, so a
            button that claims to fix problems stays disabled with a neutral
            title rather than reporting an audit as a repair. */}
        <DisabledButton labelKey="concept.model_info.statistics.fix" t={t} />
      </div>
    </Group>
  );
}
