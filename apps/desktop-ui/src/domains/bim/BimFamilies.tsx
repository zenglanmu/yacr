// The BIM Families tray panel.
//
// The list is the host's own `cad_status.bimFamilies` projection (imported RVT /
// IFC family definitions and their types/parameters). It keeps no local family
// store and never paints an optimistic selection: pressing "Select instances"
// runs `selectBimFamilyType`, which queries `cad_bim_query` and then sends one
// `cad_select_entities` request; the next status push is the real selection.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { bimFamiliesOf } from '../../cad/cad-status-shape.ts';
import { selectBimFamilyType } from '../../bim/family-select.ts';
import { familySelectErrorText, familyViews } from './family-model.ts';
import './families.css';

export function BimFamiliesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const families = familyViews(bimFamiliesOf(shell.status));
  const [busyType, setBusyType] = useState<string | null>(null);
  const [error, setError] = useState<{ readonly typeId: string; readonly text: string } | null>(null);

  const selectType = (typeId: string) => {
    if (busyType !== null) return;
    setBusyType(typeId);
    setError(null);
    void selectBimFamilyType(invoke, typeId).then(result => {
      setBusyType(null);
      if (result.kind === 'error') {
        setError({ typeId, text: familySelectErrorText(t, result.reason) });
      }
    });
  };

  return (
    <div className="bim-families">
      <p className="concept-panel__hint">{t('bim.families.hint')}</p>
      {families.length === 0 ? (
        <p className="concept-panel__hint">{t('bim.families.empty')}</p>
      ) : (
        <ul className="bim-families__list">
          {families.map(family => (
            <li
              className="bim-families__family"
              key={`${family.source}:${family.name}`}
              data-family={family.name}
            >
              <div className="bim-families__family-head">
                <span className="bim-families__name" title={family.name}>{family.name}</span>
                <span className="bim-families__meta">
                  {t('bim.families.types')}: {family.types.length}
                  {family.category === null ? '' : ` · ${t('bim.families.category')}: ${family.category}`}
                  {' · '}
                  {t('bim.families.source')}: {family.source.toUpperCase()}
                </span>
              </div>
              <ul className="bim-families__types">
                {family.types.map(type => (
                  <li
                    className="bim-families__type"
                    key={type.id}
                    data-family-type={type.id}
                  >
                    <div className="bim-families__type-head">
                      <span className="bim-families__type-name" title={type.name}>{type.name}</span>
                      <span className="bim-families__meta">
                        {t('bim.families.instances')}: {type.instanceCount}
                        {' · '}
                        {t('bim.families.parameters')}: {type.parameterCount}
                      </span>
                      <button
                        type="button"
                        className="concept-panel__action"
                        disabled={type.instanceCount === 0 || busyType !== null}
                        title={t('bim.families.select_hint')}
                        onClick={() => selectType(type.id)}
                      >
                        {t('bim.families.select')}
                      </button>
                    </div>
                    {type.instanceCount === 0 ? (
                      <p className="concept-panel__hint">{t('bim.families.no_instances')}</p>
                    ) : null}
                    {error?.typeId === type.id ? (
                      <p className="concept-panel__hint bim-families__error" role="alert">
                        {error.text}
                      </p>
                    ) : null}
                    {type.parameters.length === 0 ? null : (
                      <details className="bim-families__params">
                        <summary>
                          {t('bim.families.parameters')} ({type.parameterCount})
                        </summary>
                        <ul className="bim-families__param-list">
                          {type.shownParameters.map((param, index) => (
                            <li
                              className="bim-families__param"
                              key={`${param.group}:${param.name}:${index}`}
                            >
                              <span className="bim-families__param-group">{param.group}</span>
                              <span className="bim-families__param-name">{param.name}</span>
                              <span className="bim-families__param-value">{param.value}</span>
                            </li>
                          ))}
                        </ul>
                        {type.moreParameters > 0 ? (
                          <p className="concept-panel__hint">
                            {t('bim.families.more_parameters', { count: type.moreParameters })}
                          </p>
                        ) : null}
                      </details>
                    )}
                  </li>
                ))}
              </ul>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
