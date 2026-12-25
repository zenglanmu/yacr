(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var recent = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '最近文件'; });
    box.entry = !!recent;
    if (recent) recent.click();
    await sleep(700);
    var btn = document.querySelector('.sw-taskpane__recent-refresh');
    box.refresh = btn ? { title: btn.getAttribute('title') || btn.getAttribute('aria-label'), disabled: !!btn.disabled, icon: !!btn.querySelector('.icon') } : null;
    if (btn && !btn.disabled) btn.click();
    await sleep(800);
    box.after = document.querySelector('.sw-taskpane__recent') ? document.querySelector('.sw-taskpane__recent').innerText.replace(/\s+/g, ' ').trim().slice(0, 200) : null;
    return 'r82-a-probe';
  })();
})();
