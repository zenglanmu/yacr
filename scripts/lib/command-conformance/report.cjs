'use strict';

/*
 * Render the machine report and the human status page.
 *
 * The JSON is the durable result (`status.json`); the Markdown page is the
 * human-readable view checked into `docs/command-conformance/status.md`. Both
 * carry the same evidence and the same explicit "not acceptance" boundary.
 */

const fs = require('node:fs');
const path = require('node:path');

function count(spec) {
  const summary = { total: spec.requirements.length, pass: 0, fail: 0, blocked: 0 };
  for (const requirement of spec.requirements) summary[requirement.status] += 1;
  summary.verdict = summary.fail === 0 && summary.blocked === 0
    ? 'pass'
    : summary.pass === 0 ? 'fail' : 'partial';
  return summary;
}

function summarize(report) {
  return {
    generatedAt: report.generatedAt,
    commit: report.commit,
    carrier: report.carrier,
    screenshotContract: report.screenshotContract,
    rendering: report.rendering,
    commands: report.specs.map(spec => ({
      id: spec.id,
      displayName: spec.displayName,
      officialUrl: spec.official.url,
      ...count(spec),
    })),
  };
}

function summarizeCatalog(rows) {
  const summary = { total: rows.length, pass: 0, fail: 0, blocked: 0, byStatus: {} };
  for (const row of rows) {
    summary[row.status] += 1;
    const key = row.projectStatus ?? 'unknown';
    const bucket = summary.byStatus[key] ?? (summary.byStatus[key] = { total: 0, pass: 0, fail: 0, blocked: 0 });
    bucket.total += 1;
    bucket[row.status] += 1;
  }
  return summary;
}

function renderCatalogMarkdown(report) {
  const rows = report.catalog ?? [];
  const summary = summarizeCatalog(rows);
  const lines = [];
  lines.push('# Command catalog smoke status');
  lines.push('');
  lines.push('> **Generated file.** Regenerate with `node scripts/command-conformance.cjs --catalog --update-status`.');
  lines.push('> This is the **full official-command smoke** profile: every name in the 981-command index');
  lines.push('> is checked either through the shared router (`shell_command`) or, for a chrome-local');
  lines.push('> selector, through the real command line. It proves the name is routed/refused by the');
  lines.push('> declared path, **not** that the command is behaviourally complete. The deep checks for');
  lines.push('> LINE/CIRCLE and later specs live in `status.md`.');
  lines.push('>');
  lines.push('> Native Wayland/Windows/macOS/Android, a real GPU and a real vendor file are **NOT RUN**.');
  lines.push('');
  lines.push(`- Generated: \`${report.generatedAt}\``);
  lines.push(`- Commit: \`${report.commit}\``);
  lines.push(`- Carrier: ${report.carrier}`);
  lines.push(`- Renderer: ${report.rendering}`);
  lines.push(`- Screenshot contract: ${report.screenshotContract}`);
  lines.push('');
  lines.push('## Summary');
  lines.push('');
  const meta = report.catalogMeta ?? {};
  const deep = Array.isArray(meta.deep) && meta.deep.length > 0 ? meta.deep.join(', ') : 'none';
  lines.push(`Official index: **${meta.officialCount ?? summary.total}** · smoke rows: **${summary.total}** · deep specs excluded: ${deep}`);
  lines.push('');
  lines.push(`Smoke: PASS **${summary.pass}** · FAIL **${summary.fail}** · BLOCKED **${summary.blocked}**`);
  lines.push('');
  lines.push('| Declared status | Commands | PASS | FAIL | BLOCKED |');
  lines.push('| --- | ---: | ---: | ---: | ---: |');
  for (const [status, bucket] of Object.entries(summary.byStatus)) {
    lines.push(`| ${inline(status)} | ${bucket.total} | ${bucket.pass} | ${bucket.fail} | ${bucket.blocked} |`);
  }
  lines.push('');
  const failures = rows.filter(row => row.status !== 'pass');
  if (failures.length === 0) {
    lines.push('## Failures and blocked measurements');
    lines.push('');
    lines.push('None in this run.');
  } else {
    lines.push('## Failures and blocked measurements');
    lines.push('');
    lines.push('| Status | Command | Declared status | Mode | Detail |');
    lines.push('| --- | --- | --- | --- | --- |');
    for (const row of failures) {
      const detail = row.status === 'blocked'
        ? (row.error ?? 'harness could not measure')
        : (row.observed?.error ?? row.observed?.answer ?? JSON.stringify(row.observed ?? {}));
      lines.push(`| ${statusMark(row.status)} | \`${row.id}\` | ${inline(row.projectStatus ?? 'unknown')} | ${inline(row.observed?.mode ?? '')} | ${inline(String(detail)).slice(0, 500)} |`);
    }
  }
  lines.push('');
  lines.push('## Scope');
  lines.push('');
  lines.push('- `router-smoke` calls the session\'s own `shell_command` after a `CANCEL` + `NEW`; an');
  lines.push('  accepted answer or a session-side named refusal both prove the name is routed. A');
  lines.push('  `unsupported-runtime: cad_command` refusal means the name is not in the vocabulary.');
  lines.push('- `chrome-smoke` types the word through `#cad-command` and requires its exact completion');
  lines.push('  row; it records the active tool, entity delta and visible alerts.');
  lines.push('- File dialogs, native platform panels, dialogs that need a human and real vendor files are');
  lines.push('  outside this profile. A pass is a route check, never a visual/behavioural acceptance.');
  lines.push('');
  lines.push('The full row set (all 981 commands, not only the non-pass rows) is in `catalog-status.json`.');
  lines.push('');
  return `${lines.join('\n')}\n`;
}

