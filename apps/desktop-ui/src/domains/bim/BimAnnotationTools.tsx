// The BIM annotation-tools panel.
//
// The host owns every geometry check, document refusal and annotation write:
// `ROOMSEPARATOR`, `AREABOUNDARY`, `PROPERTYLINE`, `KEYNOTE`,
// `KEYNOTELEADER`, `SPOTCOORDINATE`, `AREATAG`, `SPACETAG` and `ROOMTAG` create
// the static model-space annotations. This panel only reads the typed fields, builds one command
// line per group through `./annotation-tools-model.ts`, and dispatches it on
// the shell's one command funnel. It never writes geometry, never reads or
// writes a file and never reports success on its own; the host's command
// status and error channel own the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  areaBoundaryCommand,
  areaBoundaryInputError,
  areaTagCommand,
  areaTagInputError,
  keynoteCommand,
  keynoteInputError,
  keynoteLeaderCommand,
  keynoteLeaderInputError,
  propertyLineCommand,
  propertyLineInputError,
  roomSeparatorCommand,
  roomSeparatorInputError,
  roomTagCommand,
  roomTagInputError,
  spaceTagCommand,
  spaceTagInputError,
  spotCoordinateCommand,
  spotCoordinateInputError,
} from './annotation-tools-model.ts';
import './annotation-tools.css';

interface AnnotationFieldProps {
  readonly label: string;
  readonly value: string;
  readonly onChange: (value: string) => void;
  readonly inputMode?: 'decimal' | 'text';
  readonly wide?: boolean;
}

function AnnotationField(props: AnnotationFieldProps) {
  const { label, value, onChange, inputMode, wide } = props;
  return (
    <label
      className={
        wide
          ? 'bim-annotationtools__field bim-annotationtools__field--wide'
          : 'bim-annotationtools__field'
      }
    >
      <span>{label}</span>
      <input
        className="bim-schedule__input bim-annotationtools__input"
        type="text"
        inputMode={inputMode ?? 'decimal'}
        value={value}
        aria-label={label}
        onChange={event => onChange(event.currentTarget.value)}
      />
    </label>
  );
}

