// The shell's CAD session wiring, split out of `App.tsx` so that file stays
// under the code-file ceiling: the `probe_input` lane, the `dom-canvas` transport,
// the binding to the CAD partition element, the host's push stream and its command
// vocabulary.
//
// **One lane, two transports.** `native-below` forwards every event to the host
// input gate (`probe_input` over IPC); `dom-canvas` forwards the very same
// `ProbeInput` object to the wasm session's own `probe_input` export. Nothing is
// forked: the same `bindProbeInput` binding, the same `QueueInput` events, the
// same suspension gate, the same sequence.
import { useEffect, useRef, useState } from 'react';
import type { Dispatch, RefObject, SetStateAction } from 'react';
import { invoke } from '../host/invoke.ts';
import { bindProbeInput, createInputLane, createSuspendGate } from '../cad/input.ts';
import type { InputLane, PinchOptionsProvider, ProbeInputBinding, QueueInput, SuspendGate } from '../cad/input.ts';
import { pinchOptionsFromNavigation } from '../cad/navigation.ts';
import type { FrameLoop } from '../cad/frame-loop.ts';
import { SURFACE_MODE_DOM_CANVAS } from '../cad/surface.ts';
import type { SurfaceModeReading } from '../cad/surface.ts';
import { useCanvasTransport } from '../cad/use-canvas-transport.ts';
import { useCadEvents } from '../cad/use-cad-events.ts';
import { volatileStatusStore } from '../cad/status-cadence.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import { useHostVocabulary } from '../commands/use-host-vocabulary.ts';

export interface ShellSessionInput {
  readonly status: CadStatus | null;
  /** The carrier's pixel mode (never a platform hint). */
  readonly surfaceMode: SurfaceModeReading;
  /** The CAD partition element the lane binds to. */
  readonly surfaceNode: HTMLDivElement | null;
  readonly setStatus: Dispatch<SetStateAction<CadStatus | null>>;
  readonly setPollError: Dispatch<SetStateAction<string>>;
  readonly setError: Dispatch<SetStateAction<string>>;
}

export interface ShellSession {
  /** The page carrier's frame pump (`null` on `native-below`). */
  readonly framesRef: RefObject<FrameLoop | null>;
  /** The pointer lane's suspension gate (text focus is one of its reasons). */
  readonly suspendGate: RefObject<SuspendGate | null>;
  /** The host's alias table, for the command line's suggestion rows. */
  readonly aliasPairs: ReturnType<typeof useHostVocabulary>['aliasPairs'];
  /** The host's admitted command names (admission recomputes from them). */
  readonly catalogNames: readonly string[];
  /** The in-flight vocabulary load, awaited before the first command. */
  readonly vocabularyRef: ReturnType<typeof useHostVocabulary>['vocabulary'];
  /**
   * Push one wire input into the same ordered lane the pointer binding uses
   * (`sequence` is assigned there, never by the caller).
   *
   * The keyboard-only session events (`Shift+Space`'s `cycle_selection`) ride
   * this lane so they cannot skip ahead of a queued pointer event, and so they
   * reach the `dom-canvas` session through the very same transport. `false`
   * means the lane is not live yet (no carrier answer): nothing was sent.
   */
  readonly pushInput: (input: QueueInput) => boolean;
}

