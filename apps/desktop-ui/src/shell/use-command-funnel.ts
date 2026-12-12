// The shell's one command funnel, split out of `App.tsx` so that file stays
// under the code-file ceiling: the chrome-local selector host, plugin commands,
// the pre-save (embed) gate, the router admission, the terminal text step, the
// inspector's text edit and the `canCommand` the ribbon and accelerators share.
//
// There is exactly one `cad_command` site in the whole chrome, and it is here.
import { useCallback, useRef } from 'react';
import { invoke } from '../host/invoke.ts';
import { admitCommandText } from '../commands/commands.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import { queueCadCommand } from '../cad/cad-command.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import type { CommandHistoryState } from '../commands/use-command-history.ts';
import type { FrameLoop } from '../cad/frame-loop.ts';
import type { RefObject } from 'react';
import type { Dispatch, SetStateAction } from 'react';
import { pluginCommand, showPluginNotice } from '../plugins/host.ts';
import { pluginCommandFor, runPluginCommand } from '../plugin-api/commands.ts';
import { useSaveGate } from '../components/use-save-gate.tsx';
import { setToolText } from '../tools/text.ts';
import { setSelectedText } from '../tools/textedit.ts';
import { toolInputFor } from '../commands/tool-input.ts';
import { useRenderedDomain } from '../domains/ui/use-domain.ts';

/** The options `submitCommand` accepts from a region (`fromInput` keeps a draft). */
export interface SubmitOptions { readonly fromInput?: boolean; }

export interface CommandFunnelInput {
  /** The chrome-local selector host (`commands/local-selectors.ts`). */
  readonly runLocalSelector: (text: string, fromInput: boolean) => boolean;
  readonly commandHistory: CommandHistoryState;
  readonly status: CadStatus | null;
  readonly pending: boolean;
  readonly catalogNames: readonly string[];
  /** The page carrier's frame pump (`null` on `native-below`). */
  readonly framesRef: RefObject<FrameLoop | null>;
  /** The host vocabulary's in-flight load, awaited before the first command. */
  readonly vocabularyRef: RefObject<Promise<unknown> | null>;
  readonly setPending: Dispatch<SetStateAction<boolean>>;
  readonly setError: Dispatch<SetStateAction<string>>;
  readonly setCommandResult: Dispatch<SetStateAction<CadCommandResult | null>>;
  readonly setCommand: Dispatch<SetStateAction<string>>;
}

