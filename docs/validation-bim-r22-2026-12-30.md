# BIM 域 R22：视图样板过滤器捕获、图例刷新、图纸命令共享与样式、Manage 适配（2026-12-30，总第 329 轮）

本轮 5 个子代理并行（`r22-viewtemplatefilters`、`r22-viewfilteractiveui`、`r22-sheetdomain`、`r22-manageribbon`、`r22-legendrefresh`），`r22-registry` 统一接线（共 6 个）。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅 `/tmp` 对照，不复制资源）。

## 1. 本轮新增能力

| 能力 | 行为摘要 |
|---|---|
| 视图样板捕获/应用活动视图过滤器 | `SessionState` 新增 `active_view_filters`（排序去重）；`VIEWFILTER APPLY` 成功后加入活动列表（0 匹配也加入）、`CLEAR` 清空隐藏集与活动列表、`DELETE` 同步移除活动项。`tables/view-templates.json` 行新增可选 `filters: string[]`（0..=64 项、每项 trim 1..=64 无控制、严格排序无重复）；任一行带该字段写 minor **113**（`FORMAT_MINOR_VIEW_TEMPLATE_FILTERS=113`、`FORMAT_MINOR=113`；<113 带字段 `unsupported_minor`，旧行无字段保持旧档位；与 109/110/111/112 共存 113）。SAVE 捕获活动列表（总写 `filters`，空 `[]`）；APPLY 先校验模板过滤器在当前 `view_filters` 表均存在（缺失 `viewtemplate.filter_missing` 零状态变化），再按现有顺序应用 shadows/scale/style/view_range/detail，最后按 `ViewFilter::matches` 把匹配实体加入隐藏集（不写文档/不抬 revision），活动列表替换为模板列表；旧模板无字段不改；隐藏集叠加不清除既有隐藏（已文档化）。状态投影 `cad_status.activeViewFilters`（`None` 无活动，有则排序列表；前端解析）。 |
| 视图过滤器面板活动高亮 | `BimViewFilters` 读取 `shell.status.activeViewFilters`，对活动过滤器列表项加 `is-active`/`data-applied="true"`/`aria-current="true"`（保留原选择 `aria-pressed`），CSS 浅蓝底 + 左侧色条 + 圆点；无 active 时 DOM 与旧一致；无新 i18n 键。 |
| 图例刷新 `LEGENDREFRESH <name...>` | `LEGEND` 新图例 BIM 身份新增 `Legend Data` pset（`EntityCount`/`Entities` 分块，同 Schedule Data 规则）；`LEGENDREFRESH` 按 category `legend` 先精确 BIM name 再 Title 查找（多候选最小 id），按当前 `BimDefinition::Type` 定义用旧 origin/旧 Title/旧自动名重建同布局新图例（旧实体/旧 BIM 全替换、新实体新 id），一事务/一步 undo/redo；旧图例无 `Legend Data` → `legendrefresh.legacy`；拒绝 `legendrefresh.payload/name/not_found/legacy/table` 与 `legend.empty`；诊断 `legendrefresh.applied`。 |
| 工程图命令共享与 BIM 样式 | 前端 `MECHANICAL_COMMANDS` 移除 `NEWSHEET`、`SHEETFORMAT`、`DRAWTITLE`、`DRAWDIM`（84→80），成为四域共享基座命令；BIM 命令行可准入使用。`style.css` 的 `.drawing-sheets*`/`.drawing-sheet-format*`/`.drawing-fields*` 规则改为 `:root[data-domain="mechanical"] ..., :root[data-domain="bim"] ...` 双作用域（concept Make2D 覆盖保留），BIM 图纸/标题栏面板获得格式条、按钮、行等完整样式。插件镜像 mechanical 集合同步移除四项。 |
| Manage 页签 1920 fit 契约 | 抽取共享 `test/helpers-bim-ribbon.ts` 度量/宽度计算 helper；`bim-ribbon-manage-fit.test.ts` 按真实 CSS 度量计算 Manage 五面板总宽 **1059.5px ≤1920**（余量 860.5px），无溢出 cue；800px 仍分页；Architecture 修改面板 fit 断言保留无回归。`ribbon.css` 无需改动。 |

## 2. 注册、计数、i18n 与文案

