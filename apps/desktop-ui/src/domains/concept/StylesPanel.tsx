// The concept Styles tray panel.
//
// The Select tab draws the current style's preview and name, the "In Model"
// list with the two real display styles (WIREFRAME / SHADED) and dispatches the
// ordinary `VSCURRENT <token>` command. The Edit tab groups the real edge
// settings (EDGES / EDGECOLOR) and modeling settings (GUIDE STYLE COLOR|DASH);
// the other official Edit categories are disabled, never filled with invented
// values. Interface appearance is an extra group and switches the UI theme only.
// Every write stays on `shell.runCommand`, and no document value is fabricated.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { ThemeToggle } from '../../components/ThemeToggle.tsx';
import {
  DEFAULT_GUIDE_COLOR,
  DEFAULT_GUIDE_DASHED,
  STYLE_TOKENS,
  guideStyleColorCommand,
  guideStyleDashCommand,
  guideStyleHex,
  parseGuideStyleHex,
  styleCommand,
  styleLabelKey,
} from './styles.ts';
import type { StyleToken } from './styles.ts';
import {
  STYLE_EDIT_GROUPS,
  STYLE_IN_MODEL_COUNT,
  STYLE_PANEL_TABS,
  edgeColorCommand,
  stylePanelDescriptionKey,
  stylePanelTabLabelKey,
  stylePanelToken,
  stylePanelTileLabelKey,
  styleGalleryNavigation,
} from './styles-panel.ts';
import type { StyleEditGroupId } from './styles-panel.ts';
import './concept-styles.css';

const DEFAULT_EDGE_COLOR: readonly [number, number, number] = Object.freeze([255, 255, 255] as const);

/** The panel's own cube drawing: a CSS/SVG glyph, not a copied style image. */
function StylePreviewArt({ token }: { readonly token: StyleToken }) {
  const variant = token === 'WIREFRAME' ? 'wire' : 'shaded';
  return (
    <svg
      className={`concept-stylesPanel__art concept-stylesPanel__art--${variant}`}
      viewBox="0 0 64 56"
      focusable="false"
      aria-hidden="true"
    >
      <polygon
        className="concept-stylesPanel__face concept-stylesPanel__face--top"
        points="32,4 58,17 32,30 6,17"
      />
      <polygon
        className="concept-stylesPanel__face concept-stylesPanel__face--left"
        points="6,17 32,30 32,53 6,40"
      />
      <polygon
        className="concept-stylesPanel__face concept-stylesPanel__face--right"
        points="32,30 58,17 58,40 32,53"
      />
      <path
        className="concept-stylesPanel__edges"
        d="M6 17 L32 4 L58 17 L58 40 L32 53 L6 40 Z M6 17 L32 30 L58 17 M32 30 L32 53"
      />
    </svg>
  );
}

