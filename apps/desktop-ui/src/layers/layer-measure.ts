// Intrinsic width measurement for the Layer Properties Manager column actions
// (Column Label Shortcut Menu → Maximize All Columns / Maximize Column /
// Optimize all columns / Optimize column).
//
// Every number here comes from the live DOM: text is measured with the cell's
// own computed font (canvas `measureText`, falling back to a hidden span),
// icons/swatches are measured from their rendered boxes, and horizontal
// padding, borders and flex gaps are read from the computed styles. No width is
// hard-coded; `layer-columns.ts` clamps and applies the result. This is a local
// view only: no IPC, no host write, no persistence.
import type { LayerColumnKey, LayerColumnMeasurement, LayerColumnMeasurements } from './layer-columns.ts';

type TextMeasurer = (text: string, font: string) => number;

interface Measurer {
  readonly measure: TextMeasurer;
  dispose(): void;
}

function createTextMeasurer(doc: Document): Measurer {
  const canvas = doc.createElement('canvas');
  const context = typeof canvas.getContext === 'function' ? canvas.getContext('2d') : null;
  if (context) {
    return {
      measure: (text, font) => {
        context.font = font;
        return context.measureText(text).width;
      },
      dispose: () => {},
    };
  }
  // No 2D context (very old webview): measure with a hidden, unformatted span
  // that borrows the same font shorthand. Still real layout, never a guess.
  const span = doc.createElement('span');
  span.style.position = 'absolute';
  span.style.visibility = 'hidden';
  span.style.whiteSpace = 'pre';
  doc.body?.appendChild(span);
  return {
    measure: (text, font) => {
      span.style.font = font;
      span.textContent = text;
      return span.getBoundingClientRect().width;
    },
    dispose: () => { span.remove(); },
  };
}

function fontShorthand(style: CSSStyleDeclaration): string {
  const stylePart = style.fontStyle && style.fontStyle !== 'normal' ? `${style.fontStyle} ` : '';
  return `${stylePart}${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
}

function px(value: string): number {
  const parsed = parseFloat(value);
  return Number.isFinite(parsed) ? parsed : 0;
}

function horizontalPadding(style: CSSStyleDeclaration): number {
  return px(style.paddingLeft) + px(style.paddingRight) + px(style.borderLeftWidth) + px(style.borderRightWidth);
}

function flexGap(style: CSSStyleDeclaration, element: Element): number {
  if (!style.display.includes('flex')) return 0;
  if (element.children.length < 2) return 0;
  if (style.columnGap && style.columnGap !== 'normal') return px(style.columnGap);
  return px(style.gap);
}

/** The rendered horizontal size of an icon/swatch box (0 when it has no layout). */
function boxWidth(element: Element): number {
  const rect = element.getBoundingClientRect();
  return rect.width > 0 ? rect.width : 0;
}

function contentWidth(cell: HTMLElement, measureText: TextMeasurer): number {
  const view = cell.ownerDocument.defaultView;
  const styleOf = (element: Element): CSSStyleDeclaration | null =>
    view ? view.getComputedStyle(element) : null;

  const walk = (node: Node): number => {
    if (node.nodeType === 3) {
      const text = (node.textContent ?? '').trim();
      if (!text) return 0;
      const parent = node.parentElement;
      const style = parent ? styleOf(parent) : null;
      if (!style || style.display === 'none' || style.visibility === 'hidden') return 0;
      return measureText(text, fontShorthand(style));
    }
    if (node.nodeType !== 1) return 0;
    const element = node as HTMLElement;
    const tag = element.tagName.toLowerCase();
    if (tag === 'script' || tag === 'style') return 0;
    const style = styleOf(element);
    if (!style || style.display === 'none' || style.visibility === 'hidden') return 0;
    // The column resizer is an absolutely positioned handle on the header's
    // right edge; it takes no track width and must not inflate the fit.
    if (style.position === 'absolute' || style.position === 'fixed') return 0;
    if (tag === 'svg') return boxWidth(element);
    let width = 0;
    if (tag === 'input') {
      const value = (element as HTMLInputElement).value ?? '';
      width += measureText(value, fontShorthand(style));
    } else if (element.classList.contains('color-field__trigger')) {
      width += boxWidth(element);
    } else {
      for (const child of Array.from(element.childNodes)) width += walk(child);
    }
    width += horizontalPadding(style);
    width += flexGap(style, element);
    return width;
  };

  return walk(cell);
}

/**
 * Measure the rendered header and widest row content (px) for each asked column
 * under `root` (the palette body that owns both the sticky band and the list).
 * Columns that are not rendered produce no entry.
 */
export function measureLayerColumns(
  root: HTMLElement,
  keys: readonly LayerColumnKey[],
): LayerColumnMeasurements {
  const measurer = createTextMeasurer(root.ownerDocument);
  try {
    const header = root.querySelector<HTMLElement>('.layers__columns');
    const list = root.querySelector<HTMLElement>('.layers__list');
    const result: Partial<Record<LayerColumnKey, LayerColumnMeasurement>> = {};
    for (const key of keys) {
      const headerCell = header?.querySelector<HTMLElement>(`[data-column="${key}"]`) ?? null;
      const headerWidth = headerCell ? contentWidth(headerCell, measurer.measure) : 0;
      let widest = 0;
      if (list) {
        for (const cell of Array.from(list.querySelectorAll<HTMLElement>(`[data-column="${key}"]`))) {
          widest = Math.max(widest, contentWidth(cell, measurer.measure));
        }
      }
      if (!headerCell && widest === 0) continue;
      result[key] = Object.freeze({
        header: Math.ceil(headerWidth),
        content: Math.ceil(widest),
      });
    }
    return result;
  } finally {
    measurer.dispose();
  }
}
