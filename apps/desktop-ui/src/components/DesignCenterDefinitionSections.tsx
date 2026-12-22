// DesignCenter drawing-content sections for layers, linetypes, text styles and
// dimension styles.
//
// Layers, linetypes and text styles are selectable and their rows offer the
// real Insert action: `ADCINSERT "<path>" <LAYER|LINETYPE|STYLE> "<name>"` goes
// through the panel's one command funnel. Dimension styles stay disabled with a
// short neutral reason. The component never calls the host itself and never
// reports success: the panel refreshes the content index after a command and
// shows host refusals verbatim.
import { useI18n } from '../context.ts';
import { Button } from './primitives.tsx';
import {
  designCenterFlagText,
  designCenterHexColor,
  designCenterInsertDefinitionCommand,
} from '../tools/design-center.ts';
import type {
  DesignCenterContentAnswer,
  DesignCenterDefinitionKind,
  DesignCenterDefinitionSelection,
} from '../tools/design-center.ts';

const LAYER_KIND: DesignCenterDefinitionKind = 'LAYER';
const LINETYPE_KIND: DesignCenterDefinitionKind = 'LINETYPE';
const STYLE_KIND: DesignCenterDefinitionKind = 'STYLE';

interface DesignCenterDefinitionSectionsProps {
  readonly content: DesignCenterContentAnswer;
  readonly selected: DesignCenterDefinitionSelection | null;
  readonly busy: boolean;
  readonly canCommand: (line: string) => boolean;
  readonly onSelect: (kind: DesignCenterDefinitionKind, name: string) => void;
  readonly onInsert: (kind: DesignCenterDefinitionKind, name: string) => void;
}

