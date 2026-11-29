// The FeatureManager design tree body.
//
// Split out of `DomainTray.tsx` so that file stays under the repository's
// 1000-line code gate. It reads the host's `cad_mechanical_tree` projection —
// never the drawing itself — and adds only presentation (root node, folders,
// icons, row selection through the shared `cad_select_entities` seam).
//
// A feature row is `applied` when the part really ran the operation and
// `schema_only` when only a parametric definition exists (no evaluator). The
// order/distance toolbar rebuilds one applied EXTRUDE through `FEATUREEDIT`; it
// never fabricates a feature or a value.
import React, { useEffect, useRef, useState } from 'react';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { mateKindKey } from '../assembly/mate-kind.ts';
import { invoke } from '../../host/invoke.ts';
import {
  bodyKindKey,
  featureEditCommand,
  featureOperationKey,
  featureRollbackCommand,
  featureRollforwardCommand,
  featureSuppressCommand,
  mechanicalStatusKey,
  readMechanicalTree,
} from '../mechanical/tree.ts';
import type { MechanicalRow, MechanicalTreeAnswer } from '../mechanical/tree.ts';
import {
  endCapCommand,
  gussetCommand,
  structuralMemberCommand,
  structuralMemberProfileCommand,
  endTrimCommand,
  weldBeadCommand,
  weldSymbolCommand,
} from '../mechanical/weldment.ts';

type TreeState =
  | { readonly phase: 'ready'; readonly tree: MechanicalTreeAnswer | null; readonly reason: '' }
  | { readonly phase: 'loading'; readonly tree: MechanicalTreeAnswer | null; readonly reason: '' }
  | { readonly phase: 'error'; readonly tree: MechanicalTreeAnswer | null; readonly reason: string };

function featureIcon(token: string): IconName {
  switch (token) {
    case 'extrude': return 'pushPull';
    case 'revolve': return 'rotate';
    case 'loft': return 'polyline';
    case 'sweep': return 'spline';
    case 'boolean_union':
    case 'boolean_subtract':
    case 'boolean_intersect': return 'dot';
    case 'fillet': return 'fillet';
    case 'shell': return 'offset';
    case 'hole': return 'circle';
    case 'pattern': return 'arrayrect';
    default: return 'view';
  }
}

function valueText(row: MechanicalRow): string {
  if (row.value !== null) return row.value.toFixed(2);
  return row.parameters > 0 ? String(row.parameters) : '';
}

