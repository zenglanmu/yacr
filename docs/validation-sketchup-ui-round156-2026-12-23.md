# 概念域 SketchUp 风格 UI 第三十六轮（2026-12-23）

本轮 2 个并发 worktree lane：Preferences > Files 真实字体目录选择、Getting Started 顶栏
补齐不可用的 3D Warehouse/Extension Warehouse 图标（禁用中性提示）。主控合并、运行前端
测试/构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启/目录选择器交互验收；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Preferences Files 字体目录（prefs-fonts）

- `ConceptPreferencesFilesPage.tsx` 新增“字体”组：真实字体文件夹行（saved override 只读
  显示，空时 placeholder 显示实际 fontsDir）、实际字体目录只读行、“选择文件夹…”按钮
  （`canPickDirectory(shell)` native-below 门控；`pickDirectory(invoke)` 唯一现有
  `cad_pick_directory` IPC；取消 null 不改草稿；拒绝原话以 String(thrown) 展示；busy/
  picking 禁用）与“恢复默认”（draft 置 `''`，OK 才写）；`fontsDirMissing` 显示真实警告；
  fontsDir/picker 缺失禁用+中性 title。
- `preferences-draft.ts` 新增 `FONTS_DIR_SETTING='fontsDir'`、
  `FONTS_DIR_OVERRIDE_FIELD='fontsDirOverride'`；Snapshot 映射 `fontsDir`（实际）、
  `fontsDirOverride`（保存选择）、`fontsDirMissing`（host 判定；复用
  `options/fonts-dir.ts` 的 fontsDirKnown/fontsDirMissing）；draft 增
  `fontsDirOverride`（null=不可用，''=未设置）、`fontsDirEffective`、
  `fontsDirMissing`；`withConceptPreferencesFontsDirOverride`；dirty/plan 仅变化写
  `{field:'fontsDir', key:'fontsDir', value}`（清空写 `''`）；回读更新；Reset Workspace
  保留。
- `preferences-settings.ts` 回读确认新增 `fontsDir`：路径比较 snapshot.fontsDirOverride
  （trim）；清空写 `''` 时 snapshot 缺省/fontsDirOverride:null/'' 视为确认，旧值不确认。
  `ConceptPreferencesDialog.tsx` 传 `canPick`/`onFontsDirOverride`（最小扩展），OK 仍
  仅在 settle 成功后关闭，失败保留草稿/错误原话；confirm/Cancel/X/遮罩/Esc 不变。
- i18n +4 `concept.preferences.files.fonts/fonts_choose/fonts_clear/fonts_pick_failed`
  中英（复用 options.field/help/status 字体目录文案，共 10526）；无新 CSS；无
  Rust/Options 语义/新 IPC。测试扩展 files/settings/dialog/split/workspace-prefs：
  真实读 fontsDir*/缺失禁用/picker 取消不写/pick 暂存 OK 才写 `fontsDir`/清除写 `''`/
  无变化不写/wire 错名不写/回读确认/settle 成功失败/失败保留/取消丢弃/异常原话/
  native-below 门控/options helper 复用/无直接 invoke（除 helper）/无新 IPC/命令/假
  路径/旧行为不回归/i18n/CSS 品牌词。**边界**：读 fontsDir/fontsDirOverride/
  fontsDirMissing；写 key 恒 fontsDir；清除写 ''；host 重验证；未做真实目录选择器/
  WebView 重启验收。

## 2. 顶栏不可用仓库图标（topbar-warehouse）

- `toolbar.ts` 新增共享 pending 定义 `CONCEPT_WAREHOUSE_3D_ITEM`（id WAREHOUSE3D，
  labelKey concept.tool.warehouse_3d，icon open）与 `CONCEPT_EXTENSION_WAREHOUSE_ITEM`
  （id EXTENSIONWAREHOUSE，icon open），`pendingKey:'concept.pending.kernel'`，无
  command/action/standardView/viewPreset/variants/hintKey；`CONCEPT_TOP_TOOLBAR` 在
  navigate 后新增 `services` 组 [WAREHOUSE3D, EXTENSIONWAREHOUSE]，extensions 真实组仍
  最后；组序 search/select/draw/edit/measure/navigate/services/extensions，Search 最左、
  Extensions 最右、navigate 顺序不变。
- `menus.ts` Window services/Extensions 原 pending 行改为引用上述共享 item（id/label/
  icon/pendingKey 完全一致、对象同一性），菜单行为/顺序/文案不变；无循环依赖。
  `ConceptTopToolbar` 仅注释更新。
- 用现有 RibbonPendingItem + TopToolButton/itemEnabled/unavailable：pending 无 dispatch
  token → itemEnabled false，渲染 is-disabled/aria-disabled、无 onClick，title 走
  `concept.pending.kernel`（“此版本中不可用。”/“Not available in this version.”），
  无文档也显示；不进入左栏/命令目录/快捷键表/Help Center；无新命令/action/IPC/Rust/
  i18n（10526 键未变）；未改左栏渲染。
- 测试更新 chrome-parity（组序/行序、允许且仅允许两个已知 pending、无 token/无
  variants/无 LAYOUT 等假按钮、其余行仍单真实 dispatch）、topbar-extensions（services
  位置/pending 集合/禁用 aria/title 来源/与菜单对象复用/排除左栏目录快捷键 Help/双语
  中性 pending 文案）、topbar-search/topbar-zoom（组序）；fixture 如需要。**边界**：仅
  顶栏与既有菜单共享 pending 对象；无真实 DOM/截图验收，pending 始终禁用。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4649 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-CmJSavGV.css 707,002 B；index-eI409sgS.js 4,354,236 B）

python3 scripts/check-i18n.py       PASS: 10526 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6553 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4649/0）。新增/更新测试：
`concept-preferences-files.test.ts`、`concept-preferences-settings.test.ts`、
`concept-preferences-dialog.test.ts`、`concept-preferences-split.test.ts`、
`concept-workspace-prefs.test.ts`、`concept-chrome-parity.test.ts`、
`concept-topbar-extensions.test.ts`、`concept-topbar-search.test.ts`、
`concept-topbar-zoom.test.ts`。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Preferences 文件页/切换 concept 顶栏；`YACR_PROBE_CAPTURE
_FULL` 产出 1920×1011 合成整窗截图并人工查看（不提交）：

- **Preferences > 文件**：支持文件搜索路径列表（未添加搜索路径）；新“字体”组显示
  字体文件夹真实路径 `/home/zenglanmu/sources/rust/yacr/fonts`、选择文件夹…/恢复默认
  按钮、实际字体目录同路径、说明“图形字体的读取位置。可指定一个目录；留空则使用程序旁
  的 fonts/。”；下方文件位置（模型/组件/材质/样式/纹理图像）保持禁用；布局未溢出。
- **Getting Started 顶栏**：navigate 后出现两个禁用文件夹图标（3D Warehouse/Extension
  Warehouse pending），Extensions 真实图标仍最右；Search 最左；布局/高度正常。
- 目录选择器实际弹出/选择/清除与 pending 图标 title 交互未做真实 DOM 验收，由 Node
  测试/源码断言覆盖，仍 NOT VERIFIED；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启/目录选择器验收；字体目录读
fontsDir/fontsDirOverride/fontsDirMissing、写唯一 cad_set_setting `fontsDir`（清除写
''、host 重验证、picker 仅 native-below）；仓库图标为 pending 禁用中性提示、无真实
warehouse 功能；未做真实 DOM 点击验收；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm
门禁。