- 基础 `CommandId` 新增 `LegendRefresh`（**454→455**，Work-only）；`ArchCommand::LegendRefresh(LegendRefreshInput{name})`；`app_arch.rs` 注册 `legend_refresh`；`tests/drawing/mod.rs` 注册 `bim_r22_legend_refresh`。
- cad-ui-core：`command_table/r20.rs`（LEGENDREFRESH）；`ARGUMENT_SELECTORS` 在 SCHEDULEREFRESH 后 +1；新 `bim_r20_arguments.rs`（name trim 后传递，空名 app 校验）；`command_vocabulary` +1；`EXPECTED_COMMAND_COUNT` **454→455**；snap_grid selector 列表 +1；旧尾片断言同步（round18 `len-8..len-5`、round19 `len-5..len-4`、round20 `len-4..len-2`、round21 `len-2..len-1`、round22 `len-1..`）。
- 前端：`ARGUMENT_COMMANDS` **417→418**（末项 `LEGENDREFRESH`）；grammar `isLegendRefreshArgument`（≥1 token、trim 1..=64 无控制、requiresArgument）；catalog labelKey `bim.dock.tabs.legends` + icon `bimColorFillLegend`；command-domains BIM_COMMANDS/command-text/helpers 同步；精确列表/长度/registry/command-suggestions 同步。
- i18n 键数保持 **11459**（本轮无新键）；`bim-r13-ui-registry`/`bim-r16-registry` 键集合不变（activeViewFilters 为状态字段非 i18n）。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` BIM 集合加 `LEGENDREFRESH`；mechanical 集合移除 `NEWSHEET/SHEETFORMAT/DRAWTITLE/DRAWDIM`（子模块提交 + gitlink）。
- 修复：viewtemplatefilters 合并后无编译错误；legendrefresh 测试 `entity.space` E0507 移出共享引用 → 拆成独立断言；sheetdomain 测试 `drawing-sheet-apply-all` 选择器组解析假失败 → 改 CSS 规则解析；`registered-after.ts` 仍把 NEWSHEET 列 mechanical → 改为共享基座断言；cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6244 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1815 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **696 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；全量集成测试通过 |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7416 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11459 keys** |
| `check-file-size.py` | OK，**9005 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r22-2026-12-30/`：`01-filters.png`、`02-sheets.png`、`03-legend.png` + 3 log + README；探针 `scripts/lib/linux-bim/r22-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-filters.png`：执行 `SCOPEBOX 0 0 4 3 Zone`、`VIEWFILTER ADD Boxes scope_box PARAM Name Zone`、`VIEWFILTER APPLY Boxes` 全部 accepted；管理 > 视图过滤器面板列表 `Boxes` 以 `is-active` 高亮（左侧色条/浅蓝底/圆点），`activeViewFilters=["Boxes"]`。
- `02-sheets.png`：在 BIM 域命令行执行 `NEWSHEET A3`、`DRAWTITLE TITLE MAIN` 均 accepted（共享基座可用）；管理 > 图纸面板显示 2 张图纸、10 个格式按钮（A4 选中/新建 A3 Sheet1）、Layout1/Sheet1 行；图纸 Sheet1 处于激活状态（标题栏 MAIN/SHEET 2/2/SCALE 1:1 可见），样式在 BIM 下正常。
- `03-legend.png`：`LOADFAMILY synthetic-family.rfa`、`LEGEND 0 0 Types`、`LEGENDREFRESH Legend 1`、`FIT` 全部 accepted；实体数 9；画面图例 `Types` 重建为 `Family A: Type A` / `Family A: Type B` 两行。
- 三份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 视图样板过滤器：APPLY 隐藏集是叠加的，不会取消既有隐藏（无按过滤器撤销隐藏）；模板 `filters` 必须严格排序无重复；替换活动列表但不重置隐藏；缺失过滤器整命令拒绝；旧模板无字段不改；样例 `VIEWTEMPLATE APPLY` 仍受既有 scale 列表校验（未在本轮截图）。
- 图例刷新：仅刷新带 `Legend Data` pset 的新格式静态 `LEGEND` 表；旧表 legacy 拒绝；固定 8 色调色板、不读取颜色方案；`Legend Data` pset 会显示在属性面板；相同条目仍重建；按 Title 多候选最小 id；4 KiB 分块仅测试大 id 场景。
- 图纸命令共享：仅移动 NEWSHEET/SHEETFORMAT/DRAWTITLE/DRAWDIM；MAKEDRAWING/DRAWVIEW/DRAWSMARTDIM/DRAWBOM/DRAWNOTE 等仍 mechanical；插件镜像已同步（lead 修改）；BIM 图纸/标题栏样式双作用域，未做逐像素 diff；`style.css` 6116 行（CSS 不计 file-size 扩展名）；concept Make2D 覆盖保留。
- Manage 页签 fit 按 zh-CN 1em/0.55em 估算模型（1059.5px，余量 860.5px），非真实字体度量；长 small 标签仍会省略号截断（按钮可见）；未做真实 1920/窄窗截图对照。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
