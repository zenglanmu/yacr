// Sheet Set inspector (bare `SHEETSET`).
//
// A read-only dialog over the host's `cad_sheet_set` read: type a `.dst` path,
// choose Inspect, and the host reads the file (native filesystem bridge) and
// parses it with acadrust's `sheet_set` codec. The dialog shows the real stored
// metadata (name, description, file revision, project fields, custom
// properties with their flags), the subset/sheet tree in file order, each
// sheet's layout reference and the stored sheet views.
//
// What this dialog never does: create/edit/write the DST, open a referenced
// drawing or template, create sheets, or publish anything. It has no
// Open/Save/Edit/Publish button by design; the read-only notice is always
// visible, and a host refusal is shown verbatim.
import React, { useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import type { Translator } from '../i18n.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import { invoke } from '../host/invoke.ts';
import {
  countSheetSetNodes,
  readSheetSet,
  sheetSetPathErrorKey,
  sheetSetPropertyScopeKeys,
} from '../cad/sheet-set.ts';
import type {
  SheetSetAnswer,
  SheetSetCustomPropertyRow,
  SheetSetFileReferenceRow,
  SheetSetNodeRow,
  SheetSetReferenceRow,
  SheetSetSheetRow,
  SheetSetSubsetRow,
} from '../cad/sheet-set.ts';
import './SheetSetInspector.css';

export interface SheetSetInspectorDialogProps {
  readonly onClose: () => void;
}

type InspectPhase = 'idle' | 'loading' | 'ready' | 'error';

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

function textOrAbsent(t: Translator, value: string | null): string {
  if (value === null) return t('sheet_set.value.not_stored');
  return value.length > 0 ? value : t('sheet_set.value.empty');
}

function CustomProperties({ properties }: { readonly properties: readonly SheetSetCustomPropertyRow[] }) {
  const { t } = useI18n();
  if (properties.length === 0) {
    return <p className="sheet-set__muted">{t('sheet_set.custom_properties.none')}</p>;
  }
  return (
    <>
      <table className="sheet-set__props">
        <thead>
          <tr>
            <th scope="col">{t('sheet_set.custom_properties.name')}</th>
            <th scope="col">{t('sheet_set.custom_properties.value')}</th>
          </tr>
        </thead>
        <tbody>
          {properties.map(property => (
            <tr key={`${property.name}-${property.flags}`}>
              <th scope="row">{property.name}</th>
              <td>{textOrAbsent(t, property.value)}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <details className="sheet-set__details">
        <summary>{t('sheet_set.custom_properties.details')}</summary>
        <ul className="sheet-set__list">
          {properties.map(property => {
            const scopes = sheetSetPropertyScopeKeys(property);
            return (
              <li key={`${property.name}-${property.flags}`}>
                <span>{property.name}</span>
                {': '}
                <span>{t('sheet_set.custom_properties.flags')} {String(property.flags)}</span>
                {' · '}
                <span>
                  {t('sheet_set.custom_properties.scope')}
                  {': '}
                  {scopes.length === 0
                    ? t('sheet_set.scope.none')
                    : scopes.map(key => t(key)).join(' / ')}
                </span>
              </li>
            );
          })}
        </ul>
      </details>
    </>
  );
}

function ReferenceFields({ reference }: { readonly reference: SheetSetReferenceRow | null }) {
  const { t } = useI18n();
  if (reference === null) {
    return <p className="sheet-set__muted">{t('sheet_set.value.not_stored')}</p>;
  }
  return (
    <dl className="sheet-set__facts sheet-set__facts--nested">
      <dt>{t('sheet_set.reference.file_name')}</dt>
      <dd>{textOrAbsent(t, reference.fileName)}</dd>
      <dt>{t('sheet_set.reference.relative_file_name')}</dt>
      <dd>{textOrAbsent(t, reference.relativeFileName)}</dd>
      <dt>{t('sheet_set.reference.name')}</dt>
      <dd>{textOrAbsent(t, reference.name)}</dd>
      <dt>{t('sheet_set.reference.handle')}</dt>
      <dd>{textOrAbsent(t, reference.handle)}</dd>
    </dl>
  );
}

function FileReferenceFields({ reference }: { readonly reference: SheetSetFileReferenceRow | null }) {
  const { t } = useI18n();
  if (reference === null) {
    return <p className="sheet-set__muted">{t('sheet_set.value.not_stored')}</p>;
  }
  return (
    <dl className="sheet-set__facts sheet-set__facts--nested">
      <dt>{t('sheet_set.reference.file_name')}</dt>
      <dd>{textOrAbsent(t, reference.fileName)}</dd>
      <dt>{t('sheet_set.reference.relative_file_name')}</dt>
      <dd>{textOrAbsent(t, reference.relativeFileName)}</dd>
    </dl>
  );
}

function SheetSetTree({ nodes }: { readonly nodes: readonly SheetSetNodeRow[] }) {
  const { t } = useI18n();
  if (nodes.length === 0) {
    return <p className="sheet-set__muted">{t('sheet_set.tree.empty')}</p>;
  }
  return (
    <ul className="sheet-set__tree">
      {nodes.map((node, index) => node.kind === 'subset' ? (
        <SheetSetSubsetItem key={`subset-${node.id ?? index}`} node={node} />
      ) : (
        <SheetSetSheetItem key={`sheet-${node.id ?? index}`} node={node} />
      ))}
    </ul>
  );
}

function SheetSetSubsetItem({ node }: { readonly node: SheetSetSubsetRow }) {
  const { t } = useI18n();
  return (
    <li className="sheet-set__tree-node" data-testid="sheet-set-subset">
      <div className="sheet-set__node-head">
        <span className="sheet-set__badge">{t('sheet_set.tree.subset')}</span>
        <strong>{textOrAbsent(t, node.name)}</strong>
      </div>
      <dl className="sheet-set__facts">
        <dt>{t('sheet_set.summary.description')}</dt>
        <dd>{textOrAbsent(t, node.description)}</dd>
        <dt>{t('sheet_set.subset.prompt_for_dwt')}</dt>
        <dd>{textOrAbsent(t, node.promptForDwt)}</dd>
      </dl>
      <p className="sheet-set__subhead">{t('sheet_set.subset.def_dwt_layout')}</p>
      <ReferenceFields reference={node.defDwtLayout} />
      <p className="sheet-set__subhead">{t('sheet_set.subset.new_sheet_location')}</p>
      <FileReferenceFields reference={node.newSheetLocation} />
      {node.customProperties.length > 0 ? (
        <>
          <p className="sheet-set__subhead">{t('sheet_set.custom_properties.heading')}</p>
          <CustomProperties properties={node.customProperties} />
        </>
      ) : null}
      {node.children.length > 0 ? <SheetSetTree nodes={node.children} /> : null}
    </li>
  );
}

function SheetSetSheetItem({ node }: { readonly node: SheetSetSheetRow }) {
  const { t } = useI18n();
  return (
    <li className="sheet-set__tree-node" data-testid="sheet-set-sheet">
      <div className="sheet-set__node-head">
        <span className="sheet-set__badge">{t('sheet_set.tree.sheet')}</span>
        <strong>{textOrAbsent(t, node.numberAndTitle)}</strong>
      </div>
      <dl className="sheet-set__facts">
        <dt>{t('sheet_set.sheet.number')}</dt>
        <dd>{textOrAbsent(t, node.number)}</dd>
        <dt>{t('sheet_set.sheet.title')}</dt>
        <dd>{textOrAbsent(t, node.title)}</dd>
        <dt>{t('sheet_set.sheet.description')}</dt>
        <dd>{textOrAbsent(t, node.description)}</dd>
        <dt>{t('sheet_set.sheet.revision_number')}</dt>
        <dd>{textOrAbsent(t, node.revisionNumber)}</dd>
        <dt>{t('sheet_set.sheet.revision_date')}</dt>
        <dd>{textOrAbsent(t, node.revisionDate)}</dd>
        <dt>{t('sheet_set.sheet.issue_purpose')}</dt>
        <dd>{textOrAbsent(t, node.issuePurpose)}</dd>
        <dt>{t('sheet_set.sheet.category')}</dt>
        <dd>{textOrAbsent(t, node.category)}</dd>
      </dl>
      <p className="sheet-set__subhead">{t('sheet_set.sheet.layout')}</p>
      <ReferenceFields reference={node.layout} />
      <p className="sheet-set__subhead">{t('sheet_set.custom_properties.heading')}</p>
      <CustomProperties properties={node.customProperties} />
      {node.sheetViews.length > 0 ? (
        <>
          <p className="sheet-set__subhead">{t('sheet_set.sheet.sheet_views')}</p>
          {node.sheetViews.map((view, index) => (
            <div className="sheet-set__view" key={`view-${index}`}>
              <dl className="sheet-set__facts">
                <dt>{t('sheet_set.view.number_and_title')}</dt>
                <dd>{textOrAbsent(t, view.numberAndTitle)}</dd>
                <dt>{t('sheet_set.view.title')}</dt>
                <dd>{textOrAbsent(t, view.title)}</dd>
                <dt>{t('sheet_set.view.category_id')}</dt>
                <dd>{textOrAbsent(t, view.categoryId)}</dd>
              </dl>
              <p className="sheet-set__subhead">{t('sheet_set.view.named_view')}</p>
              <ReferenceFields reference={view.namedView} />
            </div>
          ))}
        </>
      ) : null}
    </li>
  );
}

export function SheetSetInspectorDialog({ onClose }: SheetSetInspectorDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const pathRef = useRef<HTMLInputElement | null>(null);
  const requestRef = useRef(0);
  const [path, setPath] = useState('');
  const [phase, setPhase] = useState<InspectPhase>('idle');
  const [answer, setAnswer] = useState<SheetSetAnswer | null>(null);
  const [reason, setReason] = useState('');
  const [inputError, setInputError] = useState<string | null>(null);

  useConfirmDialogFocus({ dialog: dialogRef, initial: pathRef }, onClose);

  async function inspect(): Promise<void> {
    if (phase === 'loading') return;
    const trimmed = path.trim();
    const key = sheetSetPathErrorKey(trimmed);
    if (key !== null) {
      setInputError(t(key));
      return;
    }
    setInputError(null);
    const requestId = requestRef.current + 1;
    requestRef.current = requestId;
    setPhase('loading');
    setReason('');
    try {
      const next = await readSheetSet(invoke, trimmed);
      if (requestRef.current !== requestId) return;
      setAnswer(next);
      setPhase('ready');
      setReason('');
    } catch (error) {
      if (requestRef.current !== requestId) return;
      setReason(reasonText(error));
      setPhase('error');
    }
  }

  const counts = answer === null
    ? { subsets: 0, sheets: 0 }
    : countSheetSetNodes(answer.nodes);

  return createPortal(
    <div
      className="sheet-set__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        className="sheet-set"
        role="dialog"
        aria-modal="true"
        aria-labelledby="sheet-set-heading"
        data-testid="sheet-set-inspector"
        tabIndex={-1}
      >
        <header className="sheet-set__head">
          <h2 id="sheet-set-heading">{t('sheet_set.title')}</h2>
          <IconButton icon="close" size="xs" label={t('sheet_set.close')} onClick={onClose} />
        </header>

        <div className="sheet-set__body">
          <p className="sheet-set__notice" role="note">
            {t('sheet_set.read_only_note')}
          </p>

          <form
            className="sheet-set__path"
            onSubmit={event => { event.preventDefault(); void inspect(); }}
          >
            <label htmlFor="sheet-set-path">{t('sheet_set.path_label')}</label>
            <input
              id="sheet-set-path"
              ref={pathRef}
              type="text"
              value={path}
              placeholder={t('sheet_set.path_placeholder')}
              spellCheck={false}
              autoComplete="off"
              onChange={event => { setPath(event.target.value); setInputError(null); }}
            />
            <Button type="submit" size="xs" disabled={phase === 'loading'}>
              {t('sheet_set.inspect')}
            </Button>
          </form>

          {inputError !== null ? (
            <p className="sheet-set__error" role="alert">{inputError}</p>
          ) : null}

          {phase === 'loading' ? (
            <p className="sheet-set__status" role="status">{t('sheet_set.loading')}</p>
          ) : null}

          {phase === 'idle' ? (
            <p className="sheet-set__status" role="note">{t('sheet_set.idle')}</p>
          ) : null}

          {phase === 'error' ? (
            <div className="sheet-set__error" role="alert" data-testid="sheet-set-error">
              <p>{t('sheet_set.error.failed')}</p>
              <pre className="sheet-set__reason">{reason}</pre>
            </div>
          ) : null}

          {phase === 'ready' && answer !== null ? (
            <div className="sheet-set__result" data-testid="sheet-set-result">
              <dl className="sheet-set__facts">
                <dt>{t('sheet_set.summary.file')}</dt>
                <dd>{answer.fileName}</dd>
                <dt>{t('sheet_set.summary.path')}</dt>
                <dd>{answer.path}</dd>
                <dt>{t('sheet_set.summary.name')}</dt>
                <dd>{textOrAbsent(t, answer.name)}</dd>
                <dt>{t('sheet_set.summary.description')}</dt>
                <dd>{textOrAbsent(t, answer.description)}</dd>
                <dt>{t('sheet_set.summary.file_revision')}</dt>
                <dd>
                  {answer.fileRevision === null
                    ? t('sheet_set.value.not_stored')
                    : String(answer.fileRevision)}
                </dd>
                <dt>{t('sheet_set.summary.nodes')}</dt>
                <dd>
                  {t('sheet_set.summary.nodes_count', {
                    subsets: counts.subsets,
                    sheets: counts.sheets,
                  })}
                </dd>
              </dl>

              <section className="sheet-set__section">
                <h3>{t('sheet_set.project.heading')}</h3>
                <dl className="sheet-set__facts">
                  <dt>{t('sheet_set.project.name')}</dt>
                  <dd>{textOrAbsent(t, answer.project.name)}</dd>
                  <dt>{t('sheet_set.project.number')}</dt>
                  <dd>{textOrAbsent(t, answer.project.number)}</dd>
                  <dt>{t('sheet_set.project.phase')}</dt>
                  <dd>{textOrAbsent(t, answer.project.phase)}</dd>
                  <dt>{t('sheet_set.project.milestone')}</dt>
                  <dd>{textOrAbsent(t, answer.project.milestone)}</dd>
                </dl>
              </section>

              <section className="sheet-set__section">
                <h3>{t('sheet_set.custom_properties.heading')}</h3>
                <CustomProperties properties={answer.customProperties} />
              </section>

              <section className="sheet-set__section">
                <h3>{t('sheet_set.publish_options.heading')}</h3>
                {answer.publishOptions.length === 0 ? (
                  <p className="sheet-set__muted">{t('sheet_set.publish_options.none')}</p>
                ) : (
                  <ul className="sheet-set__list">
                    {answer.publishOptions.map((row, index) => (
                      <li key={`${index}-${row.name}`}>
                        <span>{row.name}</span> = <span>{textOrAbsent(t, row.value)}</span>
                      </li>
                    ))}
                  </ul>
                )}
              </section>

              <section className="sheet-set__section">
                <h3>{t('sheet_set.view_categories.heading')}</h3>
                {answer.viewCategories.length === 0 ? (
                  <p className="sheet-set__muted">{t('sheet_set.view_categories.none')}</p>
                ) : (
                  <ul className="sheet-set__list">
                    {answer.viewCategories.map((name, index) => (
                      <li key={`${index}-${name}`}>{name}</li>
                    ))}
                  </ul>
                )}
              </section>

              <section className="sheet-set__section">
                <h3>{t('sheet_set.tree.heading')}</h3>
                <SheetSetTree nodes={answer.nodes} />
              </section>

              <section className="sheet-set__section">
                <h3>{t('sheet_set.summary.warnings')}</h3>
                {answer.warnings.length === 0 ? (
                  <p className="sheet-set__muted">{t('sheet_set.summary.no_warnings')}</p>
                ) : (
                  <ul className="sheet-set__warnings">
                    {answer.warnings.map((note, index) => (
                      <li key={`${index}-${note}`}>{note}</li>
                    ))}
                  </ul>
                )}
              </section>
            </div>
          ) : null}
        </div>

        <footer className="sheet-set__footer">
          <Button size="xs" onClick={onClose}>{t('sheet_set.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
