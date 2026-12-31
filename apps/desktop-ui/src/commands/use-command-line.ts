// file-size-exempt: single function exceeds the limit; splitting requires refactoring its body
// The command line's controller: the React state and effects half.
//
// `command-line-model.ts` owns every rule; this hook owns only the state that a
// render actually needs (the focused flag, the highlighted row, the history
// cursor and the text step's draft) plus the effects that keep those in step with
// the host. Both command-line presentations render from the returned controller:
//
//   * `components/CommandLine.tsx` — the desktop region, with its command-log
//     echo, history popup and inline completions;
//   * `components/MobileCommandBar.tsx` — the mobile bottom bar, with the same
//     field and the same sheets opening upward instead of inline.
//
// Nothing here draws: the 44px row, the sheet position and the label sizes are
// the presentations' business. Nothing here is duplicated either — a change to
// Enter, Up/Down, Tab, Escape or the text step lands in both bars at once.
//
// **Refusals have one surface: the history.** A refused text step used to set a
// message the presentations drew under the field *and* write the same sentence to
// the history; the duplicate line is gone, so `refuse` here only writes the
// record. `App.tsx` does the same for a refused command (one `appendError` from
// the one `commandMessageFor` builder), which is why one submit is one row.
//
// The text step (ADR 0019 A.3) is the one mode with its own draft: while the host
// reports `tool.awaiting_text` the field becomes a text prompt, Enter submits it
// through `cad_set_tool_text` (never a command), Escape's first press only
// dismisses the field, and the field returns to command-name mode the moment the
// flag clears. The mode is read from that flag alone — never inferred from the
// tool key or the captured point count.
//
// The pending plugin prompt (`cad_status.pendingPrompt`) is the second such mode,
// and the stricter one: the line is **answer data**, so it has its own draft,
// Enter submits it on the same `cad_set_tool_text` channel (an empty line is the
// plain `CONFIRM`), Escape is `CANCEL`, and no suggestion or command admission is
// offered while it is open (`commands/plugin-prompt.ts` owns the routing). Its
// sentence and keywords are the host's own strings and are shown verbatim; a
// prompt ending for any reason (answered, cancelled, or dropped from a status)
// clears only the answer draft — the command draft underneath is untouched.
import { useEffect, useMemo, useRef, useState } from 'react';
import type { RefObject } from 'react';
import { useI18n, useShell } from '../context.ts';
import { handleCommandKey } from '../cad/cad-command.ts';
import {
  dynFieldDraft,
  dynFieldEmpty,
  dynFieldKeyDown,
  dynFieldLockOps,
  dynFieldOwnsKey,
  dynFieldState,
  dynFieldSubmitText,
} from '../cad/dyn-field.ts';
import type { DynFieldState, DynLockHostOp } from '../cad/dyn-field.ts';
import { invoke } from '../host/invoke.ts';
import {
  dynFieldProjection,
  dynFieldSignature,
  statusDynMode,
} from '../cad/dynamic-input.ts';
import { isTextEntryTarget } from '../defaults.ts';
import { useRenderedDomain } from '../domains/ui/use-domain.ts';
import { toolInputFor } from './tool-input.ts';
import { defaultSuggestionIndex } from './commands.ts';
import type { CommandAlias, CommandSuggestion } from './commands.ts';
import { useInputSearchPreferences } from './input-search-options.ts';
import type { ComposingKeyEvent } from '../components/key-events.ts';
import { submitPluginPrompt } from './plugin-prompt.ts';
import type { PluginPromptOutcome } from './plugin-prompt.ts';
import {
  TEXT_STEP_PROMPT_KEY,
  TEXT_TOO_LONG_KEY,
  TOOL_TEXT_MAX_LENGTH,
  awaitingToolText,
  textDraftState,
  textEscapeAction,
  toolTextPrefill,
} from '../tools/text.ts';
import {
  HATCHPICK_CAPTURED_POINTS_KEY,
  hatchPickCapturedPoints,
  toolStepPromptKey,
} from '../cad/cad.ts';
import { hatchPickOptionSummaryText } from '../tools/hatch-pick-options.ts';
import {
  commandLineCanSubmit,
  commandLineDisabled,
  commandLineHistoryStep,
  commandLineImeOwnsKey,
  commandLineListOpen,
  commandLineNavIntent,
  commandLineOptionId,
  commandLinePlaceholderKey,
  commandLineSubmitText,
  commandLineSuggestions,
  commandLineTypeAhead,
  commandLineValue,
} from './command-line-model.ts';

