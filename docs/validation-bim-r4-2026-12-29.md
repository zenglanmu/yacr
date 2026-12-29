# BIM 域 Revit 复刻 R4：系统浏览器真实面板（2026-12-29，总第 311 轮）

范围：把 R3 的 `SYSTEMBROWSER` 从只读命令行报告扩展为 Revit 式左侧托盘 **System Browser 面板**：
按专业（机械/管道/电气）和类别显示 MEP 构件，行内“选择”经 `cad_select_entities` 选中图形；
System 选项卡的“系统浏览器”按钮改为打开该面板的 action。**用户可见文案不出现参考产品名、
不写开发说明**；不复制官方图标/截图/资源（参考帮助页面只作本地对照，不入库）。

## 1. 参考来源（Revit 2026 帮助文档）

- 2026 CHS《关于系统浏览器》：
  <https://help.autodesk.com/view/RVT/2026/CHS/?guid=GUID-66FB7394-007F-47F4-9107-A2DAAB533C77>
  （系统浏览器是单独窗口，按系统/分区/分析系统或按规程显示 MEP 构件层级；视图栏可切换显示；
  右键行可选择、显示、删除、属性；F9 打开）。
- 本轮实现的是其中的 **“全部规程”按专业文件夹 + 类别分组** 子集，放在左侧托盘面板中；
  不是独立窗口，也没有按系统名/分区/分析系统分组、列设置、右键菜单或 F9。

## 2. 本轮落地

### 2.1 纯模型（`apps/desktop-ui/src/domains/bim/system-browser-model.ts`）

- 三个专业固定顺序：机械（`duct`/`duct_fitting`/`mechanical_equipment`/`hvac_zone`）、
  管道（`pipe`/`pipe_fitting`/`plumbing_fixture`）、电气（`cable_tray`/`conduit`/
  `electrical_equipment`/`lighting_fixture`）；类别显示复用既有 `bim.item.*` 键，
  专业标题用 `bim.panel.mechanical` / `bim.system_browser.plumbing` / `bim.panel.electrical`。
- `systemBrowserGroups(rows)` 按固定类别顺序分组；只收 MEP 类别，非 MEP 行忽略；
  类别无行时省略，专业无行时 count=0；名称 trim 后空串保留为 `null`（UI 显示“未设置”），
  `entityIds` 原样保留用于选择。
- 无系统名/系统归属字段：**这是按专业和类别的分类视图**，不是真实“系统”归属。

### 2.2 分页加载（`system-browser-load.ts`）与面板（`BimSystemBrowser.tsx`）

- 新纯函数 `loadSystemBrowserRows(invoke, {maxRows, pageSize, isCancelled})`：
  - 查询过滤器只请求 11 个 MEP 类别（`SYSTEM_BROWSER_CATEGORIES`），因此 1000 行上限与宿主
    `total` 都作用于 **MEP 集合**；一个含上千墙/门/柱的文档不会再把 MEP 行挤出窗口、
    误报“没有 MEP 构件”。上限 `MAX_SYSTEM_BROWSER_ROWS=1000`，`total > loaded` 时
    `truncated=true` 并显示 `bim.system_browser.truncated`（已载入前 N 个 MEP 构件，共 M 个）。
  - 下一页偏移使用应答自己的 `parsed.offset + parsed.limit`（不是 `rows.length`），因此
    `parseBimQueryAnswer` 跳过畸形行时不会回退重复上一页尾部；空页/`limit<=0`/偏移不前进/
    已达到 total 时停止；行按 `bimRowKey` 去重。
  - 跨页 `databaseId`/`revision` 必须一致，不一致返回 `phase:'stale'`（`reason:'bim.stale'`），
    不混合两个文档 revision；解析失败返回 `error` + `BIM_PAYLOAD_INVALID`；抛错按
    `unsupported`/`waiting`/`error` 分类；`isCancelled` 在每次请求前后检查，取消后不再发请求。
- 面板（`BimSystemBrowser.tsx`）：
  - effect 依赖 `[documentLabel, reloadToken]`；文档标签变化或点“刷新 BIM 数据”按钮重新加载并
    取消旧请求；`documentLabel === null` 为独立 `no-document` 状态（`bim.dock.browser.no_document`），
    不再折叠成“当前图纸没有 MEP 构件”；`stale` 显示 `bim.stale`（刷新按钮可用）；
    `unsupported` 用 `bim.schedule.unsupported` + 原始 marker 的 `<code>`，`error` 用
    `bim.read_failed`；`empty` 与 `ready && mepCount === 0` 用 `bim.system_browser.empty`
    （文案说明是可显示的 MEP 类别）；`truncated` 提示在 `ready` 下始终显示（包括已加载 0 行）。
  - 列表：三个 `<details open>` 专业文件夹，`summary` 显示专业名与计数；类别行复用
    `bim-schedule__group-row`/`bim-schedule__count` 样式；构件行显示名称（或“未设置”），
    “选择”按钮在 `selecting` 或 `entityIds` 为空时禁用，否则调用
    `selectBimEntities(invoke, entityIds)`（不本地标记选中；一次只允许一个选择请求在途；
    host 拒绝经 `bim.select_failed` 显示；`invalid` 无有效图形时不伪造错误）。
  - 仍走唯一 `cad_bim_query`/`cad_select_entities` 通道；面板不缓存到全局 store，关闭重开会重读。

### 2.3 托盘/功能区/i18n

