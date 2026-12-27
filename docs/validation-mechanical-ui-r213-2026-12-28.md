# 机械设计域 UI / 能力复刻第 213 轮验收（2026-12-28）

本轮 1 条 lane（`mechanicalcatalog2`，前端命令目录：补齐剩余 21 个机械域真实命令的目录行与双语标签，命令面板/建议可搜索；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `89aa8f6d9`） | **机械域命令目录剩余 21 行**（10 文件）：`catalog-mechanical.ts`（37→61 行，共 43 行；本轮追加末尾）：BOMSET/BOMDELETE/BOMTEMPLATE/BOMCOLUMN/BOMROLLUP/BOMDERIVED/BOMTEMPLATESAVE/APPLY/DELETE、FEATUREEDIT/FEATURESUPPRESS/FEATUREUNSUPPRESS/ROLLBACK/ROLLFORWARD、STRUCTURALMEMBER/ENDCAP/GUSSET/WELDBEAD/WELDPROFILE/ENDTRIM/WELDSYMBOL；i18n 两目录各 +21 键（11058→**11079**）；`draw.kind` 非 hint 标签 909→930、hint 752 不变；`pending-copy`/`detail-ellipse-panel`/`detail-scale` 11079；`ui-copy-clean-batch5` 909→930；`batch10` LABEL_COUNT 909→930 + 两 digest 更新；`mechanical-catalog.test.ts`（134→157）`NEW_ROWS` 43 行 + `slice(-43)` 断言；`NEW_OWNERS` 共享基座测试保留；21 个名字此前已在 `HOST_NAMES` 与 `MECHANICAL_COMMANDS`，未改；`catalog.ts`/`command-domains.ts`/Rust 未改。 |
| 主控修复 | WELDSYMBOL 目录图标 `hatch`→`pencil`（`hatch-tool-copy-pattern.test.ts` 要求 `hatch` 图标只属 hatch 家族精确列表；改 pencil 并同步新测试期望）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r213-mechanicalcatalog2.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 命令面板/命令建议现在也能搜到并显示这 21 个机械域命令的中英文名称与图标：材料明细表行编辑/删除、
  材料明细表格式/列/汇总/派生列/模板保存应用删除、编辑特征、抑制/解除抑制、回滚/恢复回滚、结构构件/
  端盖/角撑板/焊缝/焊件轮廓/端部修剪/焊缝符号；`SCENE` 作为 concept 共用命令不重复列出；命令的可执行性
  仍由宿主词表与域准入决定；BOM 行编辑与加厚仍保持共享基座（各域可用）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)          PASS 6677 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)     PASS（vite 构建成功）
cargo fmt --all -- --check                PASS（Rust 未改）
python3 scripts/check-i18n.py             PASS 11079 keys, 2 catalogs
python3 scripts/check-file-size.py        PASS 7444 files, limit 1000
python3 scripts/check-file-naming.py      PASS
python3 scripts/check-command-docs.py     PASS 0 mismatches
python3 scripts/check-architecture.py     PASS 42 packages
```

未运行：Rust `cargo check`/`cargo test`/clippy（本轮无 Rust 改动，沿用上轮 5299/1583/403/608/72/712/744 基线证据）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 220 → **221**）；`.ymodel` minor 保持 **97**。

边界：目录行只负责展示/搜索，真实可执行仍由宿主词表与域准入决定；21 行追加在 `catalog-mechanical.ts` 末尾（旧 43 行 index 不变；`argument-commands.ts` 999 行、`mechanical-hole.test.ts` 996 行未动）；`SCENE` 属 concept 共用未补；BOM 行编辑/THICKEN 仍共享基座（插件子模块 ownership 镜像未改）；`draw.kind` 标签计数 930 与两 digest 后续再增需同步；i18n 两 JSON 各 11081 行（含花括号，不属代码门禁）；`catalog-mechanical.ts` 61 行、`mechanical-catalog.test.ts` 157 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
