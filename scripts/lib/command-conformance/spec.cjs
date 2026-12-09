'use strict';

/*
 * Load and validate the command-conformance specs.
 *
 * A spec is data: the official reference, the prompts/behaviours it requires,
 * and one runnable `check` per requirement. Validation is deliberately strict
 * (a malformed spec must fail loudly instead of silently shrinking the run) and
 * runs without Playwright, so `--list` and the static contract test work on a
 * bare checkout.
 */

const fs = require('node:fs');
const path = require('node:path');

const { CHECK_KINDS, SPEC_DIR } = require('./config.cjs');

function fail(file, message) {
  throw new Error(`${file}: ${message}`);
}

function validateRequirement(file, requirement, seen) {
  if (!requirement || typeof requirement !== 'object' || Array.isArray(requirement)) {
    fail(file, 'every requirement must be an object');
  }
  for (const key of ['id', 'title', 'doc', 'check']) {
    if (typeof requirement[key] !== 'string' && key !== 'check') {
      fail(file, `requirement.${key} must be a string`);
    }
  }
  if (requirement.check === null || typeof requirement.check !== 'object' || Array.isArray(requirement.check)) {
    fail(file, `requirement ${requirement.id}: check must be an object`);
  }
  if (typeof requirement.check.kind !== 'string' || !CHECK_KINDS.includes(requirement.check.kind)) {
    fail(file, `requirement ${requirement.id}: unknown check kind ${String(requirement.check.kind)}`);
  }
  if (seen.has(requirement.id)) fail(file, `duplicate requirement id ${requirement.id}`);
  seen.add(requirement.id);
}

function validateSpec(file, spec) {
  if (!spec || typeof spec !== 'object' || Array.isArray(spec)) fail(file, 'spec must be an object');
  if (typeof spec.id !== 'string' || spec.id.length === 0) fail(file, 'spec.id must be a non-empty string');
  if (typeof spec.displayName !== 'string' || spec.displayName.length === 0) {
    fail(file, 'spec.displayName must be a non-empty string');
  }
  if (spec.official === null || typeof spec.official !== 'object') fail(file, 'spec.official must be an object');
  if (typeof spec.official.url !== 'string' || !spec.official.url.startsWith('https://help.autodesk.com/')) {
    fail(file, 'spec.official.url must be an Autodesk help URL');
  }
  if (!Array.isArray(spec.requirements) || spec.requirements.length === 0) {
    fail(file, 'spec.requirements must be a non-empty array');
  }
  const seen = new Set();
  for (const requirement of spec.requirements) validateRequirement(file, requirement, seen);
}

function readSpecFile(file) {
  let parsed;
  try {
    parsed = JSON.parse(fs.readFileSync(file, 'utf8'));
  } catch (error) {
    fail(file, `not valid JSON: ${error.message}`);
  }
  validateSpec(file, parsed);
  return { ...parsed, file };
}

/** All specs in the repository, ordered by id. */
function loadAllSpecs() {
  if (!fs.existsSync(SPEC_DIR)) throw new Error(`spec directory is missing: ${SPEC_DIR}`);
  const files = fs.readdirSync(SPEC_DIR)
    .filter(name => name.endsWith('.json'))
    .sort()
    .map(name => path.join(SPEC_DIR, name));
  if (files.length === 0) throw new Error(`no JSON specs in ${SPEC_DIR}`);
  return files.map(readSpecFile).sort((a, b) => a.id.localeCompare(b.id));
}

/** The specs named by `ids` (case-insensitive), or every spec when `ids` is empty. */
function loadSpecs(ids) {
  const all = loadAllSpecs();
  if (!ids || ids.length === 0) return all;
  const wanted = new Set(ids.map(id => id.trim().toUpperCase()).filter(Boolean));
  const selected = all.filter(spec => wanted.has(spec.id.toUpperCase()));
  const missing = [...wanted].filter(id => !selected.some(spec => spec.id.toUpperCase() === id));
  if (missing.length > 0) throw new Error(`unknown spec id(s): ${missing.join(', ')}`);
  return selected;
}

module.exports = { loadSpecs, loadAllSpecs, validateSpec };