export function BimAnnotationToolsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [roomX1, setRoomX1] = useState('');
  const [roomY1, setRoomY1] = useState('');
  const [roomX2, setRoomX2] = useState('');
  const [roomY2, setRoomY2] = useState('');
  const [areaX1, setAreaX1] = useState('');
  const [areaY1, setAreaY1] = useState('');
  const [areaX2, setAreaX2] = useState('');
  const [areaY2, setAreaY2] = useState('');
  const [propertyX, setPropertyX] = useState('');
  const [propertyY, setPropertyY] = useState('');
  const [propertyWidth, setPropertyWidth] = useState('');
  const [propertyHeight, setPropertyHeight] = useState('');
  const [keynoteX, setKeynoteX] = useState('');
  const [keynoteY, setKeynoteY] = useState('');
  const [keynoteKey, setKeynoteKey] = useState('');
  const [leaderX, setLeaderX] = useState('');
  const [leaderY, setLeaderY] = useState('');
  const [leaderDx, setLeaderDx] = useState('');
  const [leaderDy, setLeaderDy] = useState('');
  const [leaderKey, setLeaderKey] = useState('');
  const [spotX, setSpotX] = useState('');
  const [spotY, setSpotY] = useState('');
  const [areaTagX, setAreaTagX] = useState('');
  const [areaTagY, setAreaTagY] = useState('');
  const [areaTagName, setAreaTagName] = useState('');
  const [spaceTagX, setSpaceTagX] = useState('');
  const [spaceTagY, setSpaceTagY] = useState('');
  const [spaceTagName, setSpaceTagName] = useState('');
  const [roomTagX, setRoomTagX] = useState('');
  const [roomTagY, setRoomTagY] = useState('');
  const [roomTagName, setRoomTagName] = useState('');

  const roomInput = { x1: roomX1, y1: roomY1, x2: roomX2, y2: roomY2 };
  const areaInput = { x1: areaX1, y1: areaY1, x2: areaX2, y2: areaY2 };
  const propertyInput = { x: propertyX, y: propertyY, width: propertyWidth, height: propertyHeight };
  const keynoteInput = { x: keynoteX, y: keynoteY, key: keynoteKey };
  const leaderInput = { x: leaderX, y: leaderY, dx: leaderDx, dy: leaderDy, key: leaderKey };
  const spotInput = { x: spotX, y: spotY };
  const areaTagLine = areaTagCommand(areaTagX, areaTagY, areaTagName);
  const spaceTagLine = spaceTagCommand(spaceTagX, spaceTagY, spaceTagName);
  const roomTagLine = roomTagCommand(roomTagX, roomTagY, roomTagName);
  const roomCommand = roomSeparatorCommand(roomInput);
  const areaCommand = areaBoundaryCommand(areaInput);
  const propertyCommand = propertyLineCommand(propertyInput);
  const noteCommand = keynoteCommand(keynoteInput);
  const leaderCommand = keynoteLeaderCommand(leaderInput);
  const spotCommand = spotCoordinateCommand(spotInput);
  const roomError = roomSeparatorInputError(roomInput);
  const areaError = areaBoundaryInputError(areaInput);
  const propertyError = propertyLineInputError(propertyInput);
  const noteError = keynoteInputError(keynoteInput);
  const leaderError = keynoteLeaderInputError(leaderInput);
  const spotError = spotCoordinateInputError(spotInput);
  const areaTagError = areaTagInputError(areaTagX, areaTagY, areaTagName);
  const spaceTagError = spaceTagInputError(spaceTagX, spaceTagY, spaceTagName);
  const roomTagError = roomTagInputError(roomTagX, roomTagY, roomTagName);

  return (
    <div className="bim-annotationtools">
      <h3 className="bim-annotationtools__title">{t('bim.annotationtools.title')}</h3>
      <p className="concept-panel__hint">{t('bim.annotationtools.hint')}</p>

      <section className="bim-annotationtools__group" aria-label={t('bim.annotationtools.roomseparator')}>
        <h4 className="bim-annotationtools__group-title">{t('bim.annotationtools.roomseparator')}</h4>
        <div className="bim-annotationtools__fields">
          <AnnotationField label={t('bim.annotationtools.x1')} value={roomX1} onChange={setRoomX1} />
          <AnnotationField label={t('bim.annotationtools.y1')} value={roomY1} onChange={setRoomY1} />
          <AnnotationField label={t('bim.annotationtools.x2')} value={roomX2} onChange={setRoomX2} />
          <AnnotationField label={t('bim.annotationtools.y2')} value={roomY2} onChange={setRoomY2} />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.annotationtools.roomseparator')} ${t('bim.annotationtools.apply')}`}
            disabled={roomCommand === null}
            onClick={() => {
              if (roomCommand !== null) shell.runCommand(roomCommand);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {roomError === null ? null : (
          <p className="concept-panel__hint bim-annotationtools__error" role="alert">{t(roomError)}</p>
        )}
      </section>

      <section className="bim-annotationtools__group" aria-label={t('bim.annotationtools.areaboundary')}>
        <h4 className="bim-annotationtools__group-title">{t('bim.annotationtools.areaboundary')}</h4>
        <div className="bim-annotationtools__fields">
          <AnnotationField label={t('bim.annotationtools.x1')} value={areaX1} onChange={setAreaX1} />
          <AnnotationField label={t('bim.annotationtools.y1')} value={areaY1} onChange={setAreaY1} />
          <AnnotationField label={t('bim.annotationtools.x2')} value={areaX2} onChange={setAreaX2} />
          <AnnotationField label={t('bim.annotationtools.y2')} value={areaY2} onChange={setAreaY2} />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.annotationtools.areaboundary')} ${t('bim.annotationtools.apply')}`}
            disabled={areaCommand === null}
            onClick={() => {
              if (areaCommand !== null) shell.runCommand(areaCommand);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {areaError === null ? null : (
          <p className="concept-panel__hint bim-annotationtools__error" role="alert">{t(areaError)}</p>
        )}
      </section>

      <section className="bim-annotationtools__group" aria-label={t('bim.annotationtools.propertyline')}>
        <h4 className="bim-annotationtools__group-title">{t('bim.annotationtools.propertyline')}</h4>
        <div className="bim-annotationtools__fields">
          <AnnotationField label={t('bim.annotationtools.x')} value={propertyX} onChange={setPropertyX} />
          <AnnotationField label={t('bim.annotationtools.y')} value={propertyY} onChange={setPropertyY} />
          <AnnotationField label={t('bim.annotationtools.width')} value={propertyWidth} onChange={setPropertyWidth} />
          <AnnotationField label={t('bim.annotationtools.height')} value={propertyHeight} onChange={setPropertyHeight} />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.annotationtools.propertyline')} ${t('bim.annotationtools.apply')}`}
            disabled={propertyCommand === null}
            onClick={() => {
              if (propertyCommand !== null) shell.runCommand(propertyCommand);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {propertyError === null ? null : (
          <p className="concept-panel__hint bim-annotationtools__error" role="alert">{t(propertyError)}</p>
        )}
      </section>

      <section className="bim-annotationtools__group" aria-label={t('bim.annotationtools.keynote')}>
        <h4 className="bim-annotationtools__group-title">{t('bim.annotationtools.keynote')}</h4>
        <div className="bim-annotationtools__fields">
          <AnnotationField label={t('bim.annotationtools.x')} value={keynoteX} onChange={setKeynoteX} />
          <AnnotationField label={t('bim.annotationtools.y')} value={keynoteY} onChange={setKeynoteY} />
          <AnnotationField
            label={t('bim.annotationtools.key')}
            value={keynoteKey}
            onChange={setKeynoteKey}
            inputMode="text"
          />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.annotationtools.keynote')} ${t('bim.annotationtools.apply')}`}
            disabled={noteCommand === null}
            onClick={() => {
              if (noteCommand !== null) shell.runCommand(noteCommand);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {noteError === null ? null : (
          <p className="concept-panel__hint bim-annotationtools__error" role="alert">{t(noteError)}</p>
        )}
      </section>

      <section className="bim-annotationtools__group bim-annotationtools__group--leader" aria-label={t('bim.item.keynote_leader')}>
        <h4 className="bim-annotationtools__group-title">{t('bim.item.keynote_leader')}</h4>
        <div className="bim-annotationtools__fields">
          <AnnotationField label={t('bim.annotationtools.x')} value={leaderX} onChange={setLeaderX} />
          <AnnotationField label={t('bim.annotationtools.y')} value={leaderY} onChange={setLeaderY} />
          <AnnotationField label={t('bim.annotationtools.dx')} value={leaderDx} onChange={setLeaderDx} />
          <AnnotationField label={t('bim.annotationtools.dy')} value={leaderDy} onChange={setLeaderDy} />
          <AnnotationField
            label={t('bim.annotationtools.key')}
            value={leaderKey}
            onChange={setLeaderKey}
            inputMode="text"
          />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.item.keynote_leader')} ${t('bim.annotationtools.apply')}`}
            disabled={leaderCommand === null}
            onClick={() => {
              if (leaderCommand !== null) shell.runCommand(leaderCommand);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {leaderError === null ? null : (
          <p className="concept-panel__hint bim-annotationtools__error" role="alert">{t(leaderError)}</p>
        )}
      </section>

      <section className="bim-annotationtools__group bim-annotationtools__group--spot" aria-label={t('bim.item.spot_coordinate')}>
        <h4 className="bim-annotationtools__group-title">{t('bim.item.spot_coordinate')}</h4>
        <div className="bim-annotationtools__fields">
          <AnnotationField label={t('bim.annotationtools.x')} value={spotX} onChange={setSpotX} />
          <AnnotationField label={t('bim.annotationtools.y')} value={spotY} onChange={setSpotY} />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.item.spot_coordinate')} ${t('bim.annotationtools.apply')}`}
            disabled={spotCommand === null}
            onClick={() => {
              if (spotCommand !== null) shell.runCommand(spotCommand);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {spotError === null ? null : (
          <p className="concept-panel__hint bim-annotationtools__error" role="alert">{t(spotError)}</p>
        )}
      </section>

      <section className="bim-annotationtools__group bim-annotationtools__group--areatag" aria-label={t('bim.item.area_tag')}>
        <h4 className="bim-annotationtools__group-title">{t('bim.item.area_tag')}</h4>
        <div className="bim-annotationtools__fields">
          <AnnotationField label={t('bim.annotationtools.x')} value={areaTagX} onChange={setAreaTagX} />
          <AnnotationField label={t('bim.annotationtools.y')} value={areaTagY} onChange={setAreaTagY} />
          <AnnotationField
            label={t('bim.annotationtools.name')}
            value={areaTagName}
            onChange={setAreaTagName}
            inputMode="text"
            wide
          />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.item.area_tag')} ${t('bim.annotationtools.apply')}`}
            disabled={areaTagLine === null}
            onClick={() => {
              if (areaTagLine !== null) shell.runCommand(areaTagLine);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {areaTagError === null ? null : (
          <p className="concept-panel__hint bim-annotationtools__error" role="alert">{t(areaTagError)}</p>
        )}
      </section>

      <section className="bim-annotationtools__group bim-annotationtools__group--spacetag" aria-label={t('bim.item.space_tag')}>
        <h4 className="bim-annotationtools__group-title">{t('bim.item.space_tag')}</h4>
        <div className="bim-annotationtools__fields">
          <AnnotationField label={t('bim.annotationtools.x')} value={spaceTagX} onChange={setSpaceTagX} />
          <AnnotationField label={t('bim.annotationtools.y')} value={spaceTagY} onChange={setSpaceTagY} />
          <AnnotationField
            label={t('bim.annotationtools.name')}
            value={spaceTagName}
            onChange={setSpaceTagName}
            inputMode="text"
            wide
          />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.item.space_tag')} ${t('bim.annotationtools.apply')}`}
            disabled={spaceTagLine === null}
            onClick={() => {
              if (spaceTagLine !== null) shell.runCommand(spaceTagLine);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {spaceTagError === null ? null : (
          <p className="concept-panel__hint bim-annotationtools__error" role="alert">{t(spaceTagError)}</p>
        )}
      </section>

      <section className="bim-annotationtools__group bim-annotationtools__group--roomtag" aria-label={t('bim.item.room_tag')}>
        <h4 className="bim-annotationtools__group-title">{t('bim.item.room_tag')}</h4>
        <div className="bim-annotationtools__fields">
          <AnnotationField label={t('bim.annotationtools.x')} value={roomTagX} onChange={setRoomTagX} />
          <AnnotationField label={t('bim.annotationtools.y')} value={roomTagY} onChange={setRoomTagY} />
          <AnnotationField
            label={t('bim.annotationtools.name')}
            value={roomTagName}
            onChange={setRoomTagName}
            inputMode="text"
            wide
          />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.item.room_tag')} ${t('bim.annotationtools.apply')}`}
            disabled={roomTagLine === null}
            onClick={() => {
              if (roomTagLine !== null) shell.runCommand(roomTagLine);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {roomTagError === null ? null : (
          <p className="concept-panel__hint bim-annotationtools__error" role="alert">{t(roomTagError)}</p>
        )}
      </section>
    </div>
  );
}
