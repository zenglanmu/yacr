# 概念域 SketchUp 风格 UI 第二十轮（2026-12-23）

本轮 2 个并发 worktree lane：Tags 面板真实颜色编辑、Manage Trays 中 Default Tray 停靠
位置控件。主控合并、运行前端测试/构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Tags 面板真实颜色编辑（tag-color）

- `ConceptTagsPanel.tsx`：行内色块从只读 span 改为真实 button（aria-label/
  aria-expanded/aria-controls/disabled），点击打开该行下方的 inline 颜色编辑器（无
  backdrop/新组件）：原生 `<input type="color">`、hex 文本框（#RRGGBB）、ACI 文本框
  （aci:1–255，也接受纯数字归一为 aci:N）、Apply/Cancel、hint、局部错误 role=alert；
  Escape/Cancel 关闭不写，busy 时输入/按钮禁用，applyingColor ref 防同帧连点；成功关闭
  并焦点回色块；失败保持打开且 store 的宿主原话走既有全局 role=alert。
- `tags.ts` 纯 helper：conceptTagColorParseHex/ParseAci、conceptTagsBeginColorEdit、
  conceptTagsColorText、conceptTagsColorPickHex、conceptTagsColorDraftError、
  conceptTagsColorPickerValue、conceptTagsColorPlan（唯一写计划：write aci:N / write
  #RRGGBB / noop untouched|unchanged / invalid errorKey）；未改 ConceptTagsFormState
  形状；仅 color，未动 linetype/lineweight/transparency。
- 语义：ACI 与 RGB 分开——打开 ACI 行同时预填 aci:N 与宿主 rgb，未改字段时 Apply 禁用且
  Enter/点击 noop 不写；只改 ACI 写 `aci:N`；改 hex 或原生 picker 即明确 RGB 选择，
  写大写 `#RRGGBB`，宿主语义使 ACI→None（测试明确“同可见色 hex 也写 RGB”）；不会由
  hex 推断 ACI。原生 picker 拿小写 #rrggbb，wire 写大写；read-back 比较大小写无关；ACI
  接受 `aci:7`/`7`/`007` 统一写 `aci:7`；本地拒绝 aci:0/256/ByLayer/ByBlock/非法 hex
  （红色局部 role=alert，无成功假象）。CSS concept-tags* 新增 color 样式；i18n +15
  `concept.tags.color*` 中英（中文用“标记”）。
- 新增 460 行 `concept-tags-color.test.ts`（纯 helper 校验/真实 store.setProperty(layer,
  'color', value) 成功重读/失败原话/single-flight busy 只发一次 IPC/源码唯一 store 路径
  无直接 invoke/setLayerProperty 新 IPC/无假颜色库/现有 create/rename/delete/current/
  visibility/table/aria 不回归/Cancel/Escape 不写/CSS/a11y/i18n）。**边界**：只做颜色，
  linetype/lineweight/transparency 仍只读；inline 编辑器非 popover/模态（无遮罩点击
  路径）；ACI/RGB 分开语义；未做真实 DOM/点击验收。

## 2. Manage Trays Default Tray 停靠位置（manage-default）

- `ManageTraysDialog.tsx`：选中 Default Tray（selectedCustom undefined）时新增真实“停靠
  位置：左侧/右侧/浮动” radiogroup，复用现有 `concept-manage-trays__dock/__dock-options/
  __dock-option` 样式与 `concept.trays.dock_label/dock_left/dock_right/dock_float` 既有
  i18n 键；新增 scope 类 `.concept-manage-trays__dock--default` 与
  `data-manage-trays-dock="default"`，CSS 仅补 margin-top:0（共享规则在
  concept-docked-trays.css 未改）。
- 当前值直接读 `conceptDefaultTrayDock()`，点击立即 `setConceptDefaultTrayDock(entry.dock)`；
  无本地 dock 状态/无直接 invoke/cad_command；layout 的 useSyncExternalStore 订阅已有；
  自定义托盘分支原样保留（selectedCustom.dock + setConceptTrayDock(id,dock)）；Default
  分支无“显示托盘窗口” checkbox；控件不受 trayHidden 门控（隐藏时仍可切换停靠偏好）；
  关闭/取消不额外回滚；无新 i18n key。
- 测试扩展 `concept-manage-trays.test.ts` +3：源码契约（Default getter/setter/scope/
  aria/data/与自定义不串/无 useState dock 副本/无直接 invoke/CSS/i18n）、store 行为
  （Default 左/右/浮动切换、无变化不通知、隐藏仍可设置且 trayHidden 不变、自定义与
  Default dock 独立）、持久化（mock storage 左停靠即时写/no-op 不写/reload 保持左/
  restoreDefaults 重置）。**边界**：无 DOM 真实点击/键盘验收（键盘依赖原生 button 的
  Enter/Space，未加 roving）；Default 隐藏时可设置偏好但显示仍由 trayHidden 控制。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4508 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-fSEFCKQZ.css 699,664 B；index-8fy2yPg5.js 4,318,123 B）

python3 scripts/check-i18n.py       PASS: 10482 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6526 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4508/0）。新增/更新测试：
`concept-tags-color.test.ts`、`concept-manage-trays.test.ts`。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本展开“标记”面板并点击第一行色块按钮；`YACR_PROBE_CAPTURE_FULL`
产出 1920×1011 合成整窗截图并人工查看（不提交）：

- **Tags 颜色编辑器**：标记表（名称/虚线列/眼睛/色块/操作）下方展开“颜色：0”行内编辑
  区，包含真彩色 (#RRGGBB) 原生取色器与 `#ffffff` 输入、索引色 (aci:1–255) `aci:7`
  输入、说明“真彩色会写入 #RRGGBB… 索引色会写入 aci:N…”、应用（无变化时禁用）/取消
  按钮；布局未溢出。未实际点击应用（避免改动测试文档；由 Node 测试/源码断言覆盖写
  入/失败/取消）。
- Manage Trays Default 停靠位置控件未做真实 DOM 截图/点击，仍 NOT VERIFIED；前几轮
  界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Tags 仅颜色可编辑，linetype/
lineweight/transparency 仍只读；inline 颜色编辑器无遮罩点击；ACI/RGB 分开语义；Manage
Trays Default 停靠控件无 roving 键盘、无真实点击验收；本轮无 Rust 改动，未运行全量
Rust/clippy/wasm 门禁。
