(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var gear = Array.from(document.querySelectorAll('.sw-headsup__button')).find(function (b) { var t = b.getAttribute('title') || ''; return t === '视图设置' || t === '视图设置（Heads-Up）' || t.indexOf('视图设置') >= 0; });
    box.gear = gear ? (gear.getAttribute('title') || '') : null;
    if (gear) gear.click();
    await sleep(450);
    box.items = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), checked: b.getAttribute('aria-checked'), disabled: !!b.disabled || b.getAttribute('aria-disabled') === 'true' }; });
    return 'r52-a-probe';
  })();
})();
