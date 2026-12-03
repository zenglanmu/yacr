# BIM 域 Revit 界面复刻 — Linux 真机证据（2026-12-03）

范围：`bim` 应用域的 Revit 2024–2026 官方 light UI **结构复刻**（选项卡/面板、左侧停靠、
上下文“修改”、视图控制栏、样式）。只复制结构与位置，不复制图标、截图或产品资源。
决策与边界见 [`application-domains.md`](application-domains.md) 的阶段 4 复刻小节。

## 1. 变更

- `apps/desktop-ui/src/domains/bim/ribbon.ts`：14 个常驻选项卡（文件 + Revit 13 个），
  钢铁/预制/系统/附加模块全部显式 pending；建筑页增加常驻“选择”面板；删除重复的“标准视图”
  面板（ViewCube/导航坞已提供）。
- `apps/desktop-ui/src/domains/bim/contextual.ts`：选择时追加 `RibbonTab.contextual` 的绿色
  “修改”选项卡（选择/修改/几何图形/剪贴板），选择清空自动退回。
- `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx`：`is-contextual` 类与上下文选项卡
  出现/消失时的激活规则（纯表现状态，派发仍走 `runItem`）。
- `apps/desktop-ui/src/domains/bim/ribbon.css`：BIM 专属 ribbon 样式（30px 选项卡条、
  110px 面板带、蓝色文件块、白色活动页、2px 顶部强调线、可见小按钮标签、绿色上下文页）。
- `apps/desktop-ui/src/domains/bim/BimDock.tsx` + `dock-model.ts` + `dock.css`：左侧
  属性 + 项目浏览器两段停靠，数据只来自 `cad_status`（selection/layouts/blocks/groups/references）。
- `apps/desktop-ui/src/domains/bim/ViewControlBar.tsx` + `viewbar-model.ts` + `viewbar.css`：
  绘图区左下视图控制栏（比例/详细程度/视觉样式/阴影/裁剪/临时隐藏·隔离），无数据的项显式 pending。
- `crates/cad-ui-core/i18n/{zh-CN,en}.json`：新增 `bim.tab.*` / `bim.panel.*` / `bim.item.*` /
  `bim.dock.*` / `bim.viewbar.*` 键，两侧键集一致。
- 契约测试：`test/bim-domain.test.ts`（14 选项卡顺序、上下文选项卡、pending 集、i18n）、
  `test/bim-dock.test.ts`（树/筛选/分组）、`test/bim-viewbar.test.ts`（控制顺序/派发行/pending）。
- fixture `test/fixtures/revit-2024-bim.json` 重新生成（14 选项卡、87 个 pending 工具）。

## 2. 运行环境

- Linux 真机，GNOME Shell 50.1 Wayland 会话（`wayland-0`，scale=1），
  `hostProfile.surfaceMode = native-below`。
- GPU：NVIDIA Quadro P620（discrete_gpu），Vulkan，present mode Mailbox（应用自身日志）。
- 构建：Rust 1.99.1 debug（`cargo build --locked -p app-linux --bin yacr
  --features tauri/custom-protocol`），前端 `npm run build`（Vite，dist 内嵌进二进制后重编）。
- 截图：`org.freedesktop.portal.Screenshot`（非交互，1920×1080 PNG）。
- 域切换/选择/切选项卡：环境变量启用的 `YACR_PROBE_CAD_SCRIPT` 驱动，在真实 webview 中调用
  `cad_set_application_domain` / `cad_command`，并用 DOM `.click()` 切换 ribbon 选项卡。
  **这是合成 IPC，不是真实鼠标操作**；截图本身是真实窗口/真实合成器输出。

## 3. 截图证据

| 文件 | 内容 |
|---|---|
| `docs/evidence/bim-revit-ui-2026-12-03/01-before-old-bim.png` | 复刻前基线：旧 10 选项卡 ribbon、通用 `<details>` 托盘、无视图控制栏 |
| `docs/evidence/bim-revit-ui-2026-12-03/02-architecture.png` | 复刻后：14 选项卡（文件蓝块）、建筑页、左侧属性 + 项目浏览器、左下视图控制栏 |
| `docs/evidence/bim-revit-ui-2026-12-03/03-contextual-modify.png` | 选择 1 个实体后自动出现的绿色“修改”上下文选项卡 + 真实实例属性行 |
| `docs/evidence/bim-revit-ui-2026-12-03/04-view.png` | 视图页：BIM 视图/图形/创建/导航/可见性/窗口 |
| `docs/evidence/bim-revit-ui-2026-12-03/05-systems.png` | 系统页：机械/卫浴/电气/系统检查（全部具名 pending） |
| `docs/evidence/bim-revit-ui-2026-12-03/06-steel.png` | 钢铁页：连接/制作图元/修改器/参数化切割/工作平面（全部具名 pending） |

截图对应的脚本读回（`window.__yacr_cad_script`）显示
`domain = "bim"`、14 个选项卡标签为
`文件, 建筑, 结构, 钢铁, 预制, 系统, 插入, 注释, 分析, 体量和场地, 协作, 视图, 管理, 附加模块`。

## 4. 命令与结果

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit)` | exit 0 |
| `(cd apps/desktop-ui && node --test test/bim-domain.test.ts test/bim-dock.test.ts test/bim-viewbar.test.ts)` | 27 tests, 27 pass |
| `(cd apps/desktop-ui && npm test)` | exit 0；2235 tests, 2235 pass（含 `tsc` 与 plugin-api 工程） |
| `python3 scripts/check-i18n.py` | `i18n OK: 4220 keys, 2 catalogs, keys/placeholders consistent` |
| `python3 scripts/check-architecture.py` | `Architecture OK: 41 packages, acyclic and core boundaries intact` |
| `python3 scripts/check-file-size.py` | **FAILED**：3 个既有 Rust 文件超 1000 行（`cad-cli-tools/tests/section_props.rs`、`cad-app/src/tests/drawing/section_props.rs`、`cad-app/src/app_section_props.rs`），均非本轮改动文件；本轮新增前端文件全部 < 1000 行 |

未运行：`cargo fmt`/`clippy`/workspace 全量测试（本轮无 Rust 源码改动；仅重编 `app-linux`
嵌入新前端）；Windows/macOS/Android/Web 运行。

## 5. 证据边界

- 只验证 Linux GNOME Wayland + Quadro P620 + scale=1 的有界运行；**不是** GPU、像素、性能或
  多显示器验收。
- 选项卡切换与选择是合成 DOM/IPC 驱动，不是鼠标验收；“真实鼠标点击未验证”。
- 底部状态栏仍是本应用的制图状态栏，未改成 Revit 状态栏；没有停靠/浮动/拖动重排。
- 未实现的内核工具保持具名 pending（墙体/门窗/族/钢筋/房间/MEP/钢结构/预制/工作共享等），
  截图中的禁用行不是“已实现”。
- `file-size` 的 3 个失败为仓库既有债务，本轮未修改这些文件。