export function MechanicalTreeBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [nonce, setNonce] = useState(0);
  const [editOrder, setEditOrder] = useState('0');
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
  const [editValue, setEditValue] = useState('');
  const [editError, setEditError] = useState('');
  const [selectError, setSelectError] = useState('');
  const [state, setState] = useState<TreeState>({ phase: 'ready', tree: null, reason: '' });
  const labelRef = useRef<string | null>(null);

  useEffect(() => {
    const sameDocument = labelRef.current === documentLabel;
    labelRef.current = documentLabel;
    if (documentLabel === null) {
      setState({ phase: 'ready', tree: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({
      phase: 'loading',
      tree: sameDocument ? previous.tree : null,
      reason: '',
    }));
    readMechanicalTree(invoke).then(tree => {
      if (live) setState({ phase: 'ready', tree, reason: '' });
    }).catch((reason: unknown) => {
      if (!live) return;
      setState(previous => ({
        phase: 'error',
        tree: previous.tree,
        reason: reason instanceof Error ? reason.message : String(reason),
      }));
    });
    return () => { live = false; };
  }, [documentLabel, entityCount, commandCount, nonce]);

  const rows = state.tree?.rows ?? [];
  const components = rows.filter(row => row.kind === 'component');
  const mates = rows.filter(row => row.kind === 'mate');
  const sketches = rows.filter(row => row.kind === 'sketch');
  const features = rows.filter(row => row.kind === 'feature');
  const weldments = rows.filter(row => row.kind === 'weldment');
  const cutlists = rows.filter(row => row.kind === 'cutlist');
  const bodies = rows.filter(row => row.kind === 'body');

  const selectRow = async (ids: readonly number[]) => {
    if (ids.length === 0) return;
    setSelectError('');
    try {
      const answer = await invoke('cad_select_entities', { entityIds: [...ids] });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(t('mechanical.tree.select_failed'));
      }
    } catch (reason: unknown) {
      setSelectError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  const rebuild = async () => {
    setEditError('');
    const command = featureEditCommand(editOrder, editValue);
    if (command === null) {
      setEditError(t('mechanical.tree.edit_invalid'));
      return;
    }
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(command);
      }
      setNonce(current => current + 1);
    } catch (reason: unknown) {
      setEditError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  return (
    <div className="mechanical-tree">
      <div className="sw-tree__toolbar">
        <button
          type="button"
          className="sw-tree__refresh"
          title={t('mechanical.tree.refresh')}
          aria-label={t('mechanical.tree.refresh')}
          onClick={() => setNonce(value => value + 1)}
        >
          <Icon name="refresh" size={13} />
        </button>
        <span className="sw-tree__count">
          {t('mechanical.tree.truncated', { shown: rows.length, total: state.tree?.total ?? rows.length })}
        </span>
      </div>
      <div className="sw-tree__edit">
        <input
          type="number"
          min={0}
          step={1}
          value={editOrder}
          title={t('mechanical.tree.edit_order')}
          aria-label={t('mechanical.tree.edit_order')}
          onChange={event => setEditOrder(event.currentTarget.value)}
        />
        <input
          type="number"
          step="any"
          value={editValue}
          placeholder={t('mechanical.tree.edit_value')}
          title={t('mechanical.tree.edit_value')}
          aria-label={t('mechanical.tree.edit_value')}
          onChange={event => setEditValue(event.currentTarget.value)}
        />
        <button type="button" onClick={() => void rebuild()}>
          {t('mechanical.tree.edit_apply')}
        </button>
        <button
          type="button"
          onClick={async () => {
            const command = featureSuppressCommand(editOrder, true);
            if (command === null) {
              setEditError(t('mechanical.tree.edit_invalid'));
              return;
            }
            setEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              setNonce(current => current + 1);
            } catch (reason: unknown) {
              setEditError(reason instanceof Error ? reason.message : String(reason));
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
              setEditError(t('mechanical.tree.edit_invalid'));
              return;
            }
            setEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              setNonce(current => current + 1);
            } catch (reason: unknown) {
              setEditError(reason instanceof Error ? reason.message : String(reason));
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
              setEditError(t('mechanical.tree.edit_invalid'));
              return;
            }
            setEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              setNonce(current => current + 1);
            } catch (reason: unknown) {
              setEditError(reason instanceof Error ? reason.message : String(reason));
            }
          }}
        >
          {t('mechanical.tree.rollback')}
        </button>
        <button
          type="button"
          onClick={async () => {
            setEditError('');
            try {
              const answer = await invoke('cad_command', { command: featureRollforwardCommand() });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(featureRollforwardCommand());
              }
              setNonce(current => current + 1);
            } catch (reason: unknown) {
              setEditError(reason instanceof Error ? reason.message : String(reason));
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
              setEditError(t('mechanical.weldment.invalid'));
              return;
            }
            setEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              setNonce(current => current + 1);
            } catch (reason: unknown) {
              setEditError(reason instanceof Error ? reason.message : String(reason));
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
              setEditError(t('mechanical.weldment.cap_invalid'));
              return;
            }
            setEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              setNonce(current => current + 1);
            } catch (reason: unknown) {
              setEditError(reason instanceof Error ? reason.message : String(reason));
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
              setEditError(t('mechanical.weldment.gusset_invalid'));
              return;
            }
            setEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              setNonce(current => current + 1);
            } catch (reason: unknown) {
              setEditError(reason instanceof Error ? reason.message : String(reason));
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
              setEditError(t('mechanical.weldment.weld_invalid'));
              return;
            }
            setEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              setNonce(current => current + 1);
            } catch (reason: unknown) {
              setEditError(reason instanceof Error ? reason.message : String(reason));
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
              setEditError(t('mechanical.weldment.trim_invalid'));
              return;
            }
            setEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              setNonce(current => current + 1);
            } catch (reason: unknown) {
              setEditError(reason instanceof Error ? reason.message : String(reason));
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
              setEditError(t('mechanical.weldment.symbol_invalid'));
              return;
            }
            setEditError('');
            try {
              const answer = await invoke('cad_command', { command });
              if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
                throw new Error(command);
              }
              setNonce(current => current + 1);
            } catch (reason: unknown) {
              setEditError(reason instanceof Error ? reason.message : String(reason));
            }
          }}
        >
          {t('mechanical.weldment.symbol_apply')}
        </button>
      </div>
      {state.phase === 'error' ? (
        <p className="concept-panel__hint" role="alert">
          {t('mechanical.tree.error', { reason: state.reason })}
        </p>
      ) : null}
      {editError !== '' ? <p className="concept-panel__hint" role="alert">{editError}</p> : null}
      {selectError !== '' ? <p className="concept-panel__hint" role="alert">{selectError}</p> : null}
      {documentLabel === null ? (
        <p className="concept-panel__hint">{t('mechanical.tree.empty')}</p>
      ) : (
        <ul className="sw-tree">
          <li className="sw-tree__folder sw-tree__root">
            <Icon name="app" size={13} />
            <span className="sw-tree__name">{documentLabel}</span>
          </li>
          {components.map(row => (
            <li
              key={`component:${row.id}`}
              className="sw-tree__row"
              role="button"
              tabIndex={0}
              onClick={() => void selectRow([row.id])}
              onKeyDown={event => {
                if (event.key === 'Enter' || event.key === ' ') {
                  event.preventDefault();
                  void selectRow([row.id]);
                }
              }}
            >
              <Icon name="copy" size={13} />
              <span className="sw-tree__name">
                {row.token === 'component' ? t('assembly.tree.component') : row.token}
              </span>
              <span className="sw-tree__meta">#{row.id}</span>
            </li>
          ))}
          {mates.length > 0 ? (
            <li className="sw-tree__folder">
              <Icon name="open" size={13} />
              <span className="sw-tree__name">{t('assembly.tree.mates')}</span>
              <span className="sw-tree__meta">{mates.length}</span>
            </li>
          ) : null}
          {mates.map(row => (
            <li
              key={`mate:${row.id}`}
              className="sw-tree__row"
              role="button"
              tabIndex={0}
              title={t('assembly.tree.mate_meta', { count: row.inputs })}
              onClick={() => void selectRow(row.members)}
              onKeyDown={event => {
                if (event.key === 'Enter' || event.key === ' ') {
                  event.preventDefault();
                  void selectRow(row.members);
                }
              }}
            >
              <Icon name="align" size={13} />
              <span className="sw-tree__name">
                {mateKindKey(row.token) ? t(mateKindKey(row.token) as string) : row.token}
              </span>
              <span className="sw-tree__meta">{row.inputs}</span>
            </li>
          ))}
          {sketches.map(row => (
            <li
              key={`sketch:${row.id}`}
              className="sw-tree__row"
              role="button"
              tabIndex={0}
              title={t('mechanical.tree.sketch_meta', { entities: row.inputs, relations: row.parameters })}
              onClick={() => void selectRow(row.members.length > 0 ? row.members : [row.id])}
              onKeyDown={event => {
                if (event.key === 'Enter' || event.key === ' ') {
                  event.preventDefault();
                  void selectRow(row.members.length > 0 ? row.members : [row.id]);
                }
              }}
            >
              <Icon name="polyline" size={13} />
              <span className="sw-tree__name">{t('mechanical.sketch.node')}</span>
              <span className="sw-tree__meta">{row.inputs}</span>
            </li>
          ))}
          {features.length > 0 ? (
            <li className="sw-tree__folder">
              <Icon name="open" size={13} />
              <span className="sw-tree__name">{t('mechanical.panel.feature_base')}</span>
              <span className="sw-tree__meta">{features.length}</span>
            </li>
          ) : null}
          {features.map(row => {
            const labelKey = featureOperationKey(row.token);
            const statusKey = mechanicalStatusKey(row.status);
            return (
              <li
                key={`feature:${row.id}:${row.order ?? 0}`}
                className={`sw-tree__row${row.status === 'suppressed' ? ' is-suppressed' : ''}${row.status === 'rolled_back' ? ' is-rolled-back' : ''}`}
                role="button"
                tabIndex={0}
                title={statusKey === null ? row.status : t(statusKey)}
                onClick={() => void selectRow([row.id])}
                onKeyDown={event => {
                  if (event.key === 'Enter' || event.key === ' ') {
                    event.preventDefault();
                    void selectRow([row.id]);
                  }
                }}
              >
                <Icon name={featureIcon(row.token)} size={13} />
                <span className="sw-tree__name">{labelKey === null ? row.token : t(labelKey)}</span>
                <span className="sw-tree__meta">
                  {valueText(row)}
                  {row.status === 'suppressed' ? ` · ${t('mechanical.status.suppressed')}` : ''}
                  {row.status === 'rolled_back' ? ` · ${t('mechanical.status.rolled_back')}` : ''}
                </span>
              </li>
            );
          })}
          {weldments.length > 0 ? (
            <li className="sw-tree__folder">
              <Icon name="offset" size={13} />
              <span className="sw-tree__name">{t('mechanical.weldment.folder')}</span>
              <span className="sw-tree__meta">{weldments.length}</span>
            </li>
          ) : null}
          {weldments.map(row => (
            <li
              key={`weldment:${row.token}:${row.id}`}
              className="sw-tree__row"
              role="button"
              tabIndex={0}
              title={t('mechanical.weldment.structural_member')}
              onClick={() => void selectRow([row.id])}
              onKeyDown={event => {
                if (event.key === 'Enter' || event.key === ' ') {
                  event.preventDefault();
                  void selectRow([row.id]);
                }
              }}
            >
              <Icon name="offset" size={13} />
              <span className="sw-tree__name">
                {row.token === 'end_cap'
                  ? t('mechanical.weldment.end_cap')
                  : row.token === 'gusset'
                    ? t('mechanical.weldment.gusset')
                    : row.token === 'weld_bead'
                      ? t('mechanical.weldment.weld_bead')
                      : row.token === 'end_trim'
                        ? t('mechanical.weldment.end_trim')
                        : row.token === 'weld_symbol'
                          ? t('mechanical.weldment.weld_symbol')
                          : t('mechanical.weldment.structural_member')}
              </span>
              <span className="sw-tree__meta">{valueText(row)}</span>
            </li>
          ))}
          {cutlists.length > 0 ? (
            <li className="sw-tree__folder">
              <Icon name="grid" size={13} />
              <span className="sw-tree__name">{t('mechanical.weldment.cutlist')}</span>
              <span className="sw-tree__meta">{cutlists.length}</span>
            </li>
          ) : null}
          {cutlists.map(row => (
            <li key={`cutlist:${row.id}`} className="sw-tree__row" title={row.token}>
              <Icon name="grid" size={13} />
              <span className="sw-tree__name">{row.token}</span>
              <span className="sw-tree__meta">
                {t('mechanical.weldment.cutlist_row', {
                  qty: String(row.inputs),
                  length: row.value === null ? '' : row.value.toFixed(2),
                })}
              </span>
            </li>
          ))}
          {bodies.length > 0 ? (
            <li className="sw-tree__folder">
              <Icon name="open" size={13} />
              <span className="sw-tree__name">{t('mechanical.panel.body_folder')}</span>
              <span className="sw-tree__meta">{bodies.length}</span>
            </li>
          ) : null}
          {bodies.map(row => {
            const kindKey = bodyKindKey(row.token);
            const statusKey = mechanicalStatusKey(row.status);
            return (
              <li
                key={`body:${row.id}`}
                className="sw-tree__row"
                role="button"
                tabIndex={0}
                title={statusKey === null ? row.status : t(statusKey)}
                onClick={() => void selectRow([row.id])}
                onKeyDown={event => {
                  if (event.key === 'Enter' || event.key === ' ') {
                    event.preventDefault();
                    void selectRow([row.id]);
                  }
                }}
              >
                <Icon name="view" size={13} />
                <span className="sw-tree__name">{kindKey === null ? row.token : t(kindKey)}</span>
                <span className="sw-tree__meta">#{row.id}</span>
              </li>
            );
          })}
        </ul>
      )}
      {state.phase === 'loading' ? (
        <p className="concept-panel__hint">{t('mechanical.tree.loading')}</p>
      ) : null}
      {state.phase === 'ready' && documentLabel !== null && rows.length === 0 ? (
        <p className="concept-panel__hint">{t('mechanical.tree.no_rows')}</p>
      ) : null}
    </div>
  );
}
