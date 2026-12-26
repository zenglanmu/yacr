(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  function dragEvent(type, dataTransfer) {
    var event;
    try {
      event = new DragEvent(type, { bubbles: true, cancelable: true });
    } catch (e) {
      event = new Event(type, { bubbles: true, cancelable: true });
    }
    Object.defineProperty(event, 'dataTransfer', { value: dataTransfer });
    return event;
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
      if (add && !add.disabled) add.click();
      return add ? !add.disabled : false;
    }
    box.addedLine = addCommand('直线'); await sleep(400);
    box.addedRect = addCommand('矩形'); await sleep(400);
    function rows() {
      return Array.from(document.querySelectorAll('.cm-customize__custom-additions .cm-customize__added-row'));
    }
    function ids() {
      return rows().map(function (r) { return r.getAttribute('data-added-command'); });
    }
    box.draggable = rows().map(function (r) { return r.getAttribute('draggable'); });
    box.before = ids();
    var store = {};
    var dt = {
      effectAllowed: '', dropEffect: '',
      setData: function (kind, value) { store[kind] = value; },
      getData: function (kind) { return store[kind] || ''; },
    };
    var source = rows()[0];
    var target = rows()[1];
    if (source && target) {
      source.dispatchEvent(dragEvent('dragstart', dt));
      await sleep(120);
      target.dispatchEvent(dragEvent('dragover', dt));
      await sleep(120);
      target.dispatchEvent(dragEvent('drop', dt));
      await sleep(500);
    }
    box.after = ids();
    box.transferStore = Object.keys(store);
    return 'customizedrag-probe';
  })();
})();
