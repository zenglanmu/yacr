// Split out of `concept-materials-split.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';


test('the preview box and Select gallery are named components imported and rendered by the panel', async () => {
  const panel = await readModule('domains/concept/MaterialsPanel.tsx');
  const gallery = await readModule('domains/concept/MaterialsGallery.tsx');
  const preview = await readModule('domains/concept/MaterialsPreview.tsx');
  const edit = await readModule('domains/concept/MaterialsPanelEdit.tsx');
  const header = await readModule('domains/concept/MaterialsPanelHeader.tsx');
  const tabs = await readModule('domains/concept/MaterialsPanelTabs.tsx');
  const notice = await readModule('domains/concept/MaterialsPanelNotice.tsx');
  const actions = await readModule('domains/concept/MaterialsPanelActions.tsx');
  const modeMenu = await readModule('domains/concept/MaterialsPanelModeMenu.tsx');
  const trayPanels = await readModule('domains/ui/tray-panels.tsx');
  const trayBody = await readModule('domains/ui/tray-body.tsx');

  assert.match(gallery, /export function MaterialsGallery\(/);
  assert.match(preview, /export function MaterialsPreview\(/);
  assert.match(edit, /export function MaterialsPanelEdit\(/);
  assert.match(header, /export function MaterialsPanelHeader\(/);
  assert.match(tabs, /export function MaterialsPanelTabs\(/);
  assert.match(notice, /export function MaterialsPanelNotice\(/);
  assert.match(actions, /export function MaterialsPanelActions\(/);
  assert.match(modeMenu, /export function MaterialsPanelModeMenu\(/);
  assert.match(preview, /export function renderCube\(/);
  assert.ok(gallery.includes('interface MaterialsGalleryProps {'));
  assert.ok(preview.includes('interface MaterialsPreviewProps {'));
  assert.ok(edit.includes('interface MaterialsPanelEditProps {'));
  assert.ok(header.includes('interface MaterialsPanelHeaderProps {'));
  assert.ok(tabs.includes('interface MaterialsPanelTabsProps {'));
  assert.ok(notice.includes('interface MaterialsPanelNoticeProps {'));
  assert.ok(actions.includes('interface MaterialsPanelActionsProps {'));
  assert.ok(modeMenu.includes('interface MaterialsPanelModeMenuProps {'));

  assert.ok(panel.includes("import { MaterialsGallery } from './MaterialsGallery.tsx';"));
  assert.ok(panel.includes("import { MaterialsPanelEdit } from './MaterialsPanelEdit.tsx';"));
  assert.ok(panel.includes("import { MaterialsPreview } from './MaterialsPreview.tsx';"));
  assert.ok(panel.includes("import { MaterialsPanelHeader } from './MaterialsPanelHeader.tsx';"));
  assert.ok(panel.includes("import { MaterialsPanelTabs } from './MaterialsPanelTabs.tsx';"));
  assert.ok(panel.includes("import { MaterialsPanelNotice } from './MaterialsPanelNotice.tsx';"));
  assert.ok(panel.includes("import { MaterialsPanelActions } from './MaterialsPanelActions.tsx';"));
  assert.ok(panel.includes("import { MaterialsPanelModeMenu } from './MaterialsPanelModeMenu.tsx';"));
  assert.match(panel, /<MaterialsGallery\b/);
  assert.match(panel, /<MaterialsPanelEdit\b/);
  assert.match(panel, /<MaterialsPreview\b/);
  assert.match(panel, /<MaterialsPanelHeader\b/);
  assert.match(panel, /<MaterialsPanelTabs\b/);
  assert.match(panel, /<MaterialsPanelNotice\b/);
  assert.match(panel, /<MaterialsPanelActions\b/);
  assert.match(panel, /<MaterialsPanelModeMenu\b/);
  assert.ok(!panel.includes('export function MaterialsGallery('));
  assert.ok(!panel.includes('export function MaterialsPanelEdit('));
  assert.ok(!panel.includes('export function MaterialsPreview('));
  assert.ok(!panel.includes('export function MaterialsPanelHeader('));
  assert.ok(!panel.includes('export function MaterialsPanelTabs('));
  assert.ok(!panel.includes('export function MaterialsPanelNotice('));
  assert.ok(!panel.includes('export function MaterialsPanelActions('));
  assert.ok(!panel.includes('export function MaterialsPanelModeMenu('));
  assert.ok(!panel.includes('export function renderCube('));
  assert.ok(!panel.includes('interface MaterialsGalleryProps'));
  assert.ok(!panel.includes('interface MaterialsPanelEditProps'));
  assert.ok(!panel.includes('interface MaterialsPreviewProps'));
  assert.ok(!panel.includes('interface MaterialsPanelHeaderProps'));
  assert.ok(!panel.includes('interface MaterialsPanelTabsProps'));
  assert.ok(!panel.includes('interface MaterialsPanelNoticeProps'));
  assert.ok(!panel.includes('interface MaterialsPanelActionsProps'));
  assert.ok(!panel.includes('interface MaterialsPanelModeMenuProps'));

  // The tray entry still reaches the same named body export.
  assert.ok(trayPanels.includes("export { MaterialsBody } from '../concept/MaterialsPanel.tsx';"));
  assert.match(panel, /export function MaterialsBody\(\)/);
  assert.match(trayBody, /case 'materials': return panel\.id === 'bim\.materials'/);
  assert.match(trayBody, /<div className="concept-tray--default bim-materials-tray">/);
  assert.match(trayBody, /:\s*<MaterialsBody \/>;/);

  // The body binds its existing state, handlers and display values as props.
  for (const needle of [
    'entries={filteredEntries}',
    'selectedEntry={selectedEntry}',
    'query={query}',
    'noMatches={noMatches}',
    'paletteSource={paletteSource}',
    'available={available}',
    'canEditMaterial={canEditMaterial}',
    'canCreate={newCommand !== null}',
    'canCopy={copyCommand !== null}',
    'thumbnailMode={thumbnailMode}',
    'modeMenuOpen={modeMenu !== null}',
    'showEmpty={showEmpty}',
    'tileRefs={tileRefs}',
    'onGridKeyDown={onGridKeyDown}',
    'onGridContextMenu={onGridContextMenu}',
    'onCreate={createMaterial}',
    'onCopy={copySelectedMaterial}',
    'onSearch={setQuery}',
    'onToggleModeMenu={toggleModeMenu}',
    'onPaletteSource={setPaletteSource}',
    'onPaintSelected={paintSelected}',
    'onPaintEntry={paintEntry}',
    'entry={previewEntry}',
    'faces={selectedFaces}',
    'shape={previewShape}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }

  // The Edit view receives the draft and every callback as explicit props.
  for (const needle of [
    'material={material}',
    'draft={editDraft}',
    'opacityPercent={opacityPercent}',
    'textureValid={textureValid}',
    'canEditMaterial={canEditMaterial}',
    'canSave={canSave}',
    'canDelete={canDelete}',
    'draftInvalid={draftInvalid}',
    'showChoose={documentLabel !== null && documentMaterials.length > 0 && material === null}',
    'documentEmpty={documentEmpty}',
    'onTextureChange={updateTexture}',
    'onColorChange={updateColor}',
    'onOpacityCommit={updateOpacityPercent}',
    'onSave={commitEdit}',
    'onCancel={cancelEdit}',
    'onDelete={removeSelectedMaterial}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }

  // The preview markup moved out of the body and keeps its real DOM contract.
  for (const selector of [
    'concept-materialsPanel__preview',
    'concept-materialsPanel__cube--preview',
    'concept-materialsPanel__flat--preview',
    'concept-materialsPanel__textureBadge',
  ]) {
    assert.ok(preview.includes(selector), `preview renders ${selector}`);
    assert.ok(!panel.includes(selector), `panel no longer renders ${selector}`);
  }
  for (const needle of [
    'role="img"',
    "aria-label={t('concept.materials.panel.preview_label')}",
    "renderCube(faces, 'concept-materialsPanel__cube--preview')",
    'style={{ backgroundColor: entry.color, opacity: faces.opacity }}',
    "title={t('concept.materials.panel.textured')}",
    'Icon name="image" size={12}',
  ]) {
    assert.ok(preview.includes(needle), needle);
  }

  // The Select toolbar/grid markup moved out of the body and keeps its DOM.
  for (const selector of [
    'concept-materialsPanel__select',
    'concept-materialsPanel__toolbar',
    'concept-materialsPanel__iconButton',
    'concept-materialsPanel__source',
    'concept-materialsPanel__grid',
    'concept-materialsPanel__cube--tile',
    'concept-materialsPanel__flat',
  ]) {
    assert.ok(gallery.includes(selector), `gallery renders ${selector}`);
    assert.ok(!panel.includes(selector), `panel no longer renders ${selector}`);
  }
  // The tile class stays in the body only as the keyboard handler's target
  // guard; no tile markup remains there.
  assert.ok(panel.includes("target.classList.contains('concept-materialsPanel__tile')"));
  assert.ok(!panel.includes('data-origin={entry.origin}'));
  assert.ok(!panel.includes('data-preview={shape}'));
  assert.ok(!panel.includes('ref={element => { tileRefs.current[index] = element; }}'));
  for (const needle of [
    'role="tabpanel"',
    "aria-label={t('concept.materials.select')}",
    'role="toolbar"',
    "aria-label={t('concept.materials.panel.toolbar')}",
    "t('concept.materials.panel.new')",
    "t('concept.materials.panel.copy')",
    "t('concept.materials.panel.source.document')",
    "t('concept.materials.panel.source_label')",
    'aria-haspopup="menu"',
    'aria-expanded={modeMenuOpen}',
    'showEmpty ? (',
    'data-origin={entry.origin}',
    'data-preview={shape}',
    'title={entry.name}',
    'aria-pressed={isSelected}',
    'disabled={!available}',
    'ref={element => { tileRefs.current[index] = element; }}',
    "renderCube(faces, 'concept-materialsPanel__cube--tile')",
    'onClick={() => onPaintEntry(entry)}',
    'key={`${entry.origin}:${entry.name}`}',
  ]) {
    assert.ok(gallery.includes(needle), needle);
  }

  // The shared shell stays in the panel with the empty-document notice; the
  // name row, tabs, notice, footer actions and mode menu moved to their own
  // display modules and keep their real DOM contract.
  assert.ok(panel.includes('const documentEmpty ='));
  for (const needle of [
    'concept-materialsPanel__nameRow',
    'concept-materialsPanel__nameLabel',
    'concept-materialsPanel__nameInput',
    'readOnly={nameDraft === null || !canEditMaterial}',
    'aria-readonly={nameDraft === null || !canEditMaterial}',
    "t('concept.materials.edit_name')",
    'onNameChange(event.currentTarget.value)',
  ]) {
    assert.ok(header.includes(needle), `header: ${needle}`);
    assert.ok(!panel.includes(needle), `panel no longer renders ${needle}`);
  }
  assert.match(header, /<label className="concept-materialsPanel__nameRow">/);
  for (const needle of [
    'concept-materialsPanel__tabs',
    'role="tablist"',
    'role="tab"',
    "aria-selected={tab === 'select'}",
    "aria-selected={tab === 'edit'}",
    "t('concept.materials.select')",
    "t('concept.materials.edit')",
    "onSwitchTab('select')",
    "onSwitchTab('edit')",
  ]) {
    assert.ok(tabs.includes(needle), `tabs: ${needle}`);
    assert.ok(!panel.includes(needle), `panel no longer renders ${needle}`);
  }
  for (const needle of [
    'concept-materialsPanel__notice',
    'role="alert"',
    "t('concept.materials.error')",
    "t('concept.materials.no_document')",
    "t('concept.materials.loading')",
    "kind === 'error'",
    "kind === 'no_document'",
    "kind === 'loading'",
  ]) {
    assert.ok(notice.includes(needle), `notice: ${needle}`);
  }
  assert.ok(!panel.includes('concept-materialsPanel__notice'), 'panel no longer renders the notice line');
  assert.ok(panel.includes('<MaterialsPanelNotice kind={noticeKind} reason={state.reason} />'));
  for (const needle of [
    'concept-materialsPanel__actions',
    'concept-panel__action',
    "t('concept.materials.browser')",
    "t('concept.materials.report')",
    'disabled={!canReadReport}',
    'onClick={() => onOpenBrowser()}',
    'onClick={() => onReport()}',
  ]) {
    assert.ok(actions.includes(needle), `actions: ${needle}`);
    assert.ok(!panel.includes(needle), `panel no longer renders ${needle}`);
  }
  for (const needle of [
    'concept-materialsPanel__modeOption',
    'concept-materialsPanel__modeCheck',
    'role="menu"',
    'role="menuitemradio"',
    "t('concept.materials.panel.mode_menu')",
    'aria-checked={mode === option}',
    'onContextMenu={event => event.preventDefault()}',
    'onClick={() => onSelect(option)}',
    "t(materialThumbnailModeLabelKey(option))",
  ]) {
    assert.ok(modeMenu.includes(needle), `mode menu: ${needle}`);
    assert.ok(!panel.includes(needle), `panel no longer renders ${needle}`);
  }
  assert.ok(modeMenu.includes('className="concept-materialsPanel__modeMenu"'));
  // The body keeps only the dismissal guard for the menu's class name, never
  // its markup.
  assert.ok(panel.includes("target.closest('.concept-materialsPanel__modeMenu')"));
  assert.ok(!panel.includes('role="menu"'));
  assert.ok(!panel.includes('role="menuitemradio"'));
  for (const needle of [
    'concept-materialsPanel__edit',
    'concept-materialsPanel__form',
    'concept-materialsPanel__editActions',
    'concept-materialsPanel__invalid',
    '<MaterialOpacityField',
    'role="alert"',
    'type="range"',
    'type="number"',
    "renderUnavailableCheck('ambient_occlusion')",
  ]) {
    assert.ok(edit.includes(needle), needle);
  }
  for (const selector of [
    'concept-materialsPanel__edit',
    'concept-materialsPanel__form',
    'concept-materialsPanel__editActions',
    'concept-materialsPanel__invalid',
    'type="range"',
    'type="number"',
  ]) {
    assert.ok(!panel.includes(selector), `panel no longer renders ${selector}`);
  }
});