/**
 * Send one machine lock transition to the host over the one typed
 * tool-parameter channel.
 *
 * The host is the authority for the pointer constraint, so the lock is not
 * mirrored in chrome state: the overlay only paints a padlock from the host's
 * `cad_status.dynamicInput.locked` reply. A refused request (a stale step, an
 * older host without the keys) is therefore swallowed here and simply never
 * shows as locked — never a fabricated success.
 */
function sendDynLockOps(ops: readonly DynLockHostOp[]): void {
  for (const op of ops) {
    const args = op.kind === 'lock'
      ? { parameter: op.parameter, number: op.value }
      : { parameter: op.parameter, flag: true };
    void invoke('cad_set_tool_parameter', args).catch(() => undefined);
  }
}

/** Everything a command-line presentation renders from. */
export interface CommandLineController {
  /** Whether the field is the active tool's terminal text step. */
  readonly textMode: boolean;
  /** The text step's name (`TEXT_STEP_PROMPT_KEY`), or `null` outside it. */
  readonly textStepKey: string | null;
  /**
   * The full prompt line the command window shows above the field, already
   * translated: the pending plugin prompt's own sentence, the text step's
   * sentence, or the active tool's named step. `null` when nothing is pending,
   * so the row takes no height at rest.
   */
  readonly promptLine: string | null;
  /**
   * Whether a plugin `Editor` prompt owns the line: the draft is **answer
   * data**, Enter submits it (an empty line is `CONFIRM`) and Escape is `CANCEL`.
   */
  readonly promptMode: boolean;
  /** The pending prompt's own sentence, or `null` outside a prompt. */
  readonly promptMessage: string | null;
  /** The pending prompt's accepted options, in the plugin's spelling. */
  readonly promptKeywords: readonly string[];
  /** The last invalid-input sentence the host reported, or `null`. */
  readonly promptError: string | null;
  /** Answer the prompt with one of its keywords (a chip press). */
  readonly chooseKeyword: (keyword: string) => void;
  /** The text in the field. */
  readonly value: string;
  /** The placeholder, already translated. */
  readonly placeholder: string;
  /** Whether the field is disabled (a queued command, or no session yet). */
  readonly disabled: boolean;
  /** Whether the field has something worth sending. */
  readonly canSubmit: boolean;
  /** `aria-invalid` for an over-long text step. */
  readonly invalid: boolean;
  /** `aria-autocomplete` (`'list'` while command names are suggested). */
  readonly autoComplete: 'list' | undefined;
  /** `aria-expanded` for the suggestion list. */
  readonly expanded: boolean | undefined;
  /** `aria-activedescendant` for the highlighted row. */
  readonly activeOptionId: string | undefined;
  /** Whether the field currently owns the keyboard. */
  readonly focused: boolean;
  /** Whether the suggestion list is offered. */
  readonly listOpen: boolean;
  /** The rows, newest relevance first. */
  readonly suggestions: readonly CommandSuggestion[];
  /** The highlighted row index (`-1` before the first render). */
  readonly highlight: number;
  /** Point at a row (pointer hover, or the arrow keys' own step). */
  readonly setHighlight: (index: number) => void;
  /** The DOM id of one row. */
  readonly optionId: (suggestion: CommandSuggestion) => string;
  /** The `<input>` node, so a presentation can focus or blur it. */
  readonly inputRef: RefObject<HTMLInputElement | null>;
  readonly onFocus: () => void;
  readonly onBlur: () => void;
  readonly onChange: (next: string) => void;
  readonly onKeyDown: (event: ComposingKeyEvent<HTMLInputElement>) => void;
  /** The Enter action: submit the text step, or the admitted command line. */
  readonly submit: () => void;
  /** Fill the line with `id` and hand the keyboard back to the field. */
  readonly choose: (id: string) => void;
}

