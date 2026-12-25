(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var eye = Array.from(document.querySelectorAll('.sw-headsup__button')).find(function (b) { return b.getAttribute('title') === '隐藏/显示'; });
    box.eye = !!eye;
    if (eye) eye.click();
    await sleep(350);
    box.items = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), disabled: b.disabled || b.getAttribute('aria-disabled') === 'true', icon: !!b.querySelector('.context-menu__icon') }; });
    return 'r43-a-probe';
  })();
})();
