(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  return (async function () {
    await sleep(1400);
    var firstTab = document.querySelector('.ribbon-tab');
    if (firstTab) firstTab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 120 }));
    await sleep(350);
    var customize = Array.from(document.querySelectorAll('.context-menu__label'))
      .filter(function (l) { return l.textContent.trim().indexOf('自定义 CommandManager') >= 0; })[0];
    if (customize) customize.closest('button').click();
    await sleep(500);
    var newTab = document.querySelector('.cm-customize__new-tab');
    if (newTab) newTab.click();
    await sleep(500);
    var nameInput = document.querySelector('.cm-customize__name-input');
    if (nameInput) { setInput(nameInput, '我的工具'); await sleep(200); }
    var rename = document.querySelector('.cm-customize__rename');
    if (rename) rename.click();
    await sleep(500);
    var tab = Array.from(document.querySelectorAll('.cm-customize__tab'))
      .filter(function (t) { return t.textContent.trim().indexOf('命令') >= 0; })[0];
    if (tab) tab.click();
    await sleep(400);
    function addCommand(name) {
      var add = Array.from(document.querySelectorAll('button'))
        .filter(function (b) { return (b.getAttribute('aria-label') || '') === '添加到页签 ' + name; })[0];
      if (add) add.click();
      return !!add;
    }
    box.addedLine = addCommand('直线'); await sleep(400);
    box.addedRect = addCommand('矩形'); await sleep(400);
    function rows() {
      return Array.from(document.querySelectorAll('.cm-customize__custom-additions .cm-customize__added-row'))
        .map(function (r) { return r.getAttribute('data-added-command') || r.textContent.trim().slice(0, 20); });
    }
    box.before = rows();
    var down = Array.from(document.querySelectorAll('.cm-customize__custom-additions button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '').indexOf('下移 直线') >= 0; })[0];
    box.downButton = !!down;
    if (down) down.click();
    await sleep(500);
    box.after = rows();
    var close = Array.from(document.querySelectorAll('.cm-customize__backdrop button'))
      .filter(function (b) { return b.textContent.trim() === '关闭' || (b.getAttribute('aria-label') || '') === '关闭'; })[0];
    if (close) close.click();
    await sleep(500);
    var custom = Array.from(document.querySelectorAll('.ribbon-tab'))
      .filter(function (t) { return t.textContent.trim() === '我的工具'; })[0];
    if (custom) { custom.click(); await sleep(400); }
    box.buttons = Array.from(document.querySelectorAll('button.ribbon-button')).map(function (b) { return b.getAttribute('aria-label') || b.textContent.trim(); });
    return 'customtabreorder-probe';
  })();
})();
