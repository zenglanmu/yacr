// Mechanical FeatureManager design-tree options menu.
//
// The tree filter row carries one small options button. It hangs a single
// chrome-local preference off the tree: whether a selection change scrolls the
// selected row into view. The preference lives in `tree-options-store.ts` (one
// versioned localStorage key, no IPC, no document state); the design tree
// subscribes to the same snapshot to gate its reveal effect. The menu closes
// after a toggle, on an outside pointer press and on Escape.
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n } from '../../context.ts';
import {
  setTreeScrollSelectedIntoView,
  subscribeTreeOptions,
  treeOptionsSnapshot,
} from './tree-options-store.ts';
import './mechanical-tree-options.css';

export function TreeOptionsMenu() {
  const { t } = useI18n();
  const options = useSyncExternalStore(subscribeTreeOptions, treeOptionsSnapshot, treeOptionsSnapshot);
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!open) return undefined;
    const dismissOutside = (event: PointerEvent) => {
      const root = rootRef.current;
      if (root !== null && event.target instanceof Node && root.contains(event.target)) return;
      setOpen(false);
    };
    const dismissOnEscape = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      setOpen(false);
    };
    document.addEventListener('pointerdown', dismissOutside, true);
    document.addEventListener('keydown', dismissOnEscape, true);
    return () => {
      document.removeEventListener('pointerdown', dismissOutside, true);
      document.removeEventListener('keydown', dismissOnEscape, true);
    };
  }, [open]);

  const toggleScrollSelectedIntoView = () => {
    setTreeScrollSelectedIntoView(!options.scrollSelectedIntoView);
    setOpen(false);
  };

  return (
    <div className="sw-tree__options" ref={rootRef}>
      <button
        type="button"
        className="sw-tree__options-button"
        title={t('mechanical.tree.options')}
        aria-label={t('mechanical.tree.options')}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen(current => !current)}
      >
        <Icon name="settings" size={12} />
      </button>
      {open ? (
        <div
          className="sw-tree__options-menu"
          role="menu"
          aria-label={t('mechanical.tree.options')}
        >
          <button
            type="button"
            role="menuitemcheckbox"
            aria-checked={options.scrollSelectedIntoView}
            className={`sw-tree__options-item${options.scrollSelectedIntoView ? ' is-checked' : ''}`}
            data-tree-option="scroll-selected"
            onClick={toggleScrollSelectedIntoView}
          >
            <span className="sw-tree__options-check" aria-hidden="true">
              <Icon name="check" size={11} />
            </span>
            <span className="sw-tree__options-label">
              {t('mechanical.tree.option.scroll_selected')}
            </span>
          </button>
        </div>
      ) : null}
    </div>
  );
}
