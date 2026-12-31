// Tool Properties dialog, read-only.
//
// The reference dialog shows a tool's `Image`, `Name`, `Description`, a
// `Command` group (flyout + macro) and a `General` group (`Color`, `Layer`,
// `Linetype`). This build has no tool model beyond the block definitions the
// palette lists, so the shell is honest about which rows are real:
//
//   * `Name` is the selected block tool's stored `cad_status.blocks` name — the
//     same string INSERT resolves;
//   * `Color` and `Linetype` are the session `currentProperties` an INSERT will use
//     (a block tool in this build carries no per-tool override, so "what the tool
//     will use" and "the current setting" are the same fact);
//   * `Image`, `Description` and `Layer` are reported as absent, not filled: this
//     build stores no tool image, no tool description and no per-tool layer, and
//     the shell never reads the layer table (the Layers palette owns that read);
//   * the `Command` group is not rendered at all — the tool's command is INSERT
//     and nothing on this surface can change it, so a disabled row would only
//     suggest a setting that does not exist.
//
// Every field is read-only here (`readOnly` input / plain text rows): this dialog
// reports the tool, it does not edit it.
import React, { useRef } from 'react';
import { Icon } from '../icons.tsx';
import { Button } from './primitives.tsx';
import { ToolPalettesDialogShell } from './ToolPalettesDialogShell.tsx';
import { useI18n, useShell } from '../context.ts';
import { currentColorLabel } from '../properties/current-properties.ts';
import { toolPropertiesModel } from '../tools/tool-palettes.ts';

export interface ToolPalettesToolPropertiesDialogProps {
  /** The block tool the palette has selected, or `null` when none is. */
  readonly toolName: string | null;
  readonly onClose: () => void;
}

export function ToolPalettesToolPropertiesDialog({
  toolName,
  onClose,
}: ToolPalettesToolPropertiesDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const closeRef = useRef<HTMLButtonElement | null>(null);
  const loading = shell.status?.loading === true;
  const hasDocument = Boolean(shell.status?.documentLabel) && !loading;
  const model = toolPropertiesModel(shell.status, toolName, hasDocument);
  const absent = t('toolpalettes.view.none');
  const pendingTitle = t('toolpalettes.tool_properties.pending');
  const nameText = model.name ?? t('toolpalettes.tool_properties.no_tool');
  const colorText = model.colorAci === null ? absent : currentColorLabel(t, model.colorAci);
  const linetypeText = model.linetype ?? absent;

  return (
    <ToolPalettesDialogShell
      title={t('toolpalettes.tool_properties.title')}
      icon="properties"
      testId="tool-palettes-tool-properties"
      initialFocus={closeRef}
      onClose={onClose}
      footer={
        <Button
          ref={closeRef}
          variant="solid"
          size="sm"
          title={t('toolpalettes.tool_properties.close_button')}
          onClick={onClose}
        >
          {t('toolpalettes.tool_properties.close_button')}
        </Button>
      }
    >
      <div className="tool-palettes-dialog__field">
        <span className="tool-palettes-dialog__label" title={t('toolpalettes.tool_properties.image')}>
          {t('toolpalettes.tool_properties.image')}
        </span>
        <div className="tool-palettes-dialog__image" title={pendingTitle} data-pending="true">
          <Icon name="copy" size={24} />
        </div>
      </div>

      <div
        className="tool-palettes-dialog__field"
        title={t('toolpalettes.tool_properties.read_only')}
      >
        <label
          className="tool-palettes-dialog__label"
          htmlFor="tool-palettes-tool-name"
          title={t('toolpalettes.tool_properties.name')}
        >
          {t('toolpalettes.tool_properties.name')}
        </label>
        <input
          id="tool-palettes-tool-name"
          className="tool-palettes-dialog__control"
          readOnly
          aria-readonly="true"
          title={nameText}
          value={nameText}
        />
      </div>

      <div className="tool-palettes-dialog__field">
        <label
          className="tool-palettes-dialog__label"
          htmlFor="tool-palettes-tool-description"
          title={t('toolpalettes.tool_properties.description')}
        >
          {t('toolpalettes.tool_properties.description')}
        </label>
        <input
          id="tool-palettes-tool-description"
          className="tool-palettes-dialog__control"
          readOnly
          aria-readonly="true"
          title={pendingTitle}
          data-pending="true"
          value={absent}
        />
      </div>

      <div className="tool-palettes-dialog__group" role="group" aria-label={t('toolpalettes.tool_properties.general')}>
        <p className="tool-palettes-dialog__group-title" title={t('toolpalettes.tool_properties.general')}>
          {t('toolpalettes.tool_properties.general')}
        </p>
        <div className="tool-palettes-dialog__prop">
          <span title={t('toolpalettes.tool_properties.color')}>
            {t('toolpalettes.tool_properties.color')}
          </span>
          <span title={colorText}>{colorText}</span>
        </div>
        <div className="tool-palettes-dialog__prop">
          <span title={t('toolpalettes.tool_properties.layer')}>
            {t('toolpalettes.tool_properties.layer')}
          </span>
          <span title={pendingTitle} data-pending="true">{absent}</span>
        </div>
        <div className="tool-palettes-dialog__prop">
          <span title={t('toolpalettes.tool_properties.linetype')}>
            {t('toolpalettes.tool_properties.linetype')}
          </span>
          <span title={linetypeText}>{linetypeText}</span>
        </div>
      </div>

      {model.hasDocument ? null : (
        <p className="tool-palettes-dialog__note" role="status">
          {t(loading ? 'field.loading' : 'toolpalettes.tool_properties.no_document')}
        </p>
      )}
    </ToolPalettesDialogShell>
  );
}
