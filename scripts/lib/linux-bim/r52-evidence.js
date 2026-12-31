/*
 * Round-52 UI evidence probe: assembly panel create-view action.
 */
return (async function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  var internals = window.__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function') { box.failed = 'no-tauri-internals'; return 'no-tauri-internals'; }
  function invoke(command, args) { return internals.invoke(command, args || {}); }
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  async function status() { return invoke('cad_status'); }
  async function waitFor(predicate, label, timeout) {
    var started = Date.now(); var last = null;
    while (Date.now() - started < (timeout || 15000)) { last = await status(); if (predicate(last)) return last; await sleep(150); }
    return last;
  }
  box.commands = [];
  async function run(command) {
    try { var ack = await invoke('cad_command', { command: command }); box.commands.push({ command: command, ack: String(JSON.stringify(ack)).slice(0, 100) }); }
    catch (error) { box.commands.push({ command: command, error: String(error).slice(0, 200) }); }
  }
  function reveal(el) { if (el && typeof el.scrollIntoView === 'function') el.scrollIntoView({ block: 'center' }); }
  await waitFor(function (s) { return typeof s.documentLabel === 'string' && s.documentLabel.length > 0; }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  await run('SELECTALL');
  await run('ERASE');
  await sleep(500);
  await run('MULLION 0 0 0 2 0.5 0.5 Post');
  await run('MULLION 2 0 0 2 0.5 0.5 Beam');
  await sleep(700);
  await run('SELECTALL');
  await run('ASSEMBLY Demo');
  await sleep(900);
  var details = Array.from(document.querySelectorAll('details.bim-dock__more-panel'));
  var target = details.find(function (el) { var s = el.querySelector('summary'); return s && (s.textContent || '').trim() === '装配'; });
  box.moreFound = target !== undefined;
  if (target) { var sm = target.querySelector('summary'); if (sm) sm.click(); }
  await sleep(900);
  var panel = document.querySelector('.bim-assembly');
  box.panelPresent = panel !== null;
  box.panelText = panel ? (panel.textContent || '').trim().slice(0, 220) : null;
  var viewBtn = panel ? panel.querySelector('.bim-assembly__view') : null;
  box.viewButtonPresent = viewBtn !== null;
  box.viewButtonTitle = viewBtn ? viewBtn.getAttribute('title') : null;
  box.viewButtonText = viewBtn ? (viewBtn.textContent || '').trim() : null;
  if (viewBtn) { viewBtn.click(); await sleep(1200); }
  var st = await status();
  box.error = st.error || null;
  box.revision = st.revision;
  reveal(panel);
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
