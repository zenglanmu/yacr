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
    if (firstTab) {
      firstTab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 120 }));
    }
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
    var select = document.querySelector('#cm-customize-target-tab');
    box.targetDefault = select ? select.options[select.selectedIndex].textContent.trim() : null;
    var add = Array.from(document.querySelectorAll('button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '添加到页签 直线'; })[0];
    box.addButton = !!add;
    if (add) add.click();
    await sleep(500);
    var rows = function () {
      return Array.from(document.querySelectorAll('.cm-customize__custom-additions .cm-customize__added-row'))
        .map(function (r) { return r.textContent.trim().slice(0, 30); });
    };
    box.rowsAfterAdd = rows();
    var remove = document.querySelector('.cm-customize__custom-additions .cm-customize__remove')
      || Array.from(document.querySelectorAll('.cm-customize__custom-additions button')).filter(function (b) { return b.textContent.trim() === '移除'; })[0];
    box.removeButton = !!remove;
    if (remove) remove.click();
    await sleep(500);
    box.rowsAfterRemove = rows();
    var close = Array.from(document.querySelectorAll('.cm-customize__backdrop button'))
      .filter(function (b) { return b.textContent.trim() === '关闭' || (b.getAttribute('aria-label') || '') === '关闭'; })[0];
    if (close) close.click();
    await sleep(500);
    var custom = Array.from(document.querySelectorAll('.ribbon-tab'))
      .filter(function (t) { return t.textContent.trim() === '我的工具'; })[0];
    box.customTab = !!custom;
    if (custom) {
      custom.click();
      await sleep(400);
      box.customButtons = Array.from(document.querySelectorAll('button.ribbon-button')).map(function (b) { return b.getAttribute('aria-label') || b.textContent.trim(); });
    }
    return 'customtabmanage-probe';
  })();
})();
