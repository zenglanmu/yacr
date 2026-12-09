/* yacr landing — observable changelog renderer.

   Loaded **before** `main.js` as a classic script (see `index.html`): it only
   defines the renderers. `main.js` fetches `changelog.json` asynchronously and
   publishes its release-metadata helpers on `window.YacrLanding`, so the
   definitions run first and every helper is read at call time.

   No frameworks, no external requests, no inline styles. */

(() => {
  'use strict';

  /** The helpers `main.js` publishes once its metadata functions exist. */
  const shared = () => window.YacrLanding;

  function bilingual(tag, zh, en) {
    const node = shared().doc.createElement(tag);
    const zhNode = shared().doc.createElement('span');
    zhNode.className = 'lang--zh';
    zhNode.textContent = zh;
    const enNode = shared().doc.createElement('span');
    enNode.className = 'lang--en';
    enNode.lang = 'en';
    enNode.textContent = en;
    node.append(zhNode, enNode);
    return node;
  }

  /* Older release notes have no English counterpart; keep their Chinese text
     visible in both languages instead of leaving an empty English slot. */
  function bilingualLeaf(tag, zh, en) {
    if (en) return bilingual(tag, zh, en);
    const node = shared().doc.createElement(tag);
    node.lang = 'zh-CN';
    node.textContent = zh;
    return node;
  }

  function showChangelogFallback() {
    const mount = shared().doc.querySelector('[data-changelog]');
    const loading = shared().doc.querySelector('[data-changelog-loading]');
    const list = shared().doc.querySelector('[data-changelog-list]');
    const fallback = shared().doc.querySelector('[data-changelog-fallback]');
    if (loading) loading.hidden = true;
    if (list) {
      list.hidden = true;
      list.replaceChildren();
    }
    if (fallback) fallback.hidden = false;
    if (mount) mount.setAttribute('aria-busy', 'false');
  }

  function buildRelease(release, index) {
    const latest = index === 0;
    const version = release.version.trim();
    const panelId = `cl-panel-${index}`;

    const item = shared().doc.createElement('li');
    item.className = latest ? 'cl-release cl-release--latest is-open' : 'cl-release';

    const head = shared().doc.createElement('div');
    head.className = 'cl-release-head';

    const main = shared().doc.createElement('div');
    main.className = 'cl-head-main';

    const heading = shared().doc.createElement('h3');
    heading.className = 'cl-version';
    heading.textContent = version;

    if (latest) {
      const badge = bilingual('span', '最新', 'LATEST');
      badge.className = 'cl-latest';
      heading.append(' ', badge);
    }

    const meta = shared().doc.createElement('p');
    meta.className = 'cl-meta';

    if (typeof release.date === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(release.date.trim())) {
      const date = release.date.trim();
      const time = shared().doc.createElement('time');
      time.dateTime = date;
      time.textContent = date;
      meta.append(time);
    }

    const title = typeof release.title === 'string' ? release.title.trim() : '';
    const genericTitle = `yacr ${version}`;
    if (title && title.toLowerCase() !== genericTitle.toLowerCase()) {
      const titleNode = shared().doc.createElement('span');
      titleNode.className = 'cl-title';
      titleNode.textContent = title;
      if (meta.childNodes.length) meta.append(shared().doc.createTextNode(' · '));
      meta.append(titleNode);
    }

    const groups = release.sections.filter(
      (section) => section && typeof section === 'object'
    );
    if (meta.childNodes.length) meta.append(shared().doc.createTextNode(' · '));
    meta.append(bilingual('span', `${groups.length} 个分组`, `${groups.length} sections`));

    main.append(heading, meta);

    const actions = shared().doc.createElement('div');
    actions.className = 'cl-head-actions';

    const url = shared().httpsUrl(release.url);
    if (url) {
      const link = shared().doc.createElement('a');
      link.className = 'cl-full-link';
      link.href = url;
      link.target = '_blank';
      link.rel = 'noopener';
      link.append(bilingual('span', '查看完整发布说明', 'Full release notes'));
      const ext = shared().doc.createElement('span');
      ext.className = 'ext';
      ext.setAttribute('aria-hidden', 'true');
      ext.textContent = '↗';
      link.append(ext);
      actions.append(link);
    }

    const toggle = shared().doc.createElement('button');
    toggle.className = 'cl-toggle';
    toggle.type = 'button';
    toggle.setAttribute('aria-expanded', String(latest));
    toggle.setAttribute('aria-controls', panelId);

    const togglePrefix = shared().doc.createElement('span');
    togglePrefix.className = 'sr-only';
    togglePrefix.textContent = `${version} `;
    const closedLabel = bilingual('span', '展开', 'Expand');
    closedLabel.className = 'cl-when-closed';
    const openLabel = bilingual('span', '收起', 'Collapse');
    openLabel.className = 'cl-when-open';
    const chevron = shared().doc.createElement('span');
    chevron.className = 'cl-chevron';
    chevron.setAttribute('aria-hidden', 'true');
    toggle.append(togglePrefix, closedLabel, openLabel, chevron);
    actions.append(toggle);

    const panel = shared().doc.createElement('div');
    panel.className = 'cl-panel';
    panel.id = panelId;
    panel.hidden = !latest;

    let renderedGroups = 0;
    groups.forEach((group) => {
      const headingText = typeof group.heading === 'string' ? group.heading.trim() : '';
      const headingEn = typeof group.headingEn === 'string' ? group.headingEn.trim() : '';
      const entries = Array.isArray(group.items)
        ? group.items.filter((entry) => typeof entry === 'string' && entry.trim())
        : [];
      const entriesEn = Array.isArray(group.itemsEn) ? group.itemsEn : [];
      if (!headingText && !entries.length) return;

      const block = shared().doc.createElement('section');
      block.className = 'cl-group';
      if (headingText) {
        block.append(bilingualLeaf('h4', headingText, headingEn));
      }
      if (entries.length) {
        const list = shared().doc.createElement('ul');
        entries.forEach((entry, index) => {
          const en = typeof entriesEn[index] === 'string' ? entriesEn[index].trim() : '';
          list.append(bilingualLeaf('li', entry.trim(), en));
        });
        block.append(list);
      }
      panel.append(block);
      renderedGroups += 1;
    });

    if (!renderedGroups) {
      const empty = shared().doc.createElement('p');
      empty.className = 'cl-empty';
      empty.append(
        bilingual(
          'span',
          '这个 tag 没有分组条目；完整发布说明在 GitHub 上。',
          'No grouped entries for this tag; the full release notes are on GitHub.'
        )
      );
      panel.append(empty);
    }

    toggle.addEventListener('click', () => {
      const isOpen = toggle.getAttribute('aria-expanded') === 'true';
      toggle.setAttribute('aria-expanded', String(!isOpen));
      panel.hidden = isOpen;
      item.classList.toggle('is-open', !isOpen);
    });

    head.append(main, actions);
    item.append(head, panel);
    return item;
  }

  function renderChangelog(releases) {
    const mount = shared().doc.querySelector('[data-changelog]');
    const loading = shared().doc.querySelector('[data-changelog-loading]');
    const list = shared().doc.querySelector('[data-changelog-list]');
    const fallback = shared().doc.querySelector('[data-changelog-fallback]');
    if (!mount || !list) return;

    const valid = releases
      .filter(
        (release) =>
          release &&
          typeof release === 'object' &&
          typeof release.version === 'string' &&
          release.version.trim() &&
          Array.isArray(release.sections)
      )
      .slice(0, 30);

    if (!valid.length) {
      showChangelogFallback();
      return;
    }

    valid.forEach((release, index) => {
      list.append(buildRelease(release, index));
    });

    if (loading) loading.hidden = true;
    if (fallback) fallback.hidden = true;
    list.hidden = false;
    mount.setAttribute('aria-busy', 'false');

    const latest = valid[0];
    shared().setReleaseVersion(latest.version);
    shared().setReleaseDate(latest.date);
    shared().setReleaseUrl(latest.url);
  }

  window.YacrLandingRender = {
    showFallback: showChangelogFallback,
    render: renderChangelog
  };
})();
