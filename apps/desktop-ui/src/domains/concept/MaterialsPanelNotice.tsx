// The Materials tray notice line, split out of `MaterialsPanel.tsx` so the
// panel keeps the read state, its reason and the document presence checks
// while this module only draws the current notice from explicit props.
import { useI18n } from '../../context.ts';

/** The visible notices the tray can show above its tab body. */
export type MaterialsPanelNoticeKind = 'error' | 'no_document' | 'loading';

interface MaterialsPanelNoticeProps {
  readonly kind: MaterialsPanelNoticeKind | null;
  readonly reason: string;
}

/**
 * The read error, the no-document hint or the first-load hint. The body picks
 * the kind; this module only renders it with the i18n copy and the error text
 * the read returned.
 */
export function MaterialsPanelNotice({ kind, reason }: MaterialsPanelNoticeProps) {
  const { t } = useI18n();
  if (kind === 'error') {
    return (
      <p className="concept-materialsPanel__notice" role="alert">
        {t('concept.materials.error')}: {reason}
      </p>
    );
  }
  if (kind === 'no_document') {
    return <p className="concept-materialsPanel__notice">{t('concept.materials.no_document')}</p>;
  }
  if (kind === 'loading') {
    return <p className="concept-materialsPanel__notice">{t('concept.materials.loading')}</p>;
  }
  return null;
}
