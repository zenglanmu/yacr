# 机械设计域 UI / 能力复刻第 210 轮验收（2026-12-28）

本轮 1 条 lane（`frontendbomgrammar`，前端命令行准入：为机械域 34 个带参命令补齐 `ARGUMENT_COMMANDS` 本地语法，修复“面板能发、命令行键入被 `command.unsupported` 本地拒绝”的断点；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `c81359269`） | **前端 34 个机械域带参命令语法**（8 文件）：审计对比 Rust `ARGUMENT_SELECTORS`（311）与前端 `ARGUMENT_COMMANDS`（246）→ 补 34 个：BOM 13（BOMSET/BOMDELETE/BOMINSERT/BOMCOPY/BOMMOVEUP/BOMMOVEDOWN/BOMSORT/BOMCOLUMN/BOMDERIVED/BOMTEMPLATE/BOMTEMPLATESAVE/BOMTEMPLATEAPPLY/BOMTEMPLATEDELETE）、图纸 6（DRAWTITLE/DRAWDIM/DRAWVIEW/SECTIONVIEW/DETAILVIEW/DRAWNOTE）、特征/基准 7（FEATUREEDIT/FEATURESUPPRESS/FEATUREUNSUPPRESS/ROLLBACK/DATUMPLANE/DATUMAXIS/DRAFTCHECK）+ THICKEN、焊件 7（STRUCTURALMEMBER/ENDCAP/GUSSET/WELDBEAD/WELDPROFILE/ENDTRIM/WELDSYMBOL）；新 `argument-bom-grammar.ts` 546 行（`BOM_ARGUMENT_COMMANDS` 13 + `MECHANICAL_DRAWING_ARGUMENT_COMMANDS` 21）；`argument-commands.ts` 993→**999 行**（1 import + 2 spread 行）；语法镜像 Rust parser（详见 compat 第 210 轮段/验证文档 §6 风险）；`ARGUMENT_COMMANDS` 精确列表测试同步（3 个 246→280；design-table 计数 280 + 末键 `EXTRUDECUT`→`WELDSYMBOL`）；新 `argument-bom.test.ts` 419 行（34 选择子矩阵、43 admitted、19 unsupported、域归属断言；测试内 `EXTRA_HOST_NAMES` 补 catalog 缺项）；无 Rust/i18n 改动（11036）；仍缺 `ROLLFORWARD`（无合法带参形式）与 shared/基座 44 个（未改）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r210-frontendbomgrammar.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 命令行可以键入这些机械命令并带参数执行（此前只有面板按钮可用，键入会被前端本地拒绝）：
  BOM 编辑与模板类 13 条、工程图视图/尺寸/注释类 6 条、特征编辑/抑制/回滚/基准/拔模检查/
  加厚 8 条、焊件与焊缝符号 7 条；参数格式按各命令既有语法校验（非法参数仍在本地提示不支持，
  语义错误由宿主给出），原有 246 条命令语法保持不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)          PASS 6660 passed / 0 failed（含 tsc；较上轮 +38）
(cd apps/desktop-ui && npm run build)     PASS（vite 构建成功）
cargo fmt --all -- --check                PASS（Rust 未改）
python3 scripts/check-i18n.py             PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py        PASS 7441 files, limit 1000
python3 scripts/check-file-naming.py      PASS
python3 scripts/check-command-docs.py     PASS 0 mismatches
python3 scripts/check-architecture.py     PASS 42 packages
python3 scripts/check-fixture-manifest.py PASS 50 fixtures
```

未运行：Rust `cargo check`/`cargo test`/clippy（本轮无 Rust 改动，沿用上一轮 5299/1583/403/608/72/712/744 基线证据）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 217 → **218**）；`.ymodel` minor 保持 **97**。

边界：未加 `CASE_PRESERVING_ARGUMENTS`（文件范围不含 `command-text.ts`）——命令行整行规范化会把文本尾部大写（BOMSET PART/额外列值、BOMINSERT part、BOMCOLUMN/BOMDERIVED header、BOMTEMPLATE HEADER、模板名、DRAWTITLE/DRAWNOTE 文本、基准名、WELDPROFILE 名等）发到 host；与现有 GEOMTOL/SURFACEFINISH/HOLECALLOUT 一致，面板直发不受影响（后续可补）；`command-domains.ts` mechanical 表仍未列 BOMINSERT/BOMCOPY/BOMMOVEUP/BOMMOVEDOWN/BOMSORT/BOMCLEAR/BOMRENUMBER/THICKEN（当前按 shared base 各域准入）；少数谓词比会话解析器略严（只拒 host 必拒行）；BOMTEMPLATE 数值/表头范围、模板名正则/存在性、列/派生源存在性、QTY 1e6 上限等仍归 host；`DRAWTITLE` 空文本与 `title` 单字段被接受（会话/host 同）；shared/基座 44 个缺参命令未改；`argument-commands.ts` 999 行（仅余 1 行）、`argument-bom-grammar.ts` 546 行、`argument-bom.test.ts` 419 行；`mechanical-hole.test.ts` 996 行、`command_payload.rs` 999 行、`command_id/extended.rs` 1000 行、`command_id/ids.rs` 999 行、`app_drawing_detail.rs` 995 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
