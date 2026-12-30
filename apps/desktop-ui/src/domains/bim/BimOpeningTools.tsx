// The BIM opening-tools panel.
//
// The host owns every geometry check, pset write and document refusal:
// `OPENINGPROFILE` creates the non-rectangular profile wall opening,
// `OPENINGPROFILESLAB` the non-rectangular floor/roof opening and `OPENINGFREE`
// the freestanding opening. This panel only reads the typed fields, builds one
// command line per group through `./opening-tools-model.ts`, and dispatches it
// on the shell's one command funnel. It never writes geometry, never reads or
// writes a file and never reports success on its own; the host's command status
// and error channel own the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  OPENING_PROFILE_SHAPES,
  OPENING_SLAB_HOSTS,
  OPENING_SLAB_SHAPES,
  openingFreeCommand,
  openingFreeInputError,
  openingProfileCommand,
  openingProfileInputError,
  openingProfileSlabCommand,
  openingProfileSlabInputError,
} from './opening-tools-model.ts';
import './opening-tools.css';

interface OpeningNumberFieldProps {
  readonly label: string;
  readonly value: string;
  readonly onChange: (value: string) => void;
}

function OpeningNumberField(props: OpeningNumberFieldProps) {
  const { label, value, onChange } = props;
  return (
    <label className="bim-openingtools__field">
      <span>{label}</span>
      <input
        className="bim-schedule__input bim-openingtools__input"
        type="text"
        inputMode="decimal"
        value={value}
        aria-label={label}
        onChange={event => onChange(event.currentTarget.value)}
      />
    </label>
  );
}

