# 机械设计域 UI / 能力复刻第 227 轮验收（2026-12-28）

本轮无 lane（主控直接做真实宿主探针 + 布局修复）：用项目自带截图基础设施验证 r220~r225 的表格 CSV 导出，发现 Drawing Tables 面板导出控件被 4 列 grid 挤压换行，修复为全宽堆叠并重截截图；同时验证真实宿主文件通道写出。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （主控提交） | **Drawing Tables 面板导出布局修复**：`apps/desktop-ui/src/domains/drawing/DrawingTablesPanel.tsx`（369→383 行）：CSV 路径标签（`drawing-fields__coord`，输入 100% 宽）与 4 个导出按钮（`WELDCUTLISTEXPORT`/`MATLISTEXPORT`/`SHEETLISTEXPORT`/`REVISIONTABLEEXPORT`）改为面板直接子元素全宽堆叠（同纸面表按钮），不再放进 `.drawing-fields__coords`（4 列 grid）；输入/Enter/唯一 invoke/错误提示/disabled 行为不变；无 Rust 代码改动；无命令 ID/schema/minor/i18n 变更。 |
| 本轮验证 | 本文件 + `docs/evidence/mechanical-ui-r227-2026-12-28/`（探针脚本、修复前/后 png+log）。 |

## 2. 本轮用户可见变化

- Drawing Tables 面板的导出区不再被挤成 4 列窄格：CSV 路径输入框占满面板宽度，四个导出按钮（导出切割
  清单（CSV）、导出材料清单、导出图纸清单、导出修订表）各占整行、文字不再竖排换行；面板其余内容与
  操作（坐标输入、纸面表按钮、修订区）不变。
- 真实宿主验证：在图纸文档中 `REVISION ADD` 后，`SHEETLISTEXPORT`/`REVISIONTABLEEXPORT` 真实写出 CSV
  文件（`SHEET,NAME,ENTITIES,FORMAT` + `1,Sheet1,21,A4`；`REV,DESCRIPTION,DATE,APPROVED` +
  `A,First issue,2026-12-28,QA`）；缺数据的导出（无材料/无焊件/无 BOM）按名拒绝且不写文件。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)          PASS 6752 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)     PASS
真实宿主截图（scripts/capture-full.sh，Weston headless 1600×1000 + lavapipe 软件 Vulkan，内容区 1600×931，
  probe-r227-table-exports.js，非 OS 键鼠）：
  修复前 r227-table-exports-before.png/.log：导出控件被 4 列 grid 挤压，按钮文字竖排换行
  修复后 r227-table-exports.png/.log：CSV 路径输入全宽、四个导出按钮全宽单行、提示/修订区正常
  真实文件：/tmp/r227-sheet.csv 44 B（1,Sheet1,21,A4）；/tmp/r227-rev.csv 60 B（A,First issue,2026-12-28,QA）
  拒绝：matlistexport.no_materials / weldcutlistexport.no_cutlist / bomexport.no_bom（无文件写出）
```

未运行：Rust `cargo check`/`cargo test`/clippy/fmt（本轮无 Rust 改动，沿用上一轮 5334/1608 等基线）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收（截图仅软件 Vulkan + 合成 IPC）。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、以及 Weston headless + lavapipe（软件 Vulkan）下用项目自带 `scripts/capture-full.sh` 得到的真实宿主截图与真实文件写出；不能推广为真实 GPU、真机、物理输入、像素 golden 或其它平台验收。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 232 → **233**）；`.ymodel` minor 保持 **97**；无 schema 变更。

边界：`MATLISTEXPORT`/`WELDCUTLISTEXPORT`/`BOMEXPORT` 的“真实文件写出”本轮用文档无对应数据未直接验证（已由 r220/r225 单元测试覆盖；真实宿主只验证了 SHEETLISTEXPORT/REVISIONTABLEEXPORT 写文件与三者按名拒绝）；`drawing-mechanical.ymodel` 打开时 `kind` 初始为 part（点 Sheet1 后为 drawing，与 r96 相同）；`cad_status.error` 会保留上一条成功/错误消息，拒绝详情以宿主日志 `cad command rejected:` 行为准；探针的 `drawing-bom-columns.ymodel` 首次尝试无文档打开（未深入）；`DrawingTablesPanel.tsx` 383 行；无 Rust 改动；`argument-commands.ts` 999 行、`app_drawing_detail.rs` 998 行未动。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