export function useShellSession({
  status,
  surfaceMode,
  surfaceNode,
  setStatus,
  setPollError,
  setError,
}: ShellSessionInput): ShellSession {
  const [canvasLive, setCanvasLive] = useState(false);
  const laneRef = useRef<InputLane | null>(null);
  const bindingRef = useRef<ProbeInputBinding | null>(null);
  // The page carrier's frame pump (`cad/frame-loop.ts`), `null` on every other
  // carrier: `frame()` is a `dom-canvas` export and there is nothing to drive on
  // `native-below` (that host's own loop is already running).
  const framesRef = useRef<FrameLoop | null>(null);
  // The CAD pointer lane has two *independent* suspension reasons (N5): the
  // command line owns the keyboard, or a host dialog is open. The lane is
  // suspended while either holds, and each owner may only clear its own reason
  // — the command line's unconditional `onBlur` (any outside press triggers it)
  // must never resume the lane underneath a modal popup.
  const suspendGate = useRef<SuspendGate | null>(null);
  if (!suspendGate.current) {
    suspendGate.current = createSuspendGate(value => bindingRef.current?.suspend(value));
  }

  const carrierKnown = status !== null;
  // The pointer binding reads the live two-finger policy from the latest status
  // block; a ref keeps a poll from re-creating the binding (and cancelling a
  // gesture in flight) just because the navigation block was republished.
  const navigationRef = useRef(status?.navigation ?? null);
  navigationRef.current = status?.navigation ?? null;
  const pinchOptions = useRef<PinchOptionsProvider>(
    () => pinchOptionsFromNavigation(navigationRef.current),
  );
  // Whether the page's own CAD session has answered at least one call. It is set
  // by the transport effect below (the first successful `start`/`resize`), and it
  // is what lets the pointer lane wait for a **live** session instead of sending a
  // `probe_input` the wasm carrier would refuse with "no live CAD session".
  // The one decision about the `probe_input` lane: it exists on **every** known
  // carrier. `native-below` forwards it to the host's input gate; `dom-canvas`
  // forwards the very same `ProbeInput` events to the wasm session's own
  // `probe_input` (one lane, one event vocabulary, two transports). On the page
  // carrier it also waits for the session to be live (`canvasLive`), because a
  // lane that starts before `start` resolves would paint a permanent error banner
  // out of the carrier's honest "no live CAD session" refusal.
  const inputLaneReady = carrierKnown && (surfaceMode !== SURFACE_MODE_DOM_CANVAS || canvasLive);

  // One ordered input lane for the whole session: sequence stays monotonic even
  // when the canvas element is remounted.
  //
  // **One lane, two transports.** `native-below` forwards every event to the host
  // input gate (`probe_input` over IPC); `dom-canvas` forwards the very same
  // `ProbeInput` object to the wasm session's own `probe_input` export (the web
  // adapter's `invoke`). Nothing is forked: the same `bindProbeInput` binding, the
  // same `QueueInput` events, the same suspension gate, the same sequence. That is
  // what makes a wheel notch, a middle-drag pan or a tool click mean the same thing
  // on the page carrier as on the desktop.
  //
  // The lane waits for the carrier to be **known** and, on the page carrier, for
  // the session to be **live** (`inputLaneReady`): the pre-answer default is a
  // compatibility guess, and a lane born before `start` resolved would paint a
  // permanent error banner out of the carrier's honest "no live CAD session"
  // refusal. `native-below` therefore starts its lane one status poll later and
  // runs exactly the code it always did.
  useEffect(() => {
    if (!inputLaneReady) return undefined;
    const lane = createInputLane(input => {
      const sent = invoke('probe_input', { input });
      // Every forwarded input is repainted by the page carrier's own frame loop (a
      // no-op on `native-below`, whose host loop already runs). The extra consumer
      // never swallows the lane's own failure report below.
      void sent.then(() => framesRef.current?.pump(), () => {});
      return sent;
    }, setError);
    laneRef.current = lane;
    return () => { lane.dispose(); laneRef.current = null; };
  }, [inputLaneReady]);

  // The `dom-canvas` transport (ADR 0024 D1/D2/D3), in its own hook so this
  // composition file stays inside the code gate. It creates exactly one wasm
  // transport per page-carrier mount and disposes it on unmount; every other
  // carrier is a no-op.
  useCanvasTransport({ surfaceMode, surfaceNode, framesRef, setCanvasLive, setError });

  // Bind (and re-bind) the input lane to the CAD partition element. The binding
  // reports the partition rect immediately, and re-reports it on every resize,
  // DPR change and layout shift; `useGeometryReconcile` covers a lost report.
  //
  // `inputLaneReady` is a dependency, not just `surfaceNode`: the lane is created a
  // commit *after* the carrier is known (and, on `dom-canvas`, after the session is
  // live), so without it there would be a lane and no binding. Effects run in
  // declaration order, so the lane exists by the time this one re-runs; a carrier
  // switch disposes both in the same commit.
  useEffect(() => {
    const lane = laneRef.current;
    if (!surfaceNode || !lane) return undefined;
    const binding = bindProbeInput(surfaceNode, lane, undefined, pinchOptions.current);
    bindingRef.current = binding;
    // A fresh binding starts accepting: re-assert the reasons that still hold
    // (a remount must not silently resume while text focus or a popup does).
    suspendGate.current!.sync();
    return () => { binding.dispose(); if (bindingRef.current === binding) bindingRef.current = null; };
  }, [surfaceNode, inputLaneReady]);

  // The host's typed push stream (`cad/use-cad-events.ts`): one subscription is
  // the only status producer. It owns the carrier bootstrap (native first, the
  // wasm adapter after a `dom-canvas` answer), gap recovery and the FPS sampler;
  // frames are pumped only on semantic events, never on a status frame.
  useCadEvents({
    setStatus,
    setPollError,
    // Per-frame volatile fields go to their leaf stores, not React state.
    setCursor: volatileStatusStore.setCursor,
    setFps: volatileStatusStore.setFrameRate,
    // `CadStatus['view']` is optional; normalize "not reported" to the store's null.
    setView: view => volatileStatusStore.setView(view ?? null),
    pump: () => framesRef.current?.pump(),
  });

  // The host's command vocabulary + alias table (`commands/use-host-vocabulary.ts`):
  // loaded once, reloaded when the carrier flips to `dom-canvas`, and the in-flight
  // promise is what admission awaits so an early command is not refused.
  const { catalogNames, aliasPairs, vocabulary: vocabularyRef } = useHostVocabulary(setError);

  // The keyboard-only input entry point. It pushes into the one lane when the
  // lane exists, so the sequence numbers stay ordered with the pointer events
  // and `dom-canvas` forwards it to the wasm session unchanged.
  const pushInput = (input: QueueInput): boolean => laneRef.current?.push(input) ?? false;

  return { framesRef, suspendGate, aliasPairs, catalogNames, vocabularyRef, pushInput };
}