- `tray.ts` 新增 `bim.system_browser`（titleKey `bim.item.system_browser`，kind `bimSystemBrowser`），
  排在 `bim.schedule_view` 之后；`slots.ts`/`registry.ts`/`tray-body.tsx` 注册并分发该 kind。
- `bim-tabs.ts` 系统选项卡系统检查面板的 `bim.system_browser` 行由 `command: SYSTEMBROWSER`
  改为 `action: SHELL_ACTIONS.systemBrowser`；`ribbon/actions.ts` 新增 `systemBrowser`，
  `chrome/panel-actions.ts` 新增 `systemBrowser: () => focusTrayPanel('bim.system_browser')`
  （同 `schedule` 的既有模式）。`SYSTEMBROWSER` 命令仍保留，可在命令行运行。
- `test/fixtures/revit-2024-bim.json` 的 tray 清单加 `bim.system_browser`；R5 的 `MATERIALTAKEOFF` 落地后 pendingTools 共 33。
- i18n：新增 4 个键（`bim.system_browser.plumbing/empty/hint/truncated`），键数
  **11285→11289**；19 个既有键数断言文件同步。双语文案见 `crates/cad-ui-core/i18n/{zh-CN,en}.json`。
- 无新 Rust 命令、无新持久化表、无 `.ymodel` minor 变化、无新图标资源。

## 3. 验证记录（2026-12-29，Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm run typecheck)` | PASS |
| `(cd apps/desktop-ui && node --test test/bim-system-browser.test.ts test/bim-domain.test.ts test/bim-r3-registry.test.ts)` | 11 + 13 + 3 passed，0 failed |
| `(cd apps/desktop-ui && npm test)` | 6884 passed / 0 failed（含 tsc 多工程；含 R4 面板/加载器与 R5 材质提取前端用例） |
| `cargo test -p cad-app --lib --locked` | 5847 passed，0 failed，3 ignored（含 R5 `MATERIALTAKEOFF` 4 项） |
| `cargo test -p cad-ui-core --lib --locked` | 1685 passed，0 failed，1 ignored（i18n JSON 变动后复跑） |
| `python3 scripts/check-i18n.py` | OK，**11289 keys** |
| `python3 scripts/check-file-size.py` | OK（8638 files，limit 1000） |
| `python3 scripts/check-architecture.py` / `check-file-naming.py` | OK（42 packages / 无非法命名） |

新增测试 `test/bim-system-browser.test.ts` 11 项：三专业固定顺序与 11 类别映射、分组/去重/忽略非 MEP/空名/
大小写折叠、空/非 MEP 行三空专业、加载器只按 MEP 类别过滤与按应答窗口翻页/1000 上限截断、畸形行跳过后的
偏移（offset+limit）、empty/stale/unsupported/waiting/error 六类结果、取消后不再发起请求、托盘 kind/功能区
action/PANEL_ACTIONS 聚焦、注册表接受新 kind 拒绝未知 kind、面板与加载器源码契约（状态/刷新/禁用/选择）、
四键双语与 `{loaded}`/`{total}` 模板。

## 4. 真实宿主 GUI 证据（合成 IPC/点击，非 OS 键鼠）

- 证据目录 `docs/evidence/bim-r4-2026-12-29/`（1 PNG + log + README）；探针
  `scripts/lib/linux-bim/r4-evidence.js`；驱动 `scripts/capture-full.sh --no-build`；
  Wayland + Vulkan adapter `Quadro P620`（discrete_gpu）。
- 探针在 `bim` 域创建 6 个 MEP 构件（DUCT×2、PIPE、CABLETRAY、CONDUIT、MECHANICALEQUIPMENT），
  点击 `系统` 选项卡与 `系统浏览器` 功能区按钮并截图；日志 `cad command rejected` 计数 0，
  `entityBefore=4`→`entityAfter=10`，`browserPresent=true`、`browserDisciplines=3`、
  `browserCategories=5`、`browserRows=6`；点击第一行“选择”后 `cad_status.selection.count=1`。
  面板文本包含“6 个构件 / 机械 3 / 风管 2 / D1 / D2 / 机械设备 1 / AHU 1 / 管道 1 / P1 /
  电气 2 / 电缆桥架 1 / T1 / 线管 1 / C1”。
- 目视核对（实体网格白底 ink 修复后重拍）：左侧托盘出现“系统浏览器”面板，含提示、“刷新 BIM 数据”
  按钮、6 个构件、机械/风管计数与 D1/D2 行、两个“选择”按钮；画布中对应风管被选中高亮（橙色），
  其余实体显示为灰色明暗面而不再纯黑。截图为布局/行为证据，**不做像素 diff、着色或性能结论**；
  修复细节与边界见 `validation-render-ink-2026-12-29.md`。

## 5. 未运行 / NOT VERIFIED

- 全量 workspace 测试、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 真实 OS 键鼠、键盘 Tab/Enter 路径、面板关闭重开/文档切换的真实交互：仅由源码契约覆盖，
  未在真实宿主逐个验证；合成 DOM 点击不是真实键鼠。
- 真实“系统”归属（Revit 的主/次系统、分区、分析系统）、系统浏览器独立窗口/列设置/右键菜单/F9、
  超过 1000 行的完整展示：**未实现或未验证**；截断提示已显式呈现。
- 本轮未重跑 `check-command-docs`/`check-fixture-manifest` 等全量门禁（仅上面列出的门禁）。
