'use strict';

/*
 * Markdown/JSON reporting for the native Wayland deep-check lane.
 *
 * The report must be honest about the input path: the native host, native CAD
 * session and React chrome are real, but the pointer/keyboard events are
 * synthetic DOM/IPC events from `YACR_PROBE_CAD_SCRIPT_FILE`, not a real mouse.
 */

function counts(spec) {
  const summary = { total: spec.requirements.length, pass: 0, fail: 0, blocked: 0 };
  for (const requirement of spec.requirements) summary[requirement.status] += 1;
  summary.verdict = summary.fail === 0 && summary.blocked === 0
    ? 'pass'
    : summary.pass === 0 ? 'fail' : 'partial';
  return summary;
}

function inline(value) {
  return String(value).replace(/\|/g, '\\|').replace(/\n/g, ' ');
}

function renderNativeMarkdown(report) {
  const lines = [];
  lines.push('# Native Wayland command conformance');
  lines.push('');
  lines.push('> **Generated file.** Regenerate with `node scripts/command-conformance-native.cjs --update-status`.');
  lines.push('> Real native Wayland host: Tauri/WebKitGTK shell + native `native-below` CAD session. The');
  lines.push('> scenario is evaluated by the app\'s own `YACR_PROBE_CAD_SCRIPT_FILE` evidence driver and');
  lines.push('> calls the production `cad_command`/`cad_status`/pointer-event paths. The pointer and key');
  lines.push('> events are **synthetic DOM/IPC events, not a real mouse**. No system screenshot tool is used.');
  lines.push('>');
  lines.push('> Only Linux Wayland is covered. Windows, macOS and Android are **NOT RUN**.');
  lines.push('');
  lines.push(`- Generated: \`${report.generatedAt}\``);
  lines.push(`- Carrier: ${report.carrier}`);
  lines.push(`- Input: ${report.input}`);
  lines.push(`- Binary: \`${report.binary}\``);
  lines.push(`- Fixture: \`${report.fixture}\``);
  lines.push('');
  lines.push('## Summary');
  lines.push('');
  lines.push('| Command | Official reference | Pass | Fail | Blocked | Verdict |');
  lines.push('| --- | --- | ---: | ---: | ---: | --- |');
  for (const spec of report.specs) {
    const summary = counts(spec);
    lines.push(`| ${spec.displayName} | <${spec.official.url}> | ${summary.pass} | ${summary.fail} | ${summary.blocked} | ${summary.verdict.toUpperCase()} |`);
  }
  lines.push('');
  for (const spec of report.specs) {
    const summary = counts(spec);
    lines.push(`## ${spec.displayName}`);
    lines.push('');
    lines.push(`Official reference: <${spec.official.url}>`);
    lines.push('');
    const exit = spec.exitCode === null ? 'stopped after read-back' : `\`${spec.exitCode}\``;
    lines.push(`Exit: ${exit} · ${summary.pass}/${summary.total} pass · ${summary.fail} gap(s) · ${summary.blocked} blocked`);
    lines.push('');
    lines.push('| Status | Check | Assertions |');
    lines.push('| --- | --- | --- |');
    for (const requirement of spec.requirements) {
      const observed = requirement.status === 'blocked'
        ? (requirement.error ?? 'no read-back')
        : JSON.stringify(requirement.checks ?? requirement.assert ?? {});
      lines.push(`| ${requirement.status.toUpperCase()} | \`${requirement.id}\` | ${inline(observed).slice(0, 420)} |`);
    }
    lines.push('');
    const gaps = spec.requirements.filter(requirement => requirement.status !== 'pass');
    if (gaps.length > 0) {
      lines.push('### Gaps');
      lines.push('');
      for (const requirement of gaps) {
        lines.push(`#### ${requirement.status.toUpperCase()} \`${requirement.id}\``);
        lines.push('');
        if (requirement.error) {
          lines.push('```');
          lines.push(requirement.error);
          lines.push('```');
        } else {
          lines.push('```json');
          lines.push(JSON.stringify({ assert: requirement.assert, checks: requirement.checks }, null, 2));
          lines.push('```');
        }
        lines.push('');
      }
    }
  }
  lines.push('## Scope');
  lines.push('');
  lines.push('- The app is launched under `GDK_BACKEND=wayland` with the `native-below` carrier; an');
  lines.push('  X11/XWayland carrier is never substituted.');
  lines.push('- Pointer clicks are `PointerEvent` dispatches on `.native-input`; commands are typed into');
  lines.push('  the production `#cad-command` input. These are synthetic inputs, not OS-level events.');
  lines.push('- The harness reads the host\'s own `cad_status` after every assertion; it does not invent');
  lines.push('  an outcome. A crash or missing read-back is `BLOCKED`, never a pass.');
  lines.push('- The catalog route smoke and the web deep specs are separate: see `catalog-status.md` and');
  lines.push('  `status.md`.');
  lines.push('');
  return `${lines.join('\n')}\n`;
}

module.exports = { renderNativeMarkdown };
