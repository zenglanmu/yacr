// The BIM view templates panel's pure model: validation and command construction.
//
// The host owns the document's view-template store and every refusal; these
// helpers only answer whether the typed template name has a usable shape and
// which command line the panel should dispatch. No DOM, no React, no I/O and
// no local template store.

/** The three actions the panel can dispatch. */
export type ViewTemplateAction = 'SAVE' | 'APPLY' | 'DELETE';

/** Longest template name the host accepts, in characters. */
export const VIEW_TEMPLATE_NAME_MAX_CHARS = 64;
/** The i18n key shown when the template name is unusable. */
export const VIEW_TEMPLATE_INVALID_KEY = 'bim.viewtemplates.invalid';

const ACTIONS: readonly ViewTemplateAction[] = ['SAVE', 'APPLY', 'DELETE'];

/**
 * Normalize one template name: trim the edges, then require 1..=64 characters
 * without control characters (0x00-0x1f, 0x7f-0x9f). Inner spaces and the
 * input's letter case are preserved. A blank or unusable name returns null.
 */
export function normalizedViewTemplateName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > VIEW_TEMPLATE_NAME_MAX_CHARS) return null;
  for (let index = 0; index < trimmed.length; index += 1) {
    const code = trimmed.charCodeAt(index);
    if (code < 0x20 || (code >= 0x7f && code <= 0x9f)) return null;
  }
  return trimmed;
}

/**
 * `VIEWTEMPLATE <action> <name>`, or null for an unusable name or action.
 *
 * The whole trimmed name is the trailing argument (inner spaces are part of
 * it and no quotes are added). The host still owns the authoritative
 * validation and the refusal sentence.
 */
export function viewTemplateCommand(action: ViewTemplateAction, name: string): string | null {
  if (!ACTIONS.includes(action)) return null;
  const normalized = normalizedViewTemplateName(name);
  if (normalized === null) return null;
  return `VIEWTEMPLATE ${action} ${normalized}`;
}

/** The i18n key for an unusable template name, or null when the name is usable. */
export function viewTemplateNameError(name: string): string | null {
  return normalizedViewTemplateName(name) === null ? VIEW_TEMPLATE_INVALID_KEY : null;
}
