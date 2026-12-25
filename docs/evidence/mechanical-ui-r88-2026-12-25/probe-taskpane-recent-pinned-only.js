(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var recent = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '最近文件'; });
    if (recent) recent.click();
    await sleep(1800);
    var btn = document.querySelector('.sw-taskpane__recent-pinned-only');
    box.found = !!btn;
    box.before = btn ? { pressed: btn.getAttribute('aria-pressed'), disabled: !!btn.disabled, title: btn.getAttribute('title') || btn.getAttribute('aria-label') } : null;
    if (btn && !btn.disabled) btn.click();
    await sleep(350);
    box.after = btn ? { pressed: btn.getAttribute('aria-pressed'), active: btn.classList.contains('is-active') } : null;
    box.text = document.querySelector('.sw-taskpane__recent') ? document.querySelector('.sw-taskpane__recent').innerText.replace(/\s+/g, ' ').trim().slice(0, 160) : null;
    return 'r88-b-probe';
  })();
})();
