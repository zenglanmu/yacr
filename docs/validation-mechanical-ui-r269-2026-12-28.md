# 机械设计域 UI / 能力复刻第 269 轮验收（2026-12-28）

本轮 2 条并行 UI lane（`ribbonmarkup`：工程图上下文 Markup/Layout 页签；`holethreadgroup`：孔面板标准螺纹下拉按系列 optgroup 分组），worktree 隔离、分别提交，主控合并解决 i18n 总计冲突并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `4ea3649f3`） | **Markup/Layout 页签**（18 文件）：`ribbon.ts` 575 行新增两个 drawing-only 页签（Markup 12 行、Layout 6 行，全是既有真实 command/action，无 pending）；全量九页、drawing 七页、简化四页不变；4 个 i18n 键；测试同步（domain/help/simplified/fixture）；新 `mechanical-markup-layout-tabs.test.ts` 345 行；`AGENTS.md`。 |
| （cherry-pick `51ad26218`） | **孔螺纹下拉分组**（19 文件）：`hole.ts` 428 行新增 `THREAD_GROUPS`（26/23/9/9/9）、`HolePanel.tsx` 289 行改 `<optgroup>`（选项值/文本/选择行为不变）；5 个 i18n 键；12 个旧测试同步；新 `mechanical-hole-thread-groups.test.ts` 188 行；`AGENTS.md`。 |
| 主控合并修复 | 两 lane i18n 合计最终 **11115** 键：冲突的 7 个总计测试统一 11115；`mechanical-help-center.test.ts` 同步 candidates 140/backed 10/visible 45、visible 列表加 `command:LAYOUT LIST`、backed 列表加 `draw.kind.layout.hint`；`mechanical-markup-layout-tabs.test.ts` 面板/行唯一性按 ribbon 与 menu 分别断言、新增行 id 不与自身集合比较；两条 lane 验证文档追加主控合并节。 |
| 本轮验证 | 本文件 + 两条 lane 验证文档；本轮仅前端/i18n，未新增截图探针（UI 观感 NOT VERIFIED，如实记录）。 |

## 2. 本轮用户可见变化

- 工程图文档的 CommandManager 顶部现在出现 **Markup** 与 **Layout** 两个页签：Markup 提供符号面板、注释、气泡、基准/形位公差/表面粗糙度/孔标注/焊缝符号、智能尺寸、模型项目、中心标记/中心线；Layout 提供新建图纸、布局列表、BOM、标准三视图、图纸表格、视图调色板。按钮全部走既有真实命令/面板动作，无占位。零件/装配体上下文不出现这两个页签，简化界面仍保持原有四页。
- “孔”面板的标准螺纹下拉改为按 **Metric / Inch / BSPP / BSPT / NPT** 五组显示（76 项不变），选项文本/值与选中后自动填充行为完全不变，便于在大量螺纹标准中查找。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                   PASS 6801 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
cargo test -p cad-ui-core --lib --locked                           PASS 1637 passed / 0 failed / 1 ignored
python3 scripts/check-i18n.py                                      PASS 11115 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7526 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

本轮无 Rust 代码改动（`cad-ui-core` i18n JSON 沿既有 Rust 测试基线通过）；未运行其他 crate 全量、`cargo check --workspace`、`cargo fmt`/clippy（无 Rust 源改动）；`cargo build -p app-linux`/宿主探针截图、`cargo test --workspace --locked`、web/wasm 构建、其它平台交叉编译、真实 GPU/物理显示器/OS 键鼠验收均 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试/构建（含 tsc）、`cad-ui-core` 库测试、i18n/文件门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控合并节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 274 → **276**：Markup/Layout 页签 + 孔螺纹分组）；`.ymodel` minor 保持 **99**；无 schema 变更；i18n 11106 → **11115**。

边界：Markup/Layout 行均为既有真实命令/动作（`DRAWNOTE`/`BALLOON`/`DATUMFEATURE`/`GEOMTOL`/`SURFACEFINISH`/`HOLECALLOUT` 为参数化命令，无参 ribbon 行派发后由宿主既有参数诊断拒绝，无假按钮/pending）；`LAYOUT LIST` 为已注册 selector；两页签只在 drawing 上下文显示、简化界面不增加；Help Center 由新增 command 条目（7 个首次出现 command）计数 168→175 行，候选/回退计数已同步；孔面板 `THREAD_STANDARDS` 仍显式拼接 76 项，后续新增标准表需同时更新 `THREAD_STANDARDS` 与 `THREAD_GROUPS`；`mechanical-hole.test.ts` **998 行**（距 1000 仅 2 行）；`ribbon.ts` 575、`hole.ts` 428、`HolePanel.tsx` 289、`help-center.test.ts` 989；未做 DOM 像素对比/截图。