export function useCommandFunnel({
  runLocalSelector,
  commandHistory,
  status,
  pending,
  catalogNames,
  framesRef,
  vocabularyRef,
  setPending,
  setError,
  setCommandResult,
  setCommand,
}: CommandFunnelInput) {
  // The text-step and inspector guards live here with their submits: each is its
  // own in-flight flag, so one never blocks the other.
  const submitting = useRef(false);
  const submittingText = useRef(false);
  const submittingSelectedText = useRef(false);

  // The rendered application domain scopes the command vocabulary (the command
  // line stays global, the names do not): admission and the one IPC lane read
  // the same value, so a button and a typed line cannot disagree.
  const domain = useRenderedDomain(status);

  const { beforeDispatch: beforeSave, dialog: saveGateDialog, isPending: saveGatePending } = useSaveGate();
  const submitCommand = useCallback(async (text: string, options: SubmitOptions = {}) => {
    // Chrome-local selectors are answered before the in-flight guard; a router
    // line falls through unchanged (`commands/local-selectors.ts`).
    if (runLocalSelector(text, options.fromInput === true)) return;
    // A plugin command is additive: answered before admission, failures reported.
    const pluginRun = pluginCommandFor(text);
    if (pluginRun) {
      commandHistory.appendCommand(text);
      await runPluginCommand(pluginRun.run, pluginRun.name);
      return;
    }
    // An active draw tool owns typed input: a coordinate, LINE Close/Undo, a
    // typed CIRCLE radius or the Ttr method. Coordinates/options/values travel on
    // the dedicated tool-input lane (the value lane applies its parameter and
    // confirms in one owner-thread step); a method falls through to the ordinary
    // command funnel as its canonical `CIRCLE TTR` selector.
    const toolInput = toolInputFor(status, text);
    if (toolInput !== null) {
      if (toolInput.kind === 'method') {
        text = toolInput.command;
      } else {
        if (submitting.current) return;
        submitting.current = true;
        setPending(true);
        setError('');
        try {
          if (toolInput.kind === 'point') {
            const response = await invoke('cad_tool_point', {
              x: toolInput.x, y: toolInput.y, z: toolInput.z, relative: toolInput.relative,
            });
            if (!response || (response as { accepted?: unknown }).accepted !== true) {
              throw Error('CAD_TOOL_POINT_NOT_ACCEPTED');
            }
          } else if (toolInput.kind === 'value') {
            const response = await invoke('cad_tool_value', { number: toolInput.number });
            if (!response || (response as { accepted?: unknown }).accepted !== true) {
              throw Error('CAD_TOOL_VALUE_NOT_ACCEPTED');
            }
          } else {
            const response = await invoke('cad_tool_option', { option: toolInput.option });
            if (!response || (response as { accepted?: unknown }).accepted !== true) {
              throw Error('CAD_TOOL_OPTION_NOT_ACCEPTED');
            }
          }
          commandHistory.appendCommand(toolInput.kind === 'point'
            ? `${toolInput.x},${toolInput.y}${toolInput.relative ? ' (relative)' : ''}`
            : toolInput.kind === 'value'
              ? String(toolInput.number)
              : toolInput.option);
          framesRef.current?.pump();
          if (options.fromInput) setCommand('');
        } catch (error) {
          setError(String(error));
          commandHistory.recordError(String(error));
        } finally {
          submitting.current = false;
          setPending(false);
        }
        return;
      }
    }
    if (submitting.current) return;
    submitting.current = true;
    setPending(true);
    // A new attempt owns the chrome banner: the previous attempt's sentence is not
    // news any more, and it used to survive a later successful command (a sticky
    // `unsupported-runtime: cad_standard_view` line stayed up through a working
    // `FIT` until the app restarted). `status.error`/`pollError` are untouched.
    setError('');
    try {
      // The host's vocabulary may still be in flight (a cold `dom-canvas` load
      // resolves it only after the wasm module exists). Awaiting it here is what
      // makes the *first* typed command work: admission reads the catalog, so
      // without this an early `FIT` was refused as "not supported" and the user
      // had to retype it. A failed load resolves here too — the command is then
      // genuinely unsupported, which is what the loader's `catch` reported.
      if (vocabularyRef.current) {
        try { await vocabularyRef.current; } catch { /* reported by the loader */ }
      }
      // The one pre-save gate: the optional embed question. SAVE itself always
      // writes the native archive, and the hook re-enters this funnel when the
      // user answers, so nothing is sent before that.
      if (await beforeSave(text, status, () => { void submitCommand(text, options); })) return;
      const result = await queueCadCommand(invoke, text, status, false,
        command => pluginCommand(command, status?.selection ?? null),
        domain,
      );
      setCommandResult(result);
      if (result.kind === 'blocked') {
        // A veto is explained in its own modal; the history row keeps the attempt.
        showPluginNotice(result.messageKey, { command: result.command });
      } else if (result.kind === 'accepted') {
        // An admitted command is the strongest evidence the attempt went through:
        // no chrome-side failure line may stay on screen after it.
        setError('');
        commandHistory.appendCommand(result.command);
        // A command changes the model: ask the page carrier for frames now instead
        // of waiting for the next status poll to notice (a no-op on `native-below`).
        framesRef.current?.pump();
        if (result.kind === 'accepted' && options.fromInput) setCommand('');
      }
    } finally {
      submitting.current = false;
      setPending(false);
    }
  }, [runLocalSelector, status, commandHistory.appendCommand, beforeSave, domain]);

  // The terminal text step (ADR 0019 A.1): one `cad_set_tool_text`, never a
  // `cad_command`. The result is returned to the command line so the draft can
  // stay visible with its refusal message. `pending` is deliberately not set:
  // it disables the field, and losing focus mid-edit would break the two-step
  // Escape and the user's text. A re-entrant submit reports `busy` — an explicit
  // non-answer, never a fabricated acceptance.
  const submitToolText = useCallback(async (text: string) => {
    // `as const` keeps the literal: the shell's `ToolTextAnswerResult` union is
    // what the command line and the prompt answer both narrow on.
    if (submittingText.current) return { kind: 'busy' } as const;
    submittingText.current = true;
    try {
      return await setToolText(invoke, text);
    } finally {
      submittingText.current = false;
    }
  }, []);

  // The inspector's text edit (ADR 0020 addendum B): one
  // `cad_set_selected_text`, which targets whatever single text entity the host
  // has selected — the payload carries no id, and this app never changes the
  // selection to make an edit fit. Same admission rules as the text step, and no
  // `pending`: a disabled field would drop focus mid-edit.
  const applySelectedText = useCallback(async (text: string) => {
    if (submittingSelectedText.current) return { kind: 'busy' };
    submittingSelectedText.current = true;
    try {
      return await setSelectedText(invoke, text);
    } finally {
      submittingSelectedText.current = false;
    }
  }, []);

  // Admission recomputes when the loaded host vocabulary changes, so the chrome
  // enables exactly the tools the router really accepts. Declared above the
  // shortcut effect because the document accelerators are gated on it: they must
  // run only where the same command is admitted from the ribbon or the command
  // line, and an unadmitted chord is left to the webview untouched.
  const canCommand = useCallback(
    (id: string) => admitCommandText(id, { status, pending, domain }).kind === 'admitted',
    [status, pending, catalogNames, domain],
  );

  return { submitCommand, submitToolText, applySelectedText, canCommand, saveGateDialog, saveGatePending };
}
