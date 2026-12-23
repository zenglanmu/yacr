# 概念域 SketchUp 风格 UI 第六十一轮（2026-12-24）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：EntityInfoPanel 字段/控件拆分、
ManageTraysDialog chrome/列表/停靠/面板拆分。主控合并并解决 chrome-polish 测试清单冲突，
运行前端测试/构建/门禁与 cargo build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. EntityInfoPanel 拆分（entityinfo-split）

- `EntityInfoPanel.tsx` 667→459 行：主体保留全部 6 useState/4 useRef/6 useEffect/
  1 useSyncExternalStore/1 useId、layer store 加载、tag/attr 写入与 settlement/timer、
  identityKey 重置、draft/失败回调、Tab 键盘与 Properties action；`EntityInfoPanel`
  具名导出、`entityInfoLayersStore`、tray-bodies import 路径/props 不变。
- 新增 `EntityInfoFields.tsx`（172 行，具名导出 `EntityInfoTagField`/
  `EntityInfoFieldValue`/`EntityInfoToggles`）：原 Tag 选择/色块/状态/重试/失败
  role=alert、只读官方字段（readOnly disabled aria-disabled title）、禁用 Toggles 组
  （TOGGLE_ICONS/control_unavailable）；仅 props/回调 + useI18n。
- 新增 `EntityInfoControls.tsx`（161 行，具名导出 `EntityInfoAttributes`）：原 Other
  Attributes h3/ul、颜色/线型/线宽/透明度 select/input、draft/失败/重试/Enter/Escape/
  read-only 行；仅 props/回调 + useI18n。
- DOM class/id/aria/title/data/onChange/onKeyDown/顺序逐字保留（key 留组件调用处）；无
  新 state/命令/IPC/存储/文案/CSS；helpers/CSS/i18n/Rust 未改；无循环 import；显式
  `.ts/.tsx` + import type。
- 测试：`concept-entity-info.test.ts` 改读新组件/切片，edit/props 测试 Tag 行/属性行
  断言迁移但主体 store/写入/结算断言保留；`concept-chrome-polish.test.ts` MODIFIED_FILES
  增加两新文件与 EntityInfoPanel；新增 451 行 `concept-entity-info-split.test.ts`
  （具名导出/旧文件 import+render/DOM-aria-顺序/精确 import/显式扩展名/无循环/
  display-only/state 所有权计数/行数带 450–550/无品牌 CJK/双语 key）。**边界**：纯展示
  层拆分；未真实 DOM/视觉验收（TSX 类型与 async 回调由主控 tsc/build 验证通过）。

## 2. ManageTraysDialog 拆分（manage-trays-split）

- `ManageTraysDialog.tsx` 641→461 行：全部 state/refs/effects/store 写入/重命名/新建/
  删除确认/焦点/Escape/Tab 陷阱/校验/保存取消留主体；新增 beginNew 逐字保留原 New 按钮
  `cancelManageTraysDelete→setRenameId(null)→setError(null)→openManageTraysNewInput`
  顺序；删除确认 modal 仍在主体；`export function ManageTraysDialog()`/宿主 import 路径/
  无 props 兼容。
- 新增 `ManageTraysChrome.tsx`（92 行，`ManageTraysTitlebar`+`ManageTraysActions`）、
  `ManageTraysList.tsx`（158 行，`ManageTraysList`）、`ManageTraysDock.tsx`（101 行，
  `ManageTraysDock`）、`ManageTraysPanels.tsx`（44 行，`ManageTraysPanels`）；均只接
  props+回调；默认托盘停靠值由主体 `defaultDock={conceptDefaultTrayDock()}` 传入，
  写入经 `setSelectedTrayVisible/setSelectedTrayDock/setDefaultTrayDock/
  toggleTrayPanel` 包装回原 store 调用，守卫与 disabled 分支一致。
- 无新 state/命令/IPC/存储/i18n/CSS；未改 manage-trays-dialog.ts/tray-layout.ts/
  tray-storage.ts/CSS/i18n/Rust；显式 `.ts/.tsx` import + import type；无循环；新组件
  互不 import，helper/store 不回引。
- 测试：update manage-trays/docked-trays/custom-traps/toolbars-dialog 读取真实新组件/切片
  并补主体→组件绑定（未删/放宽）；chrome-polish MODIFIED_FILES 同步；新增 645 行
  `concept-manage-trays-split.test.ts`（具名导出/旧文件 import+render+顺序/DOM/aria/
  class 契约/精确 import/显式扩展名/无循环/display-only/state-ref-effect-store 所有权
  计数 4/7/8/5/1/行数带旧 400–500 新≤1000/无品牌 CJK/双语 key）。**主控合并冲突**：
  chrome-polish MODIFIED_FILES 与 entityinfo lane 同点追加，保留两组文件并继续
  cherry-pick；全量测试 4893/0。**边界**：纯结构拆分；未真实 DOM/键盘/视觉验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4893 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-CXyOEFUQ.js 4,418,674 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6630 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并冲突已按两组文件并集解决；首次全量 `npm test` 即 4893/0。新增/更新测试：
`concept-entity-info-split.test.ts`、`concept-manage-trays-split.test.ts` 及上述既有测试
的读取路径/所有权/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/
探针；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