export function useCommandLine(): CommandLineController {
  const { t } = useI18n();
  const shell = useShell();
  // The local `Input Search Options` preferences: AutoComplete gates the list,
  // Mid-string search gates the match rule and the delay holds the list back
  // for the configured `Suggestion list delay time`. Both command-line
  // presentations read the same controller, so the preference applies to both.
  const inputSearch = useInputSearchPreferences();
  const inputRef = useRef<HTMLInputElement | null>(null);
  const [focused, setFocused] = useState(false);
  const [highlight, setHighlight] = useState(-1);
  const [cursor, setCursor] = useState<number | null>(null);
  // The draft that was in the field when the history walk started. Up/Down put
  // history entries into the same input, so without saving it once the typed
  // line would be gone as soon as the walk returns to the draft.
  const historyDraft = useRef('');
  // The suggestion list opens after `suggestionDelayMs` of typing (0 = at
  // once). `listReady` is the timer's answer; `listOpen` is the gate the whole
  // controller (navigation, Enter, aria) reads.
  const [listReady, setListReady] = useState(false);
  // The text step's own draft. It is never mirrored into `shell.command`: the
  // command line keeps its content and gets it back once the tool ends. The
  // step's outcome is not state here — a refusal goes straight into the history
  // (see `refuse`), which is the only surface that shows it.
  const [textDraft, setTextDraft] = useState('');
  // The prompt answer's own draft, for the same reason the text step has one:
  // the command line's content survives a prompt, and an answer can never be
  // left in the field to be submitted as a command afterwards.
  const [promptDraft, setPromptDraft] = useState('');
  const tool = shell.status?.tool ?? null;
  // The command line itself is application-global, but the names it offers are
  // scoped to the rendered domain: a BIM-only command is not suggested in the
  // drafting profile (and an attempt is refused with `command.domain`).
  const domain = useRenderedDomain(shell.status);
  const toolKey = typeof tool?.key === 'string' ? tool.key : null;
  const textMode = awaitingToolText(shell.status);
  // The pending plugin prompt (`cad_status.pendingPrompt`). It is read, never
  // inferred: the block is the host's own statement that the next line is answer
  // data, and the validated block is what `commands/plugin-prompt.ts` routes.
  const prompt = shell.pluginPrompt;
  const promptMode = prompt !== null;
  const promptError = prompt?.error ?? null;
  // The one full prompt the command window shows above the field. The pending
  // plugin prompt owns the line first (its sentence is answer data), then the
  // terminal text step, then the active tool's named step. The status bar no
  // longer carries this sentence: a single fixed-height row cannot show a CIRCLE
  // or HATCH prompt without clipping it (see `CommandLine.tsx`'s prompt row).
  const toolStepKey = toolStepPromptKey(tool, shell.status?.selection);
  // HATCH's *Pick points* capture is the one prompt whose copy is otherwise the
  // same for one and for N internal points, so its real captured count is
  // appended as its own sentence (the shared prompt keys stay parameter-free for
  // the status bar's hover title). The count comes from the host's `tool.points`
  // and therefore follows `U`/Undo at once. With no seed captured there is
  // nothing to count, so the suffix is omitted instead of reading "0".
  const capturedPoints = hatchPickCapturedPoints(tool);
  const capturedSuffix = capturedPoints !== null && capturedPoints > 0
    ? ` \u00b7 ${t(HATCHPICK_CAPTURED_POINTS_KEY, { count: capturedPoints })}`
    : '';
  // The creation-time boundary-option summary (Boundary Set / Remove / Add
  // counts from the host's own `tool.hatchPick`). Omitted outside a HatchPick
  // capture or when the host reports no summary; never invented.
  const optionSummary = hatchPickOptionSummaryText(tool, t);
  const optionSuffix = optionSummary === null ? '' : ` \u00b7 ${optionSummary}`;
  const promptLine = promptMode
    ? (prompt?.message || null)
    : textMode
      ? t(TEXT_STEP_PROMPT_KEY)
      : toolStepKey !== null
        ? `${t(toolStepKey)}${capturedSuffix}${optionSuffix}`
        : null;
  // The host's prefill for this text step: `TEXTEDIT` sends the selected text so
  // the user edits it instead of retyping; a fresh `TEXT` sends nothing.
  const prefill = textMode ? toolTextPrefill(tool) : null;

  const suggestions = useMemo(
    () => commandLineSuggestions({
      textMode,
      promptMode,
      command: shell.command,
      history: shell.history,
      aliases: shell.commandAliases as readonly CommandAlias[],
      domain,
      midString: inputSearch.midStringSearch,
    }),
    // `shell.commandAliases` is a dependency because it is the row source (module
    // state loaded once at startup): without it a memo from before the table
    // arrived would hide the shorthand rows.
    [textMode, promptMode, shell.command, shell.history, shell.commandAliases, domain, inputSearch.midStringSearch],
  );
  const listOpenRaw = commandLineListOpen({
    textMode,
    promptMode,
    focused,
    command: shell.command,
    historyOpen: shell.historyOpen,
    autoComplete: inputSearch.autoComplete,
  });
  const suggestionDelayMs = inputSearch.suggestionDelayMs;
  useEffect(() => {
    if (!listOpenRaw) {
      setListReady(false);
      return undefined;
    }
    if (suggestionDelayMs <= 0) {
      setListReady(true);
      return undefined;
    }
    setListReady(false);
    const timer = setTimeout(() => setListReady(true), suggestionDelayMs);
    return () => clearTimeout(timer);
  }, [listOpenRaw, shell.command, suggestionDelayMs]);
  const listOpen = listOpenRaw && listReady;

  useEffect(() => {
    if (textMode) return;
    setHighlight(defaultSuggestionIndex(suggestions, shell.command));
  }, [textMode, shell.command, suggestions]);

  // A programmatic draft change (a suggestion, a recalled row, a cleared line
  // after submit) ends the history walk: the next Up starts from the draft.
  useEffect(() => {
    if (cursor === null) return;
    if (shell.history[cursor] !== shell.command) setCursor(null);
  }, [cursor, shell.command, shell.history]);

  // Leaving the text step (the command completed, or the tool was cancelled)
  // drops the draft, so the field is a command line again — never a stale prompt.
  useEffect(() => {
    if (textMode) return;
    setTextDraft('');
  }, [textMode]);

  // Leaving the prompt drops the answer draft for the same reason: a prompt that
  // the host has already answered (or cancelled from the drawing) must not leave
  // its half-typed answer in a field that is a command line again. The command
  // draft itself was never touched, so it comes back intact.
  useEffect(() => {
    if (promptMode) return;
    setPromptDraft('');
  }, [promptMode]);

  // A new text step starts with the host's prefill — `TEXTEDIT` puts the current
  // string in the field so the user edits, a fresh `TEXT` starts empty — and
  // focuses the field so typing can begin immediately. Escape's first press gives
  // the keyboard back and is never re-grabbed while the same tool still awaits
  // its text.
  useEffect(() => {
    if (!textMode) return;
    setTextDraft(toolTextPrefill(tool) ?? '');
    inputRef.current?.focus();
    // Read on the step transition only: a later poll never re-seeds, so it can
    // never overwrite what the user has typed.
  }, [textMode, toolKey]);

  // A prefill that lands after the step opened (a separate status payload) fills
  // the field only while it is still empty. It is idempotent and one-way: an
  // empty draft is exactly the state in which nothing can be lost.
  useEffect(() => {
    if (!textMode || !prefill) return;
    setTextDraft(current => (current === '' ? prefill : current));
  }, [textMode, prefill]);

  // AutoCAD's habit: with the drawing active, the first printable key belongs to
  // the command line — no click on the field first. A multi-step prompt (HATCH,
  // PLINE, a plugin prompt) is answered on the same line, so the grab has to work
  // while a tool is active too. The field takes focus and the character is
  // inserted in the same press; the predicate (in the model) refuses text fields,
  // dialogs, disabled fields, modified chords and IME composition, so nothing a
  // click would not have taken is stolen. Space is excluded there as well: it
  // stays with the drawing/tool vocabulary, never seeds a command name.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const input = inputRef.current;
      if (input === null || document.activeElement === input) return;
      const target = event.target;
      const typing = isTextEntryTarget(target)
        || (target instanceof HTMLElement && target.tagName === 'SELECT');
      if (!commandLineTypeAhead({
        key: event.key,
        ctrlKey: event.ctrlKey,
        metaKey: event.metaKey,
        altKey: event.altKey,
        composing: event.isComposing,
        keyCode: event.keyCode,
        typing,
        modal: shell.popupOpen || document.querySelector('[aria-modal="true"]') !== null,
        disabled: input.disabled,
      })) return;
      event.preventDefault();
      input.focus();
      if (promptMode) {
        setPromptDraft(current => current + event.key);
        return;
      }
      if (textMode) {
        setTextDraft(current => current + event.key);
        return;
      }
      setCursor(null);
      shell.setCommand(current => current + event.key);
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [promptMode, textMode, shell.popupOpen, shell.setCommand]);

  // The near-cursor dynamic-input fields own numeric entry while a value prompt
  // is live: pointer fields (`x`/`y`) under the pointer-input half (`DYNMODE` bit
  // 1) and dimensional fields (`distance`/`angle`) under the dimensional-input
  // half (bit 2). They are **virtual**: no DOM `<input>` is created, because the
  // app's `.native-input` surface is contractually childless (it owns the pointer,
  // the IME and paste). Ownership is decided by the pure `dynFieldOwnsKey`
  // predicate and this handler runs in the **capture** phase, so an owned key
  // never reaches the type-ahead grab above or the shell's tool Enter/Escape
  // binding — exactly one owner per key, and the listener-order question cannot
  // change the outcome.
  //
  // The entry text is mirrored into the command line as it is typed, so the line
  // stays the visible draft and a command name typed instead of a value still
  // lands there (a letter is never owned).
  const dynProjection = dynFieldProjection(shell.status);
  const dynSignature = `${dynFieldSignature(dynProjection)}#${shell.status?.tool?.key ?? ''}:${shell.status?.tool?.points ?? 0}`;
  const dynRef = useRef<{ signature: string; state: DynFieldState | null }>({
    signature: '',
    state: null,
  });
  const dynStatusRef = useRef(shell.status);
  useEffect(() => {
    dynStatusRef.current = shell.status;
  }, [shell.status]);
  // The line is the one visible draft, and the fields only own the keys while it
  // still shows exactly what they produced. A command name typed instead (or a
  // draft left over from another step) makes the line the owner again — the field
  // machine never overwrites text it did not type.
  const dynMirrorRef = useRef('');
  const dynCommandRef = useRef(shell.command);
  useEffect(() => {
    dynCommandRef.current = shell.command;
  }, [shell.command]);
  useEffect(() => {
    if (dynRef.current.signature === dynSignature) return;
    dynRef.current = {
      signature: dynSignature,
      state: dynProjection === null ? null : dynFieldState(dynProjection.fields),
    };
  }, [dynSignature, dynProjection]);
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const input = inputRef.current;
      if (input === null || document.activeElement === input) return;
      if (promptMode || textMode) return;
      const entry = dynRef.current.state;
      if (entry === null) return;
      const target = event.target;
      const typing = isTextEntryTarget(target)
        || (target instanceof HTMLElement && target.tagName === 'SELECT');
      if (typing || shell.popupOpen || document.querySelector('[aria-modal="true"]') !== null) return;
      if (dynCommandRef.current !== dynMirrorRef.current) return;
      const status = dynStatusRef.current;
      if (!dynFieldOwnsKey({
        key: event.key,
        dynMode: statusDynMode(status),
        fields: dynFieldProjection(status)?.fields ?? [],
        pickOnly: dynFieldProjection(status)?.pickOnly === true,
        draftEmpty: dynFieldEmpty(entry),
        composing: event.isComposing,
        keyCode: event.keyCode,
        ctrlKey: event.ctrlKey,
        metaKey: event.metaKey,
        altKey: event.altKey,
      })) return;
      event.preventDefault();
      event.stopPropagation();
      // Submit text is computed from the entry before the reducer resets it, and
      // goes through `dynFieldSubmitText`: a distance/angle pair always submits as
      // `distance<angle`, never as the Cartesian-looking `5,45`.
      const submitText = dynFieldSubmitText(entry);
      const step = dynFieldKeyDown(entry, event.key);
      const nextState = step.effect === 'submit'
        ? dynFieldState(dynFieldProjection(status)?.fields ?? [])
        : step.state;
      // Tab locks the focused value (and Escape/`<`/Enter clear the locks): the
      // diff is sent to the host so its preview/commit constraint follows the
      // machine, and ordinary typing sends nothing.
      sendDynLockOps(dynFieldLockOps(entry, nextState));
      dynRef.current = {
        signature: dynRef.current.signature,
        state: nextState,
      };
      if (step.effect === 'submit') {
        // The host is the only judge: a refusal surfaces through the funnel's
        // history row, and the entry is already cleared for the next value.
        setCursor(null);
        dynMirrorRef.current = '';
        shell.setCommand('');
        void shell.submitCommand(submitText);
        return;
      }
      // `Esc` cleared the entry only (the tool is still active); mirror the empty
      // draft so the line cannot keep the value the fields no longer hold.
      const mirrored = step.effect === 'clear' ? '' : dynFieldDraft(step.state);
      dynMirrorRef.current = mirrored;
      shell.setCommand(mirrored);
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [promptMode, textMode, shell.popupOpen, shell.setCommand, shell.submitCommand, setCursor]);

  const draft = textDraftState(textDraft);
  // Over the bound, the limit itself is the only sentence worth telling the user.
  // It is a history row now, not a line under the field: the record is the one
  // surface, and it stays **one** row while the draft is over the bound (the log
  // drops an adjacent identical entry, so typing on does not stack copies). The
  // draft is left exactly as typed — never truncated — and Enter sends nothing.
  const recordHistoryError = shell.recordHistoryError;
  const tooLong = textMode && draft.tooLong;
  useEffect(() => {
    if (!tooLong) return;
    recordHistoryError(t(TEXT_TOO_LONG_KEY, { max: TOOL_TEXT_MAX_LENGTH }));
  }, [tooLong, t, recordHistoryError]);

  function stepSuggestions(delta: number) {
    setHighlight(index => ((index < 0 ? 0 : index) + delta + suggestions.length) % suggestions.length);
  }

  // A refusal has exactly one surface: the history row. The sentence is the one
  // the catalog resolves at the moment of the refusal (the same string a refused
  // command produces through `commandMessageFor`), written once for this submit —
  // there is deliberately no second `setState` of it, because the duplicate line
  // under the field is what the user asked to be gone.
  function refuse(text: string) {
    recordHistoryError(text);
  }

  function submitText() {
    if (draft.empty || draft.tooLong) return;
    void shell.submitToolText(textDraft).then(result => {
      if (result.kind === 'accepted') {
        setTextDraft('');
        return;
      }
      // The first submit still owns the IPC; a re-entrant Enter is not an answer.
      if (result.kind === 'busy') return;
      // A host-side failure carries only its error text; a local refusal names
      // the bound it broke (see `setToolText`).
      if (result.kind === 'failed') {
        refuse(result.error);
        return;
      }
      refuse(result.reason === 'too_long'
        ? t(TEXT_TOO_LONG_KEY, { max: TOOL_TEXT_MAX_LENGTH })
        : result.error);
    });
  }

  function submit() {
    setCursor(null);
    if (promptMode) {
      sendPromptAnswer(promptDraft);
      return;
    }
    if (textMode) {
      submitText();
      return;
    }
    // While a draw tool owns the line, a coordinate, Close/Undo or a typed
    // radius is the raw text the user typed. The completion list may highlight a
    // longer command (`C` -> `CAL`, `U` -> `UCS`); submitting that would replace
    // the tool input with an unrelated command.
    const typed = shell.command;
    if (toolInputFor(shell.status, typed) !== null) {
      void shell.submitCommand(typed);
      return;
    }
    // A closed list has no highlighted row: with AutoComplete off (or while
    // the delay holds the list back) Enter submits the line exactly as typed.
    void shell.submitCommand(commandLineSubmitText({
      command: typed,
      highlight: listOpen ? highlight : -1,
      suggestions,
    }));
  }

  /**
   * One prompt answer, on the lane its intent names (`commands/plugin-prompt.ts`).
   *
   * The text channel's own result is mapped exactly like the text step's: an
   * accepted answer clears the draft, a re-entrant press reports nothing, and a
   * refusal becomes the one history row (the bound is named instead of the
   * machine code when the draft was simply too long).
   */
  function recordPromptOutcome(result: PluginPromptOutcome) {
    if (result.kind === 'accepted') {
      setPromptDraft('');
      return;
    }
    if (result.kind === 'busy' || result.kind === 'ignored') return;
    refuse(result.kind === 'failed'
      ? result.error
      : result.reason === 'too_long'
        ? t(TEXT_TOO_LONG_KEY, { max: TOOL_TEXT_MAX_LENGTH })
        : result.error);
  }

  /**
   * Send `line` as the pending prompt's answer.
   *
   * Nothing here consults the command vocabulary: the typed line is answer data,
   * so it travels on `cad_set_tool_text`, and an empty line is the ordinary
   * `CONFIRM` (the host applies its default, or answers `None`).
   */
  function sendPromptAnswer(line: string) {
    void submitPluginPrompt(prompt, line, {
      confirm: () => shell.submitCommand('CONFIRM'),
      answer: shell.submitToolText,
    }).then(recordPromptOutcome);
  }

  function onKeyDown(event: ComposingKeyEvent<HTMLInputElement>) {
    const imeOwns = commandLineImeOwnsKey({ composing: event.isComposing, keyCode: event.keyCode });
    if (promptMode) {
      // Escape cancels the prompt itself: the host has no other owner for the
      // key here, so the shell's panel-closing branch must not also run. The IME
      // keeps its own Escape while composing.
      if (event.key === 'Escape') {
        if (imeOwns) {
          event.stopPropagation();
          return;
        }
        event.preventDefault();
        setPromptDraft('');
        void shell.submitCommand('CANCEL');
        return;
      }
      // Enter answers the prompt; an IME-composing or held Enter is ignored by
      // the shared key rule, so it never commits half a composition.
      handleCommandKey(event, submit);
      return;
    }
    if (!textMode) {
      // The IME owns Escape while composing: keep it away from the global
      // handler, which would blur the field mid-composition.
      if (imeOwns && event.key === 'Escape') {
        event.stopPropagation();
        return;
      }
      const intent = commandLineNavIntent({
        key: event.key,
        listOpen,
        suggestionCount: suggestions.length,
        highlight,
        composing: imeOwns,
      });
      if (intent?.kind === 'suggestion') {
        event.preventDefault();
        stepSuggestions(intent.delta);
        return;
      }
      if (intent?.kind === 'accept') {
        event.preventDefault();
        shell.setCommand(suggestions[highlight].id);
        return;
      }
      if (intent?.kind === 'history') {
        // Capture the draft once, at the start of the walk: later Up/Down steps
        // read history entries and must not overwrite what the user typed.
        if (cursor === null) historyDraft.current = shell.command;
        const step = commandLineHistoryStep({
          history: shell.history,
          cursor,
          delta: intent.delta,
          draft: historyDraft.current,
        });
        if (step.changed) {
          event.preventDefault();
          setCursor(step.cursor);
          shell.setCommand(step.text);
        }
        return;
      }
      // Enter submits the line; an IME-composing or held Enter is ignored by the
      // shared key rule, so it never commits half a composition.
      handleCommandKey(event, submit);
      return;
    }
    if (event.key === 'Escape') {
      // The IME owns Escape while composing (it cancels the composition). Keep it
      // away from the global handler, which would blur the field in the middle of
      // a composition.
      if (imeOwns) {
        event.stopPropagation();
        return;
      }
      // One Escape only dismisses this field: the tool stays awaiting text and the
      // pointer lane comes back. The next Escape has no field focused, so the
      // global handler sends CANCEL — a single press never cancels the tool.
      if (textEscapeAction({ awaitingText: textMode, focused: true }) === 'dismiss') {
        event.preventDefault();
        inputRef.current?.blur();
      }
      return;
    }
    // Enter submits the text; an IME-composing Enter is ignored by the shared key
    // rule, so it never commits half a composition.
    handleCommandKey(event, submit);
  }

  const activeOptionId = listOpen && suggestions[highlight] ? commandLineOptionId(suggestions[highlight]) : undefined;

  return {
    textMode,
    textStepKey: textMode ? TEXT_STEP_PROMPT_KEY : null,
    promptLine,
    promptMode,
    promptMessage: prompt?.message ?? null,
    promptKeywords: prompt?.keywords ?? [],
    promptError,
    chooseKeyword: (keyword: string) => sendPromptAnswer(keyword),
    value: promptMode ? promptDraft : commandLineValue(textMode, shell.command, textDraft),
    placeholder: t(commandLinePlaceholderKey(textMode, promptMode)),
    disabled: commandLineDisabled({ cadReady: shell.cadReady, pending: shell.pending, textMode, promptMode }),
    canSubmit: commandLineCanSubmit(textMode, shell.command, draft.empty, draft.tooLong, promptMode),
    invalid: (textMode && draft.tooLong) || (promptMode && promptError !== null),
    autoComplete: textMode || promptMode ? undefined : 'list',
    expanded: textMode || promptMode ? undefined : listOpen && suggestions.length > 0,
    activeOptionId,
    focused,
    listOpen,
    suggestions,
    highlight,
    setHighlight,
    optionId: commandLineOptionId,
    inputRef,
    // Focus is also the pointer lane's suspension reason: typing must never leave
    // a pressed pointer behind on the drawing surface.
    onFocus: () => { setFocused(true); shell.suspendPointer(true); },
    onBlur: () => { setFocused(false); shell.suspendPointer(false); },
    onChange: (next: string) => {
      // The prompt answer never lands in `shell.command`: the command draft is
      // untouched while the line belongs to the plugin, so an answered (or
      // cancelled) prompt cannot leave a command behind.
      if (promptMode) {
        setPromptDraft(next);
        return;
      }
      if (textMode) {
        setTextDraft(next);
        return;
      }
      setCursor(null);
      shell.setCommand(next);
    },
    onKeyDown,
    submit,
    choose: (id: string) => {
      setCursor(null);
      shell.setCommand(id);
      inputRef.current?.focus();
    },
  };
}
