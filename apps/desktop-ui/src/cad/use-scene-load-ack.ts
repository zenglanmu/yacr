// One-shot "scene loaded" acknowledgement for the progress affordance.
//
// The host keeps reporting `sceneLoad.complete` for the life of the frame, so
// rendering a chip for it directly would leave a permanent banner. This hook
// flips true only on the incomplete → complete transition and clears itself
// after a short pause, giving the user the "loading finished" signal the raw
// status alone cannot express as an event.
//
// Only a load/navigation wait is acknowledged (`preparing`, `uploading` or the
// navigation `paused` phase). A short progressive settle after an ordinary edit
// shows the live phase while it runs and then returns to "Ready" without a
// banner of its own.
import { useEffect, useRef, useState } from 'react';
import type { CadSceneLoad } from './scene-load.ts';

const ACK_MS = 1500;

export function useSceneLoadAck(load: CadSceneLoad | null | undefined): boolean {
  const [acknowledged, setAcknowledged] = useState(false);
  const previousComplete = useRef<boolean | null>(null);
  const sawLoadPhase = useRef(false);
  const complete = load?.complete ?? null;
  const phase = load?.phase ?? null;
  useEffect(() => {
    if (complete === null) {
      previousComplete.current = null;
      sawLoadPhase.current = false;
      setAcknowledged(false);
      return undefined;
    }
    if (!complete) {
      if (phase !== 'paginating') sawLoadPhase.current = true;
      previousComplete.current = false;
      return undefined;
    }
    const was = previousComplete.current;
    previousComplete.current = true;
    const shouldAck = was === false && sawLoadPhase.current;
    sawLoadPhase.current = false;
    if (!shouldAck) return undefined;
    setAcknowledged(true);
    const timer = setTimeout(() => setAcknowledged(false), ACK_MS);
    return () => clearTimeout(timer);
  }, [complete, phase]);
  return acknowledged;
}