export function BimOpeningToolsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [offset, setOffset] = useState('');
  const [profileWidth, setProfileWidth] = useState('');
  const [profileHeight, setProfileHeight] = useState('');
  const [sill, setSill] = useState('');
  const [profileShape, setProfileShape] = useState<string>(OPENING_PROFILE_SHAPES[0]);
  const [host, setHost] = useState<string>(OPENING_SLAB_HOSTS[0]);
  const [slabX, setSlabX] = useState('');
  const [slabY, setSlabY] = useState('');
  const [slabWidth, setSlabWidth] = useState('');
  const [slabDepth, setSlabDepth] = useState('');
  const [slabShape, setSlabShape] = useState<string>(OPENING_SLAB_SHAPES[0]);
  const [freeX, setFreeX] = useState('');
  const [freeY, setFreeY] = useState('');
  const [freeZ, setFreeZ] = useState('');
  const [freeWidth, setFreeWidth] = useState('');
  const [freeDepth, setFreeDepth] = useState('');
  const [freeHeight, setFreeHeight] = useState('');

  const profileInput = {
    offset,
    width: profileWidth,
    height: profileHeight,
    sill,
    shape: profileShape,
  };
  const slabInput = {
    host,
    x: slabX,
    y: slabY,
    width: slabWidth,
    depth: slabDepth,
    shape: slabShape,
  };
  const freeInput = {
    x: freeX,
    y: freeY,
    z: freeZ,
    width: freeWidth,
    depth: freeDepth,
    height: freeHeight,
  };
  const profileCommand = openingProfileCommand(profileInput);
  const slabCommand = openingProfileSlabCommand(slabInput);
  const freeCommand = openingFreeCommand(freeInput);
  const profileError = openingProfileInputError(profileInput);
  const slabError = openingProfileSlabInputError(slabInput);
  const freeError = openingFreeInputError(freeInput);

  return (
    <div className="bim-openingtools">
      <p className="concept-panel__hint">{t('bim.openingtools.hint')}</p>

      <section className="bim-openingtools__group" aria-label={t('bim.openingtools.profile')}>
        <h4 className="bim-openingtools__group-title">{t('bim.openingtools.profile')}</h4>
        <div className="bim-openingtools__fields">
          <OpeningNumberField label={t('bim.openingtools.offset')} value={offset} onChange={setOffset} />
          <OpeningNumberField label={t('bim.openingtools.width')} value={profileWidth} onChange={setProfileWidth} />
          <OpeningNumberField label={t('bim.openingtools.height')} value={profileHeight} onChange={setProfileHeight} />
          <OpeningNumberField label={t('bim.openingtools.sill')} value={sill} onChange={setSill} />
          <label className="bim-openingtools__field">
            <span>{t('bim.openingtools.shape')}</span>
            <select
              className="bim-schedule__select bim-openingtools__select"
              value={profileShape}
              aria-label={t('bim.openingtools.shape')}
              onChange={event => setProfileShape(event.currentTarget.value)}
            >
              {OPENING_PROFILE_SHAPES.map(shape => (
                <option key={shape} value={shape}>{shape}</option>
              ))}
            </select>
          </label>
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.openingtools.profile')} ${t('bim.openingtools.apply')}`}
            disabled={profileCommand === null}
            onClick={() => {
              if (profileCommand !== null) shell.runCommand(profileCommand);
            }}
          >
            {t('bim.openingtools.apply')}
          </button>
        </div>
        {profileError === null ? null : (
          <p className="concept-panel__hint bim-openingtools__error" role="alert">{t(profileError)}</p>
        )}
      </section>

      <section className="bim-openingtools__group" aria-label={t('bim.openingtools.slab')}>
        <h4 className="bim-openingtools__group-title">{t('bim.openingtools.slab')}</h4>
        <div className="bim-openingtools__fields">
          <label className="bim-openingtools__field">
            <span>{t('bim.openingtools.host')}</span>
            <select
              className="bim-schedule__select bim-openingtools__select"
              value={host}
              aria-label={t('bim.openingtools.host')}
              onChange={event => setHost(event.currentTarget.value)}
            >
              {OPENING_SLAB_HOSTS.map(slabHost => (
                <option key={slabHost} value={slabHost}>{slabHost}</option>
              ))}
            </select>
          </label>
          <OpeningNumberField label={t('bim.openingtools.x')} value={slabX} onChange={setSlabX} />
          <OpeningNumberField label={t('bim.openingtools.y')} value={slabY} onChange={setSlabY} />
          <OpeningNumberField label={t('bim.openingtools.width')} value={slabWidth} onChange={setSlabWidth} />
          <OpeningNumberField label={t('bim.openingtools.depth')} value={slabDepth} onChange={setSlabDepth} />
          <label className="bim-openingtools__field">
            <span>{t('bim.openingtools.shape')}</span>
            <select
              className="bim-schedule__select bim-openingtools__select"
              value={slabShape}
              aria-label={t('bim.openingtools.shape')}
              onChange={event => setSlabShape(event.currentTarget.value)}
            >
              {OPENING_SLAB_SHAPES.map(shape => (
                <option key={shape} value={shape}>{shape}</option>
              ))}
            </select>
          </label>
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.openingtools.slab')} ${t('bim.openingtools.apply')}`}
            disabled={slabCommand === null}
            onClick={() => {
              if (slabCommand !== null) shell.runCommand(slabCommand);
            }}
          >
            {t('bim.openingtools.apply')}
          </button>
        </div>
        {slabError === null ? null : (
          <p className="concept-panel__hint bim-openingtools__error" role="alert">{t(slabError)}</p>
        )}
      </section>

      <section className="bim-openingtools__group" aria-label={t('bim.openingtools.free')}>
        <h4 className="bim-openingtools__group-title">{t('bim.openingtools.free')}</h4>
        <div className="bim-openingtools__fields">
          <OpeningNumberField label={t('bim.openingtools.x')} value={freeX} onChange={setFreeX} />
          <OpeningNumberField label={t('bim.openingtools.y')} value={freeY} onChange={setFreeY} />
          <OpeningNumberField label={t('bim.openingtools.z')} value={freeZ} onChange={setFreeZ} />
          <OpeningNumberField label={t('bim.openingtools.width')} value={freeWidth} onChange={setFreeWidth} />
          <OpeningNumberField label={t('bim.openingtools.depth')} value={freeDepth} onChange={setFreeDepth} />
          <OpeningNumberField label={t('bim.openingtools.height')} value={freeHeight} onChange={setFreeHeight} />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.openingtools.free')} ${t('bim.openingtools.apply')}`}
            disabled={freeCommand === null}
            onClick={() => {
              if (freeCommand !== null) shell.runCommand(freeCommand);
            }}
          >
            {t('bim.openingtools.apply')}
          </button>
        </div>
        {freeError === null ? null : (
          <p className="concept-panel__hint bim-openingtools__error" role="alert">{t(freeError)}</p>
        )}
      </section>
    </div>
  );
}
