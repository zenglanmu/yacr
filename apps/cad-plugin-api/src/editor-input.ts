// The EditorInput surface: user prompts and picking.
//
// Every member is `Promise`-returning and capability-gated before the host is
// asked, and no member ever invents an answer.
//
// # Two lanes, one namespace
//
// * The **prompts** (`getPoint`, `getEntity`, `getSelection`, `getString`,
//   `getDouble`, `getInteger`, `getKeyword`) and the immediate `selectAll` read
//   use the **mutating** lane (`wire.submit`): a prompt completes only when the
//   user answers it, so the answer arrives on a later poll, not in one synchronous
//   reply. `PromptStatus.None` is only ever the host's own "Enter with no default"
//   — never this client's guess at a cancelled prompt.
// * `currentSelection()` is a reflected read on the synchronous lane: the
//   selection the user has right now (not a prompt).
// * `writeMessage()` is **client-local**: it hands the text to the host's message
//   sink (`CadApiOptions.onMessage`). There is no wire call and no descriptor row;
//   without a sink it refuses with
//   `unsupported-runtime: cad_api.EditorInput.editor.writeMessage`.
//
// # What the prompt wire carries
//
// The prompt body is exactly `message`, `keywords`, `defaultValue` and
// `rejectMessage`, present only when the caller set them. The other option fields
// are part of the AutoCAD-shaped surface but are **not transmitted** by this
// contract yet (they are recorded in the interfaces and ignored on the wire), so
// none of them changes what the host asks.
//
// A host answer is validated: an unknown `status` is `api.invalid_argument:
// bridge.answer`, never coerced into one of the five known states.

import type { ObjectId } from './database-services.ts';
import { objectId } from './database-services.ts';
import { invalidArgument } from './errors.ts';
import type { Point3d } from './geometry.ts';
import { point3d } from './geometry.ts';
import type { CadApiWire } from './internal/capability.ts';
import { isRecord, requireAnswerObject } from './internal/capability.ts';
import { CadApiError } from './errors.ts';
import { unsupportedReason } from './abi.ts';
import { PromptStatus, ask, promptParameters, readCamera, readCapture, readObjectIds, readTriple, requireNumber, requireString, selectionSet, toPromptResult } from "./options-prompt.ts";
import type { Answer, Camera, CameraProjection, CapturedImage, Editor, EditorOptions, PromptDoubleOptions, PromptEntityOptions, PromptIntegerOptions, PromptKeywordOptions, PromptPointOptions, PromptResult, PromptSelectionOptions, PromptStringOptions, PromptWireOptions, SelectionFilter, SelectionSet } from "./options-prompt.ts";

/**
 * Build the editor proxy for one document.
 *
 * `options.onMessage` is the host's plugin message sink: `writeMessage` is
 * client-local, so without a sink the call refuses instead of pretending the text
 * went somewhere.
 */
