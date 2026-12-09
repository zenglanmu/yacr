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
  lines.push('> Android are **NOT RUN** by this harness.');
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
    lines.push(`Official reference: <${spec.official.url}>  `);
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

module.exports = { writeReport, renderMarkdown, summarize, count };
