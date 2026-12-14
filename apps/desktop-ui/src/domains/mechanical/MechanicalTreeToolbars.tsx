// The FeatureManager tree's seven edit strips (feature edit/suppress/rollback,
// welded members, end caps, gussets, weld beads, end trims, weld symbols), split
// out of `MechanicalTree.tsx` so that file stays under the code-file ceiling.
//
// Each strip owns only its own inputs. Every button dispatches the one command
// builder from `weldment.ts`/`tree.ts` through the ordinary `cad_command` funnel;
// a `null` builder is reported as the strip's own invalid value and never sent.
// A refusal is the strip's error line, which the tree body renders above the
// list — so the error text is the tree's state, not this component's.
import React, { useState } from 'react';
import { useI18n } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import {
  featureEditCommand,
  featureRollbackCommand,
  featureRollforwardCommand,
  featureSuppressCommand,
} from '../mechanical/tree.ts';
import {
  endCapCommand,
  gussetCommand,
  structuralMemberCommand,
  structuralMemberProfileCommand,
  endTrimCommand,
  weldBeadCommand,
  weldSymbolCommand,
} from '../mechanical/weldment.ts';

export interface MechanicalTreeToolbarsProps {
  /** The strip's own invalid-value / host-refusal sentence (owned by the tree). */
  readonly onEditError: (text: string) => void;
  /** A write was admitted: the tree re-reads its projection. */
  readonly onChanged: () => void;
  /** The feature order field's value (owned by the tree so a row can prefill it). */
  readonly editOrder: string;
  /** The feature value field's value (owned by the tree so a row can prefill it). */
  readonly editValue: string;
  /** Edit the feature order field. */
  readonly onEditOrder: (value: string) => void;
  /** Edit the feature value field. */
  readonly onEditValue: (value: string) => void;
  /** The order input, so a row action can focus the loaded field. */
  readonly editOrderRef: React.RefObject<HTMLInputElement | null>;
}