function writeCatalogReport(report, jsonPath, markdownPath) {
  const rows = report.catalog ?? [];
  if (rows.length === 0) return null;
  const summary = summarizeCatalog(rows);
  if (jsonPath) {
    fs.mkdirSync(path.dirname(jsonPath), { recursive: true });
    fs.writeFileSync(jsonPath, `${JSON.stringify({
      generatedAt: report.generatedAt,
      commit: report.commit,
      carrier: report.carrier,
      screenshotContract: report.screenshotContract,
      rendering: report.rendering,
      catalogMeta: report.catalogMeta ?? null,
      summary,
      catalog: rows,
    }, null, 2)}\n`);
  }
  if (markdownPath) {
    fs.mkdirSync(path.dirname(markdownPath), { recursive: true });
    fs.writeFileSync(markdownPath, renderCatalogMarkdown(report));
  }
  return summary;
}
function fence(text, language = 'json') {
  return `\`\`\`${language}\n${text}\n\`\`\``;
}

function inline(value) {
  return String(value).replace(/\|/g, '\\|').replace(/\n/g, ' ');
}

function statusMark(status) {
  return status === 'pass' ? 'PASS' : status === 'fail' ? 'FAIL' : 'BLOCKED';
}

function renderMarkdown(report) {
  const summary = summarize(report);
  const lines = [];
  lines.push('# Command conformance status');
  lines.push('');
  lines.push('> **Generated file.** Regenerate with `node scripts/command-conformance.cjs --update-status`.');
  lines.push('> This is behaviour-level verification against the official command reference, not an acceptance');
  lines.push('> of a platform or a GPU. It starts a fresh document for every requirement and drives the real');
  lines.push('> chrome on the `dom-canvas` carrier. The run below used software rasterisation; colour and');
  lines.push('> geometry are pixel evidence from that software renderer only. Native Wayland/Windows/macOS/');
  lines.push('> Android are **NOT RUN** by this harness. The full 981-name route smoke is in');
  lines.push('> `catalog-status.md`; the deep specs here are the behaviour-level checks.');
  lines.push('');
  lines.push(`- Generated: \`${summary.generatedAt}\``);
  lines.push(`- Commit: \`${summary.commit}\``);
  lines.push(`- Carrier: ${summary.carrier}`);
  lines.push(`- Renderer: ${summary.rendering}`);
  lines.push(`- Screenshot contract: ${summary.screenshotContract}`);
  lines.push('');
  lines.push('## Summary');
  lines.push('');
  lines.push('| Command | Official reference | Pass | Fail | Blocked | Verdict |');
  lines.push('| --- | --- | ---: | ---: | ---: | --- |');
  for (const command of summary.commands) {
    lines.push(`| ${command.displayName} | <${command.officialUrl}> | ${command.pass} | ${command.fail} | ${command.blocked} | ${command.verdict.toUpperCase()} |`);
  }
  lines.push('');
  for (const spec of report.specs) {
    const totals = count(spec);
    lines.push(`## ${spec.displayName}`);
    lines.push('');
    lines.push(`Official reference: <${spec.official.url}>`);
    lines.push('');
    lines.push(`Retrieved: ${spec.official.retrieved ?? 'unknown'} · ${totals.pass}/${totals.total} pass · ${totals.fail} gap(s) · ${totals.blocked} blocked`);
    lines.push('');
    lines.push('| Status | Requirement | Official-document basis | Observed |');
    lines.push('| --- | --- | --- | --- |');
    for (const requirement of spec.requirements) {
      const observed = requirement.status === 'blocked'
        ? (requirement.error ?? 'harness could not measure this requirement')
        : JSON.stringify(requirement.observed ?? {});
      const text = inline(observed);
      const shown = text.length > 420 ? `${text.slice(0, 417)}...` : text;
      lines.push(
        `| ${statusMark(requirement.status)} | \`${requirement.id}\` ${inline(requirement.title)} | ${inline(requirement.doc)} | ${shown} |`,
      );
    }
    lines.push('');
    const gaps = spec.requirements.filter(requirement => requirement.status !== 'pass');
    if (gaps.length > 0) {
      lines.push('### Gaps and blocked measurements');
      lines.push('');
      for (const requirement of gaps) {
        lines.push(`#### ${statusMark(requirement.status)} \`${requirement.id}\` — ${requirement.title}`);
        lines.push('');
        lines.push(`Official-document basis: ${requirement.doc}`);
        lines.push('');
        lines.push('Expected:');
        lines.push(fence(JSON.stringify(requirement.expected ?? null, null, 2)));
        if (requirement.status === 'blocked') {
          lines.push('Harness error:');
          lines.push(fence(requirement.error ?? 'unknown'));
        } else {
          lines.push('Observed:');
          lines.push(fence(JSON.stringify(requirement.observed ?? null, null, 2)));
        }
        if (requirement.evidence) {
          const files = Object.values(requirement.evidence).filter(Boolean);
          if (files.length > 0) {
            lines.push('Evidence:');
            for (const file of files) lines.push(`- \`${file}\``);
            lines.push('');
          }
        }
      }
    }
  }
  lines.push('## How to run');
  lines.push('');
  lines.push('```bash');
  lines.push('# build the browser bundle once');
  lines.push('bash scripts/build-web-ui.sh');
  lines.push('# install Playwright outside the repo; point NODE_PATH at it');
  lines.push('(cd /tmp/opencode/pw && npm i playwright@1.64.1)');
  lines.push('NODE_PATH=/tmp/opencode/pw/node_modules \\');
  lines.push('  node scripts/command-conformance.cjs --update-status --verbose');
  lines.push('```');
  lines.push('');
  lines.push('Exit code `0` means every selected requirement passed, `1` means at least one gap was');
  lines.push('measured, and `2` means the harness itself could not run. A gap is a real finding, never a');
  lines.push('skipped test.');
  lines.push('');
  return `${lines.join('\n')}\n`;
}

function writeReport(report, jsonPath, markdownPath) {
  const summary = summarize(report);
  const json = { ...report, summary: summary.commands };
  if (jsonPath) {
    fs.mkdirSync(path.dirname(jsonPath), { recursive: true });
    fs.writeFileSync(jsonPath, `${JSON.stringify(json, null, 2)}\n`);
  }
  if (markdownPath) {
    fs.mkdirSync(path.dirname(markdownPath), { recursive: true });
    fs.writeFileSync(markdownPath, renderMarkdown(report));
  }
  return summary;
}

module.exports = {
  writeReport,
  renderMarkdown,
  summarize,
  count,
  writeCatalogReport,
  renderCatalogMarkdown,
  summarizeCatalog,
};
