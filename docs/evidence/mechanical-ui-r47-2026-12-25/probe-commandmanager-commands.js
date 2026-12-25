(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var tab = document.querySelector('.ribbon-tab');
    if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 200, clientY: 180 }));
    await sleep(300);
    box.menu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return b.textContent.trim(); });
    var cust = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf('自定义 CommandManager') >= 0; });
    box.foundCust = !!cust;
    if (cust) cust.click();
    await sleep(500);
    box.dialog = !!document.querySelector('.cm-customize');
    box.tabs = Array.from(document.querySelectorAll('.cm-customize__tabs [role="tab"]')).map(function (b) { return { text: b.textContent.trim(), selected: b.getAttribute('aria-selected') }; });
    var commands = Array.from(document.querySelectorAll('.cm-customize__tabs [role="tab"]')).find(function (b) { return b.textContent.trim() === '命令'; });
    if (commands) commands.click();
    await sleep(400);
    var input = document.querySelector('.cm-customize__search input');
    if (input) {
      var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
      setter.call(input, 'LINE');
      input.dispatchEvent(new Event('input', { bubbles: true }));
      await sleep(350);
    }
    box.rows = Array.from(document.querySelectorAll('.cm-customize__command')).map(function (b) { return (b.querySelector('.cm-customize__command-label') || {}).textContent || ''; });
    return 'r47-a-probe';
  })();
})();