export function MechanicalTreeToolbars({
  onEditError,
  onChanged,
  editOrder,
  editValue,
  onEditOrder,
  onEditValue,
  editOrderRef,
}: MechanicalTreeToolbarsProps) {
  const { t } = useI18n();
  const [memberSize, setMemberSize] = useState('5');
  const [memberProfile, setMemberProfile] = useState('');
  const [capThickness, setCapThickness] = useState('3');
  const [gussetHeight, setGussetHeight] = useState('40');
  const [gussetThickness, setGussetThickness] = useState('4');
  const [weldLeg, setWeldLeg] = useState('6');
  const [weldLength, setWeldLength] = useState('40');
  const [trimAngle, setTrimAngle] = useState('20');
  const [symbolKind, setSymbolKind] = useState('FILLET');
  const [symbolLength, setSymbolLength] = useState('40');
  const [symbolAngle, setSymbolAngle] = useState('45');
  const rebuild = async () => {
    onEditError('');
    const command = featureEditCommand(editOrder, editValue);
    if (command === null) {
      onEditError(t('mechanical.tree.edit_invalid'));
      return;
    }
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(command);
      }
      onChanged();
    } catch (reason: unknown) {
      onEditError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  return (
    <>
      <div className="sw-tree__edit">
        <input
          type="number"
          min={0}
          step={1}
          ref={editOrderRef}
          value={editOrder}
          title={t('mechanical.tree.edit_order')}
          aria-label={t('mechanical.tree.edit_order')}
          onChange={event => onEditOrder(event.currentTarget.value)}
        />
        <input
          type="number"
          step="any"
          value={editValue}
          placeholder={t('mechanical.tree.edit_value')}
          title={t('mechanical.tree.edit_value')}
          aria-label={t('mechanical.tree.edit_value')}
          onChange={event => onEditValue(event.currentTarget.value)}
        />
        <button type="button" onClick={() => void rebuild()}>
          {t('mechanical.tree.edit_apply')}
        </button>
        <button
          type="button"
          onClick={async () => {
            const command = featureSuppressCommand(editOrder, true);
            if (command === null) {
              onEditError(t('mechanical.tree.edit_invalid'));
              return;
            }
            onEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              onChanged();
            } catch (reason: unknown) {
              onEditError(reason instanceof Error ? reason.message : String(reason));
            }
          }}
        >
          {t('mechanical.tree.suppress')}
        </button>
        <button
          type="button"
          onClick={async () => {
            const command = featureSuppressCommand(editOrder, false);
            if (command === null) {
              onEditError(t('mechanical.tree.edit_invalid'));
              return;
            }
            onEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              onChanged();
            } catch (reason: unknown) {
              onEditError(reason instanceof Error ? reason.message : String(reason));
            }
          }}
        >
          {t('mechanical.tree.unsuppress')}
        </button>
        <button
          type="button"
          onClick={async () => {
            const command = featureRollbackCommand(editOrder);
            if (command === null) {
              onEditError(t('mechanical.tree.edit_invalid'));
              return;
            }
            onEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              onChanged();
            } catch (reason: unknown) {
              onEditError(reason instanceof Error ? reason.message : String(reason));
            }
          }}
        >
          {t('mechanical.tree.rollback')}
        </button>
        <button
          type="button"
          onClick={async () => {
            onEditError('');
            try {
              const answer = await invoke('cad_command', { command: featureRollforwardCommand() });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(featureRollforwardCommand());
              }
              onChanged();
            } catch (reason: unknown) {
              onEditError(reason instanceof Error ? reason.message : String(reason));
            }
          }}
        >
          {t('mechanical.tree.rollforward')}
        </button>
      </div>
      <div className="sw-tree__edit">
        <input
          type="number"
          min={1}
          max={200}
          step={1}
          value={memberSize}
          title={t('mechanical.weldment.size')}
          aria-label={t('mechanical.weldment.size')}
          onChange={event => setMemberSize(event.currentTarget.value)}
        />
        <input
          type="text"
          value={memberProfile}
          title={t('mechanical.weldment.profile')}
          aria-label={t('mechanical.weldment.profile')}
          placeholder={t('mechanical.weldment.profile')}
          onChange={event => setMemberProfile(event.currentTarget.value)}
        />
        <button
          type="button"
          onClick={async () => {
            const command =
              memberProfile.trim() === ''
                ? structuralMemberCommand(memberSize)
                : structuralMemberProfileCommand(memberProfile);
            if (command === null) {
              onEditError(t('mechanical.weldment.invalid'));
              return;
            }
            onEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              onChanged();
            } catch (reason: unknown) {
              onEditError(reason instanceof Error ? reason.message : String(reason));
            }
          }}
        >
          {t('mechanical.weldment.apply')}
        </button>
      </div>
      <div className="sw-tree__edit">
        <input
          type="number"
          min={0.5}
          max={50}
          step={0.5}
          value={capThickness}
          title={t('mechanical.weldment.cap_thickness')}
          aria-label={t('mechanical.weldment.cap_thickness')}
          onChange={event => setCapThickness(event.currentTarget.value)}
        />
        <button
          type="button"
          onClick={async () => {
            const command = endCapCommand(capThickness);
            if (command === null) {
              onEditError(t('mechanical.weldment.cap_invalid'));
              return;
            }
            onEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              onChanged();
            } catch (reason: unknown) {
              onEditError(reason instanceof Error ? reason.message : String(reason));
            }
          }}
        >
          {t('mechanical.weldment.cap_apply')}
        </button>
      </div>
      <div className="sw-tree__edit">
        <input
          type="number"
          min={1}
          max={500}
          step={1}
          value={gussetHeight}
          title={t('mechanical.weldment.gusset_height')}
          aria-label={t('mechanical.weldment.gusset_height')}
          onChange={event => setGussetHeight(event.currentTarget.value)}
        />
        <input
          type="number"
          min={0.5}
          max={50}
          step={0.5}
          value={gussetThickness}
          title={t('mechanical.weldment.gusset_thickness')}
          aria-label={t('mechanical.weldment.gusset_thickness')}
          onChange={event => setGussetThickness(event.currentTarget.value)}
        />
        <button
          type="button"
          onClick={async () => {
            const command = gussetCommand(gussetHeight, gussetThickness);
            if (command === null) {
              onEditError(t('mechanical.weldment.gusset_invalid'));
              return;
            }
            onEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              onChanged();
            } catch (reason: unknown) {
              onEditError(reason instanceof Error ? reason.message : String(reason));
            }
          }}
        >
          {t('mechanical.weldment.gusset_apply')}
        </button>
      </div>
      <div className="sw-tree__edit">
        <input
          type="number"
          min={1}
          max={50}
          step={1}
          value={weldLeg}
          title={t('mechanical.weldment.weld_leg')}
          aria-label={t('mechanical.weldment.weld_leg')}
          onChange={event => setWeldLeg(event.currentTarget.value)}
        />
        <input
          type="number"
          min={1}
          step={1}
          value={weldLength}
          title={t('mechanical.weldment.weld_length')}
          aria-label={t('mechanical.weldment.weld_length')}
          onChange={event => setWeldLength(event.currentTarget.value)}
        />
        <button
          type="button"
          onClick={async () => {
            const command = weldBeadCommand(weldLeg, weldLength);
            if (command === null) {
              onEditError(t('mechanical.weldment.weld_invalid'));
              return;
            }
            onEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              onChanged();
            } catch (reason: unknown) {
              onEditError(reason instanceof Error ? reason.message : String(reason));
            }
          }}
        >
          {t('mechanical.weldment.weld_apply')}
        </button>
      </div>
      <div className="sw-tree__edit">
        <input
          type="number"
          min={1}
          max={60}
          step={1}
          value={trimAngle}
          title={t('mechanical.weldment.trim_angle')}
          aria-label={t('mechanical.weldment.trim_angle')}
          onChange={event => setTrimAngle(event.currentTarget.value)}
        />
        <button
          type="button"
          onClick={async () => {
            const command = endTrimCommand(trimAngle);
            if (command === null) {
              onEditError(t('mechanical.weldment.trim_invalid'));
              return;
            }
            onEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              onChanged();
            } catch (reason: unknown) {
              onEditError(reason instanceof Error ? reason.message : String(reason));
            }
          }}
        >
          {t('mechanical.weldment.trim_apply')}
        </button>
      </div>
      <div className="sw-tree__edit">
        <input
          type="text"
          value={symbolKind}
          title={t('mechanical.weldment.symbol_kind')}
          aria-label={t('mechanical.weldment.symbol_kind')}
          onChange={event => setSymbolKind(event.currentTarget.value)}
        />
        <input
          type="number"
          min={1}
          step={1}
          value={symbolLength}
          title={t('mechanical.weldment.symbol_length')}
          aria-label={t('mechanical.weldment.symbol_length')}
          onChange={event => setSymbolLength(event.currentTarget.value)}
        />
        <input
          type="number"
          min={0}
          max={90}
          step={1}
          value={symbolAngle}
          title={t('mechanical.weldment.symbol_angle')}
          aria-label={t('mechanical.weldment.symbol_angle')}
          onChange={event => setSymbolAngle(event.currentTarget.value)}
        />
        <button
          type="button"
          onClick={async () => {
            const command = weldSymbolCommand(symbolKind, symbolLength, symbolAngle);
            if (command === null) {
              onEditError(t('mechanical.weldment.symbol_invalid'));
              return;
            }
            onEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              onChanged();
            } catch (reason: unknown) {
              onEditError(reason instanceof Error ? reason.message : String(reason));
            }
          }}
        >
          {t('mechanical.weldment.symbol_apply')}
        </button>
      </div>
    </>
  );
}
