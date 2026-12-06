/** The parser for the one typed-argument form a selector accepts. */
export interface ArgumentSpec {
  readonly parse: (argument: string) => boolean;
  /**
   * Whether the typed form is the **only** form: a bare selector is then not a
   * command at all. `ATTOUT`/`ATTIN` are this shape — the host's bare fallback is
   * the Wave-5 named refusal, so admission answers the shared
   * `command.unsupported` before IPC instead of forwarding a line that can only
   * be refused. Every other selector keeps its name-only funnel.
   */
  readonly requiresArgument?: boolean;
}
