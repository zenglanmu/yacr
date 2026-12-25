(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var b = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (x) { return x.textContent.trim() === '视图'; });
    if (b) b.click();
    await sleep(250);
    var row = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '显示'; });
    var btn = row ? row.closest('button') : null;
    if (btn) btn.click();
    await sleep(350);
    box.checked = Array.from(document.querySelectorAll('.ribbon-menu__row')).filter(function (r) { return r.getAttribute('role') === 'menuitemcheckbox'; }).map(function (r) { return { text: (r.querySelector('.ribbon-menu__label') || {}).textContent || '', checked: r.getAttribute('aria-checked') }; });
    return 'r26-b-probe';
  })();
})();