/** The Styles panel. */
export function StylesPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const [tab, setTab] = useState<'select' | 'edit'>('select');
  const [group, setGroup] = useState<StyleEditGroupId>('edges');

  const current = stylePanelToken(shell.status?.visualStyle ?? null);
  const hasDocument = shell.status?.documentLabel != null;
  const styleAvailable = shell.canCommand('VSCURRENT');
  const guideAvailable = shell.canCommand('GUIDE') && hasDocument;
  const edgesAvailable = shell.canCommand('EDGES');
  const edgeColorAvailable = shell.canCommand('EDGECOLOR');
  const bodyEdges = shell.status?.bodyEdges ?? true;
  const guideStyle = shell.status?.guideStyle ?? null;
  const guideColor = guideStyle?.color ?? DEFAULT_GUIDE_COLOR;
  const guideDashed = guideStyle?.dashed ?? DEFAULT_GUIDE_DASHED;
  const edgeColor = shell.status?.bodyEdgeColor ?? DEFAULT_EDGE_COLOR;
  const unavailable = t('concept.styles.panel.unavailable');
  const toggleLabel = (on: boolean) => t(on ? 'concept.styles.panel.on' : 'concept.styles.panel.off');

  // Arrow/Home/End move focus between the real style tiles following the grid
  // rows and columns. Enter/Space are left to the native button click so the
  // gallery never dispatches VSCURRENT twice or intercepts other controls.
  const tileKeyDown = (
    event: React.KeyboardEvent<HTMLButtonElement>,
    token: StyleToken,
  ) => {
    if (!styleAvailable) return;
    const navigation = styleGalleryNavigation(STYLE_TOKENS, token, event.key);
    if (!navigation.handled) return;
    event.preventDefault();
    event.stopPropagation();
    if (navigation.target === null) return;
    const next = event.currentTarget.parentElement?.querySelector<HTMLButtonElement>(
      `button[data-style-token="${navigation.target}"]`,
    );
    if (next != null && !next.disabled) next.focus();
  };

  return (
    <div className="concept-stylesPanel">
      <div className="concept-stylesPanel__top">
        <div
          className="concept-stylesPanel__preview"
          role="img"
          aria-label={t('concept.styles.panel.preview_label')}
        >
          {current !== null ? <StylePreviewArt token={current} /> : null}
        </div>
        <div className="concept-stylesPanel__summary">
          <p className="concept-stylesPanel__name">
            {current !== null ? t(styleLabelKey(current)) : t('concept.styles.panel.none')}
            {current !== null ? (
              <span className="concept-stylesPanel__current">{t('concept.styles.active')}</span>
            ) : null}
          </p>
          <p className="concept-stylesPanel__desc">
            {current !== null
              ? t(stylePanelDescriptionKey(current))
              : t('concept.styles.panel.none_hint')}
          </p>
        </div>
      </div>

      <div
        className="concept-stylesPanel__tabs"
        role="tablist"
        aria-label={t('concept.panel.styles')}
      >
        {STYLE_PANEL_TABS.map(option => (
          <button
            key={option}
            type="button"
            role="tab"
            aria-selected={tab === option}
            className="concept-stylesPanel__tab"
            onClick={() => setTab(option)}
          >
            {t(stylePanelTabLabelKey(option))}
          </button>
        ))}
      </div>

      {tab === 'select' ? (
        <div
          className="concept-stylesPanel__select"
          role="tabpanel"
          aria-label={t('concept.styles.panel.tab.select')}
        >
          <div className="concept-stylesPanel__collection">
            <span>{t('concept.styles.panel.in_model')}</span>
            <span
              className="concept-stylesPanel__collectionCount"
              aria-label={t('concept.styles.panel.style_count', { count: STYLE_IN_MODEL_COUNT })}
            >
              {STYLE_IN_MODEL_COUNT}
            </span>
          </div>
          {hasDocument ? null : (
            <p className="concept-stylesPanel__notice">{t('concept.styles.panel.no_document')}</p>
          )}
          <div
            className="concept-stylesPanel__grid"
            role="group"
            aria-label={t('concept.styles.panel.styles_label')}
          >
            {STYLE_TOKENS.map(token => {
              const selected = current === token;
              return (
                <button
                  key={token}
                  type="button"
                  className={[
                    'concept-stylesPanel__tile',
                    selected ? 'is-selected' : '',
                  ].filter(Boolean).join(' ')}
                  data-style-token={token}
                  aria-pressed={selected}
                  title={styleAvailable ? t(stylePanelTileLabelKey(token)) : unavailable}
                  disabled={!styleAvailable}
                  onClick={() => shell.runCommand(styleCommand(token))}
                  onKeyDown={event => tileKeyDown(event, token)}
                >
                  <span className="concept-stylesPanel__thumb" aria-hidden="true">
                    <StylePreviewArt token={token} />
                  </span>
                  <span className="concept-stylesPanel__tileLabel">
                    {t(stylePanelTileLabelKey(token))}
                  </span>
                </button>
              );
            })}
          </div>
          <p className="concept-stylesPanel__hint">{t('concept.styles.panel.keyboard_hint')}</p>
          <p className="concept-stylesPanel__hint">{t('concept.styles.hint')}</p>
          <p className="concept-stylesPanel__hint">{t('concept.styles.panel.session_hint')}</p>
        </div>
      ) : (
        <div
          className="concept-stylesPanel__edit"
          role="tabpanel"
          aria-label={t('concept.styles.panel.tab.edit')}
        >
          <div
            className="concept-stylesPanel__groups"
            role="group"
            aria-label={t('concept.styles.panel.groups_label')}
          >
            {STYLE_EDIT_GROUPS.map(entry => (
              <button
                key={entry.id}
                type="button"
                className="concept-stylesPanel__group"
                aria-pressed={group === entry.id}
                disabled={!entry.available}
                title={entry.available ? undefined : unavailable}
                onClick={() => {
                  if (entry.available) setGroup(entry.id);
                }}
              >
                {t(entry.labelKey)}
              </button>
            ))}
          </div>

          {group === 'edges' ? (
            <div className="concept-stylesPanel__section">
              <div className="concept-stylesPanel__row">
                <span className="concept-stylesPanel__rowLabel">{t('concept.styles.body_edges')}</span>
                <button
                  type="button"
                  className="concept-stylesPanel__switch"
                  role="switch"
                  aria-checked={bodyEdges}
                  disabled={!edgesAvailable}
                  title={edgesAvailable ? t('concept.styles.body_edges') : unavailable}
                  onClick={() => shell.runCommand('EDGES')}
                >
                  <span className="concept-stylesPanel__switchTrack" aria-hidden="true">
                    <span className="concept-stylesPanel__switchThumb" />
                  </span>
                  <span>{toggleLabel(bodyEdges)}</span>
                </button>
              </div>
              <p className="concept-stylesPanel__hint">{t('concept.styles.body_edges_hint')}</p>
              <div className="concept-stylesPanel__row">
                <label htmlFor="concept-edge-color" className="concept-stylesPanel__rowLabel">
                  {t('concept.styles.edge_color')}
                </label>
                <input
                  id="concept-edge-color"
                  type="color"
                  className="concept-stylesPanel__color"
                  value={guideStyleHex(edgeColor)}
                  disabled={!edgeColorAvailable || bodyEdges === false}
                  title={!edgeColorAvailable
                    ? unavailable
                    : bodyEdges === false
                      ? t('concept.styles.panel.edges_off')
                      : t('concept.styles.edge_color')}
                  aria-label={t('concept.styles.edge_color')}
                  onChange={event => {
                    const rgb = parseGuideStyleHex(event.currentTarget.value);
                    if (rgb !== null) shell.runCommand(edgeColorCommand(rgb));
                  }}
                />
              </div>
              <p className="concept-stylesPanel__hint">{t('concept.styles.edge_color_hint')}</p>
              <button
                type="button"
                className="concept-stylesPanel__action"
                disabled={!edgeColorAvailable}
                title={edgeColorAvailable ? undefined : unavailable}
                onClick={() => shell.runCommand('EDGECOLOR DEFAULT')}
              >
                {t('concept.styles.edge_color_default')}
              </button>
            </div>
          ) : null}

          {group === 'modeling' ? (
            <div className="concept-stylesPanel__section">
              <p className="concept-stylesPanel__sectionTitle">{t('concept.styles.guides')}</p>
              <div className="concept-stylesPanel__row">
                <label htmlFor="concept-guide-color" className="concept-stylesPanel__rowLabel">
                  {t('concept.styles.guide_color')}
                </label>
                <input
                  id="concept-guide-color"
                  type="color"
                  className="concept-stylesPanel__color"
                  value={guideStyleHex(guideColor)}
                  disabled={!guideAvailable}
                  title={guideAvailable ? undefined : unavailable}
                  aria-label={t('concept.styles.guide_color')}
                  onChange={event => {
                    const rgb = parseGuideStyleHex(event.currentTarget.value);
                    if (rgb !== null) shell.runCommand(guideStyleColorCommand(rgb));
                  }}
                />
              </div>
              <div className="concept-stylesPanel__row">
                <span className="concept-stylesPanel__rowLabel">{t('concept.styles.guide_dashed')}</span>
                <button
                  type="button"
                  className="concept-stylesPanel__switch"
                  role="switch"
                  aria-checked={guideDashed}
                  disabled={!guideAvailable}
                  title={guideAvailable ? t('concept.styles.guide_dashed') : unavailable}
                  onClick={() => shell.runCommand(guideStyleDashCommand(!guideDashed))}
                >
                  <span className="concept-stylesPanel__switchTrack" aria-hidden="true">
                    <span className="concept-stylesPanel__switchThumb" />
                  </span>
                  <span>{toggleLabel(guideDashed)}</span>
                </button>
              </div>
              <p className="concept-stylesPanel__hint">{t('concept.styles.guide_hint')}</p>
            </div>
          ) : null}

          <div className="concept-stylesPanel__section concept-stylesPanel__section--extra">
            <p className="concept-stylesPanel__sectionTitle">{t('concept.styles.theme')}</p>
            <div className="concept-stylesPanel__themeRow">
              <span className="concept-stylesPanel__hint">{t('concept.styles.panel.theme_hint')}</span>
              <ThemeToggle />
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
