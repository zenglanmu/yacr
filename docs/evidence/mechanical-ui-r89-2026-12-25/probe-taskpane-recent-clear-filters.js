(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function setInput(input, value) { var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; setter.call(input, value); input.dispatchEvent(new Event('input', { bubbles: true })); }
  return (async function () {
    await sleep(1500);
    var recent = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '最近文件'; });
    if (recent) recent.click();
    await sleep(1500);
    var input = document.querySelector('.sw-taskpane__recent input[type="search"]');
    var pinBtn = document.querySelector('.sw-taskpane__recent-pinned-only');
    box.initialClear = !!document.querySelector('.sw-taskpane__recent-clear-filters');
    if (input) setInput(input, 'r89');
    await sleep(250);
    if (pinBtn && !pinBtn.disabled) pinBtn.click();
    await sleep(300);
    var clear = document.querySelector('.sw-taskpane__recent-clear-filters');
    box.afterFilters = clear ? { title: clear.getAttribute('title') || clear.getAttribute('aria-label'), disabled: !!clear.disabled, icon: !!clear.querySelector('.icon') } : null;
    if (clear && !clear.disabled) clear.click();
    await sleep(350);
    box.query = input ? input.value : null;
    box.pressed = pinBtn ? pinBtn.getAttribute('aria-pressed') : null;
    box.afterClear = !!document.querySelector('.sw-taskpane__recent-clear-filters');
    box.text = document.querySelector('.sw-taskpane__recent').innerText.replace(/\s+/g, ' ').trim().slice(0, 160);
    return 'r89-a-probe';
  })();
})();
