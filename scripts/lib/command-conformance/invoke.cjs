'use strict';

/*
 * The session-invoke helpers shared by the workflow checks: one adapter around
 * the live session's own `invoke` export and the `cad_layers` read built on it.
 * Kept out of `checks.cjs` so the check table stays under the code-size gate.
 */

async function invokeSession(page, command, args) {
  return page.evaluate(async ({ command, args }) => {
    const module = window.__YACR_CANVAS_MODULE__;
    if (!module || typeof module.invoke !== 'function') {
      return { ok: false, error: 'the session has no invoke export' };
    }
    try {
      const raw = await module.invoke(command, JSON.stringify(args ?? {}));
      const answer = typeof raw === 'string' ? JSON.parse(raw) : raw;
      if (answer && answer.ok === false) {
        return { ok: false, error: String(answer.error ?? 'the session refused without a reason') };
      }
      return {
        ok: true,
        value: answer && Object.prototype.hasOwnProperty.call(answer, 'value') ? answer.value : answer,
      };
    } catch (error) {
      return { ok: false, error: String(error) };
    }
  }, { command, args: args ?? {} });
}

/// Read the layer projection (`cad_layers`). The answer is the session's own
/// rows; a missing document or a refused read is an explicit error, never an
/// empty layer list.
async function readLayers(page) {
  const result = await invokeSession(page, 'cad_layers', {});
  if (!result.ok) return { ok: false, error: result.error ?? null };
  const value = result.value;
  const layers = Array.isArray(value?.layers) ? value.layers : null;
  if (layers === null) return { ok: false, error: 'cad_layers returned no layers array' };
  return { ok: true, layers, active: value.active ?? null };
}

//
/// The `expectLayerCount` / `expectLayers` assertions over one `cad_layers`
/// read. A missing row fails the named expectation instead of being skipped.
function layerAssertions(check, layersAfter) {
  const checks = [];
  if (check.expectLayerCount !== undefined) {
    checks.push(Array.isArray(layersAfter) && layersAfter.length === check.expectLayerCount);
  }
  for (const name of check.expectLayerAbsent ?? []) {
    checks.push(Array.isArray(layersAfter) && !layersAfter.some(layer => layer.name === name));
  }
  for (const [name, expected] of Object.entries(check.expectLayers ?? {})) {
    const row = Array.isArray(layersAfter)
      ? layersAfter.find(layer => layer.name === name) ?? null
      : null;
    if (row === null) {
      checks.push(false);
      continue;
    }
    for (const [key, value] of Object.entries(expected ?? {})) {
      checks.push(JSON.stringify(row[key]) === JSON.stringify(value));
    }
  }
  return checks;
}

/// Read the session settings projection (`cad_settings`).
async function readSettings(page) {
  const result = await invokeSession(page, 'cad_settings', {});
  if (!result.ok) return { ok: false, error: result.error ?? null };
  const value = result.value;
  return { ok: true, settings: value && typeof value === 'object' ? value : null };
}

/// The `expectSettings` assertions over one `cad_settings` read.
function settingsAssertions(check, settingsAfter) {
  const checks = [];
  for (const [key, value] of Object.entries(check.expectSettings ?? {})) {
    checks.push(settingsAfter !== null
      && JSON.stringify(settingsAfter[key]) === JSON.stringify(value));
  }
  return checks;
}

const settingsOrNull = async (page, observed) => {
  const read = await readSettings(page);
  if (read.ok) {
    observed.settings = read.settings;
    return read.settings;
  }
  observed.settingsError = read.error;
  return null;
};

/// Resolve a dotted path on a status-shaped object.
function statusPath(status, path) {
  return path.split('.').reduce((value, key) => (value == null ? undefined : value[key]), status);
}

/// Structural JSON equality for status values.
function sameJson(left, right) {
  return JSON.stringify(left) === JSON.stringify(right);
}

/// Start one named command through the session (used when the command line
/// has no exact completion row) and report whether it was admitted.
async function startCommandSession(page, command) {
  const result = await invokeSession(page, 'cad_command', { command });
  return { ok: result.ok && result.value?.accepted === true, error: result.error ?? null };
}

module.exports = {
  invokeSession,
  readLayers,
  layerAssertions,
  readSettings,
  readSettingsOrNull: settingsOrNull,
  settingsAssertions,
  statusPath,
  sameJson,
  startCommandSession,
};
