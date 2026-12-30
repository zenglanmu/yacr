// The concept/BIM tray bodies: entity info, components, styles, tags, instructor,
// the BIM query launcher and the named `pending` panel. Split out of
// `DomainTray.tsx` so that file stays under the code-file ceiling; every one reads
// the host through `cad_status`/`useShell` and dispatches ordinary commands.
import React from 'react';
import { useI18n, useShell } from '../../context.ts';
import { ComponentsPanel } from '../concept/ComponentsPanel.tsx';
import { BIM_ACTION } from '../../ribbon/bim-panel.ts';
import { EntityInfoPanel } from '../concept/EntityInfoPanel.tsx';
import { StylesPanel } from '../concept/StylesPanel.tsx';
import { InstructorPanel } from '../concept/InstructorPanel.tsx';
import type { TrayPanel } from './slots.ts';

export function EntityInfoBody() {
  return <EntityInfoPanel />;
}

export function ComponentsBody() {
  return <ComponentsPanel />;
}

export function StylesBody() {
  return <StylesPanel />;
}

export function TagsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  // `LAYER` is a chrome-local selector admitted even on the start page, so
  // admission alone cannot say whether there is a drawing to inspect. The
  // button is only live while a document is open; no document is its own
  // disabled reason (`concept.tags.no_document`), not an empty layer list.
  const available = shell.canCommand('LAYER') && documentLabel !== null;
  return (
    <>
      <p className="concept-panel__hint">{t('concept.tags.hint')}</p>
      <button
        type="button"
        className="concept-panel__action"
        disabled={!available}
        title={available ? undefined : t('concept.tags.no_document')}
        onClick={() => shell.runCommand('LAYER')}
      >
        {t('concept.tags.open')}
      </button>
    </>
  );
}

export function InstructorBody() {
  return <InstructorPanel />;
}

export function BimQueryBody() {
  const { t } = useI18n();
  const shell = useShell();
  return (
    <>
      <p className="concept-panel__hint">{t('bim.tray.query_hint')}</p>
      <button type="button" className="concept-panel__action" onClick={() => shell.runAction(BIM_ACTION)}>
        {t('bim.panel')}
      </button>
    </>
  );
}

export function PendingBody({ panel }: { readonly panel: TrayPanel }) {
  const { t } = useI18n();
  return <p className="concept-panel__hint">{panel.pendingText ?? t(panel.pendingKey ?? 'concept.pending.panel')}</p>;
}
