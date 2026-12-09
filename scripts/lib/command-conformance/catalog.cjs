'use strict';

/*
 * The full official-command catalog (`docs/command-conformance/catalog.json`).
 *
 * It is generated from the repository's single coverage document and the
 * frontend's chrome-local selector table. The runner turns each entry into a
 * one-requirement synthetic spec so every official command has a recorded
 * smoke result, not only the hand-written deep specs.
 */

const fs = require('node:fs');

const { CATALOG_PATH } = require('./config.cjs');

function loadCatalog() {
  if (!fs.existsSync(CATALOG_PATH)) {
    throw new Error(`command catalog is missing: ${CATALOG_PATH} (run python3 scripts/build-command-conformance-catalog.py)`);
  }
  let parsed;
  try {
    parsed = JSON.parse(fs.readFileSync(CATALOG_PATH, 'utf8'));
  } catch (error) {
    throw new Error(`${CATALOG_PATH}: not valid JSON: ${error.message}`);
  }
  if (!Array.isArray(parsed.commands) || parsed.commands.length === 0) {
    throw new Error(`${CATALOG_PATH}: commands must be a non-empty array`);
  }
  if (parsed.count !== parsed.commands.length) {
    throw new Error(`${CATALOG_PATH}: count ${parsed.count} does not match ${parsed.commands.length} rows`);
  }
  const seen = new Set();
  for (const command of parsed.commands) {
    if (typeof command.id !== 'string' || command.id.length === 0) throw new Error(`${CATALOG_PATH}: row without id`);
    const key = command.id.toUpperCase();
    if (seen.has(key)) throw new Error(`${CATALOG_PATH}: duplicate command ${command.id}`);
    seen.add(key);
    if (!['complete', 'partial', 'same-name'].includes(command.status)) {
      throw new Error(`${CATALOG_PATH}: ${command.id}: unknown status ${command.status}`);
    }
  }
  return parsed;
}

function selectCatalog(catalog, options) {
  let rows = catalog.commands;
  if (options.status && options.status.length > 0) {
    const wanted = new Set(options.status);
    rows = rows.filter(row => wanted.has(row.status));
  }
  if (options.chromeLocal === true) rows = rows.filter(row => row.chromeLocal);
  if (options.router === true) rows = rows.filter(row => !row.chromeLocal);
  const offset = Number.isInteger(options.offset) && options.offset > 0 ? options.offset : 0;
  if (offset > 0) rows = rows.slice(offset);
  if (Number.isInteger(options.limit) && options.limit > 0) rows = rows.slice(0, options.limit);
  return rows;
}

function syntheticSpecs(rows) {
  return rows.map(row => ({
    id: row.id,
    displayName: row.id,
    official: {
      url: row.officialUrl,
      title: `${row.id} (official command index)`,
      version: 'AutoCAD 2024 (CHS)',
      retrieved: '2026-11-06',
    },
    catalog: {
      status: row.status,
      projectStatus: row.projectStatus,
      officialDescription: row.officialDescription,
      projectNote: row.projectNote,
      chromeLocal: row.chromeLocal,
    },
    requirements: [{
      id: `${row.id.toLowerCase()}.smoke`,
      title: row.chromeLocal
        ? 'The chrome-local selector is offered and reports no unsupported command'
        : `The official command name is routed (${row.projectStatus})`,
      doc: row.officialDescription,
      check: {
        kind: row.chromeLocal ? 'chrome-smoke' : 'router-smoke',
        command: row.id,
        expected: row.expected,
        projectStatus: row.projectStatus,
      },
    }],
  }));
}

module.exports = { loadCatalog, selectCatalog, syntheticSpecs };