export function createEditor(wire: CadApiWire, options: EditorOptions = {}): Editor {
  return {
    getPoint(options?: PromptPointOptions): Promise<PromptResult<Point3d>> {
      return ask(wire, 'editor.getPoint', options, (record) => {
        const point = requireAnswerObject(record['point'], 'bridge.answer.point');
        return point3d(
          requireNumber(point, 'x'),
          requireNumber(point, 'y'),
          requireNumber(point, 'z'),
        );
      });
    },
    getEntity(options?: PromptEntityOptions): Promise<PromptResult<ObjectId>> {
      return ask(wire, 'editor.getEntity', options, (record) =>
        objectId(record['objectId']),
      );
    },
    getSelection(options?: PromptSelectionOptions): Promise<PromptResult<SelectionSet>> {
      return ask(wire, 'editor.getSelection', options, (record) =>
        selectionSet(readObjectIds(record)),
      );
    },
    getString(options?: PromptStringOptions): Promise<PromptResult<string>> {
      return ask(wire, 'editor.getString', options, (record) =>
        requireString(record, 'value'),
      );
    },
    getDouble(options?: PromptDoubleOptions): Promise<PromptResult<number>> {
      return ask(wire, 'editor.getDouble', options, (record) =>
        requireNumber(record, 'value'),
      );
    },
    getInteger(options?: PromptIntegerOptions): Promise<PromptResult<number>> {
      return ask(wire, 'editor.getInteger', options, (record) => {
        const value = requireNumber(record, 'value');
        if (!Number.isSafeInteger(value)) throw invalidArgument('bridge.answer.value');
        return value;
      });
    },
    getKeyword(options: PromptKeywordOptions): Promise<PromptResult<string>> {
      if (typeof options !== 'object' || options === null) throw invalidArgument('options');
      if (!Array.isArray(options.keywords) || options.keywords.length === 0) {
        throw invalidArgument('options.keywords');
      }
      return ask(wire, 'editor.getKeyword', options, (record) =>
        requireString(record, 'keyword'),
      );
    },
    async writeMessage(message: string): Promise<void> {
      if (typeof message !== 'string') throw invalidArgument('message');
      const sink = options.onMessage;
      if (sink === undefined) {
        // No funnel to write into: refusing is the only honest answer.
        throw new CadApiError(
          unsupportedReason('EditorInput', 'editor.writeMessage'),
          'this host has no plugin message sink',
        );
      }
      sink(message);
    },
    async selectAll(_filter?: SelectionFilter): Promise<SelectionSet> {
      // Immediate, but on the submit lane like every other EditorInput answer;
      // the body carries no arguments (the filter is not part of the wire yet).
      const answer = await wire.submit('EditorInput', 'editor.selectAll', {});
      const record = requireAnswerObject(answer, 'bridge.answer');
      if (record['status'] !== 'Ok') throw invalidArgument('bridge.answer.status');
      return selectionSet(readObjectIds(record));
    },
    async currentSelection(): Promise<SelectionSet> {
      const answer = await wire.call('EditorInput', 'editor.currentSelection', {});
      return selectionSet(readObjectIds(requireAnswerObject(answer, 'bridge.answer')));
    },
    async setSelection(objectIds: readonly ObjectId[]): Promise<number> {
      if (!Array.isArray(objectIds)) throw invalidArgument('objectIds');
      const ids = objectIds.map((id) => {
        if (typeof id !== 'string' || id.length === 0) throw invalidArgument('objectIds');
        return id;
      });
      const answer = await wire.submit('EditorInput', 'editor.setSelection', {
        objectIds: ids,
      });
      const record = requireAnswerObject(answer, 'bridge.answer');
      const selected = record['selected'];
      if (typeof selected !== 'number' || !Number.isSafeInteger(selected) || selected < 0) {
        throw invalidArgument('bridge.answer.selected');
      }
      return selected;
    },
    async getCamera(): Promise<Camera> {
      const answer = await wire.call('EditorInput', 'editor.camera', {});
      return readCamera(answer);
    },
    async setCamera(camera: Camera): Promise<void> {
      if (typeof camera !== 'object' || camera === null) throw invalidArgument('camera');
      // The body is the camera itself; the host validates the projection/mode
      // pair through the shared typed-view parser and refuses by name.
      await wire.submit('EditorInput', 'editor.setCamera', {
        eye: camera.eye,
        target: camera.target,
        up: camera.up,
        projection: camera.projection,
        mode: camera.mode,
      });
    },
    async capture(): Promise<CapturedImage> {
      return readCapture(await wire.submit('EditorInput', 'editor.capture', {}));
    },
  };
}
export { PromptStatus, selectionSet } from "./options-prompt.ts";
export type { Camera, CameraProjection, CapturedImage, Editor, EditorOptions, PromptDoubleOptions, PromptEntityOptions, PromptIntegerOptions, PromptKeywordOptions, PromptPointOptions, PromptResult, PromptSelectionOptions, PromptStringOptions, SelectionFilter, SelectionSet } from "./options-prompt.ts";