export function DesignCenterDefinitionSections({
  content,
  selected,
  busy,
  canCommand,
  onSelect,
  onInsert,
}: DesignCenterDefinitionSectionsProps) {
  const { t } = useI18n();
  const yes = t('design_center.content.yes');
  const no = t('design_center.content.no');
  const unavailable = t('design_center.size.unavailable');

  function nameButton(kind: DesignCenterDefinitionKind, name: string) {
    const isSelected = selected !== null && selected.kind === kind && selected.name === name;
    return (
      <button
        type="button"
        className={isSelected ? 'design-center__block is-selected' : 'design-center__block'}
        aria-pressed={isSelected}
        onClick={() => { onSelect(kind, name); }}
      >
        {name}
      </button>
    );
  }

  function insertButton(kind: DesignCenterDefinitionKind, name: string) {
    const line = designCenterInsertDefinitionCommand(content.path, kind, name);
    const canInsert = line !== null && !busy && canCommand(line);
    const title = line === null
      ? t('design_center.insert.invalid_definition_name')
      : busy || !canCommand(line)
        ? t('design_center.insert.disabled')
        : t('design_center.insert.definition_action');
    return (
      <Button
        type="button"
        size="xs"
        data-action="insert"
        disabled={!canInsert}
        title={title}
        onClick={() => {
          if (canInsert) onInsert(kind, name);
        }}
      >
        {t('design_center.action.insert')}
      </Button>
    );
  }

  return (
    <>
      <section className="design-center__content-section" data-testid="design-center-content-layers">
        <h4>
          {t('design_center.content.layers')}
          <span className="design-center__count">{content.counts.layers}</span>
        </h4>
        {content.layers.length === 0 ? (
          <p className="quick-view__empty">{t('design_center.content.empty.layers')}</p>
        ) : (
          <table className="design-center__grid">
            <thead>
              <tr>
                <th scope="col">{t('design_center.content.column.name')}</th>
                <th scope="col">{t('design_center.content.column.visible')}</th>
                <th scope="col">{t('design_center.content.column.locked')}</th>
                <th scope="col">{t('design_center.content.column.color')}</th>
                <th scope="col">{t('design_center.content.column.linetype')}</th>
                <th scope="col">{t('design_center.content.column.action')}</th>
              </tr>
            </thead>
            <tbody>
              {content.layers.map((layer, index) => (
                <tr key={`${layer.name}:${index}`}>
                  <th scope="row">{nameButton(LAYER_KIND, layer.name)}</th>
                  <td>{designCenterFlagText(layer.visible, yes, no, unavailable)}</td>
                  <td>{designCenterFlagText(layer.locked, yes, no, unavailable)}</td>
                  <td>{designCenterHexColor(layer.colorRgb)}</td>
                  <td>{layer.linetype}</td>
                  <td>{insertButton(LAYER_KIND, layer.name)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      <section className="design-center__content-section" data-testid="design-center-content-linetypes">
        <h4>
          {t('design_center.content.linetypes')}
          <span className="design-center__count">{content.counts.linetypes}</span>
        </h4>
        {content.linetypes.length === 0 ? (
          <p className="quick-view__empty">{t('design_center.content.empty.linetypes')}</p>
        ) : (
          <table className="design-center__grid">
            <thead>
              <tr>
                <th scope="col">{t('design_center.content.column.name')}</th>
                <th scope="col">{t('design_center.content.column.pattern')}</th>
                <th scope="col">{t('design_center.content.column.complex')}</th>
                <th scope="col">{t('design_center.content.column.action')}</th>
              </tr>
            </thead>
            <tbody>
              {content.linetypes.map((linetype, index) => (
                <tr key={`${linetype.name}:${index}`}>
                  <th scope="row">{nameButton(LINETYPE_KIND, linetype.name)}</th>
                  <td>
                    {linetype.pattern.length === 0
                      ? t('design_center.content.continuous')
                      : linetype.pattern.map(element => String(element)).join(', ')}
                  </td>
                  <td>{designCenterFlagText(linetype.complex, yes, no, unavailable)}</td>
                  <td>{insertButton(LINETYPE_KIND, linetype.name)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      <section className="design-center__content-section" data-testid="design-center-content-textstyles">
        <h4>
          {t('design_center.content.text_styles')}
          <span className="design-center__count">{content.counts.textStyles}</span>
        </h4>
        {content.textStyles.length === 0 ? (
          <p className="quick-view__empty">{t('design_center.content.empty.text_styles')}</p>
        ) : (
          <table className="design-center__grid">
            <thead>
              <tr>
                <th scope="col">{t('design_center.content.column.name')}</th>
                <th scope="col">{t('design_center.content.column.fonts')}</th>
                <th scope="col">{t('design_center.content.column.height')}</th>
                <th scope="col">{t('design_center.content.column.annotative')}</th>
                <th scope="col">{t('design_center.content.column.action')}</th>
              </tr>
            </thead>
            <tbody>
              {content.textStyles.map((style, index) => (
                <tr key={`${style.name}:${index}`}>
                  <th scope="row">{nameButton(STYLE_KIND, style.name)}</th>
                  <td>{style.fonts.length === 0 ? unavailable : style.fonts.join(', ')}</td>
                  <td>{style.height === null ? unavailable : String(style.height)}</td>
                  <td>{designCenterFlagText(style.annotative, yes, no, unavailable)}</td>
                  <td>{insertButton(STYLE_KIND, style.name)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      <section className="design-center__content-section" data-testid="design-center-content-dimstyles">
        <h4>
          {t('design_center.content.dim_styles')}
          <span className="design-center__count">{content.counts.dimStyles}</span>
        </h4>
        {content.dimStyles.length === 0 ? (
          <p className="quick-view__empty">{t('design_center.content.empty.dim_styles')}</p>
        ) : (
          <table className="design-center__grid">
            <thead>
              <tr>
                <th scope="col">{t('design_center.content.column.name')}</th>
                <th scope="col">{t('design_center.content.column.text_height')}</th>
                <th scope="col">{t('design_center.content.column.arrow_size')}</th>
                <th scope="col">{t('design_center.content.column.scale')}</th>
                <th scope="col">{t('design_center.content.column.text_style')}</th>
                <th scope="col">{t('design_center.content.column.action')}</th>
              </tr>
            </thead>
            <tbody>
              {content.dimStyles.map((style, index) => (
                <tr key={`${style.name}:${index}`}>
                  <th scope="row">{style.name}</th>
                  <td>{String(style.textHeight)}</td>
                  <td>{String(style.arrowSize)}</td>
                  <td>{String(style.scale)}</td>
                  <td>{style.textStyle}</td>
                  <td>
                    <Button
                      type="button"
                      size="xs"
                      data-action="insert"
                      data-unsupported="true"
                      disabled
                      title={t('design_center.insert.unsupported_category')}
                    >
                      {t('design_center.action.insert')}
                    </Button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
    </>
  );
}
