# 机械设计域 UI / 能力复刻第 226 轮验收（2026-12-28）

本轮 1 条 lane（`uicopysync`，仅 i18n 文案 + 测试：同步 `drawing.tables.export_hint`/`export_placeholder`、`drawing.item.model_items.hint`、`hole.hint` 与当前能力一致，清理内部码/过时描述；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `fd0c39a7a`） | **用户可见提示文案同步**（4 文件）：`zh-CN.json`/`en.json` 四键更新（见下）；`mechanical-hole.test.ts`（990→**992 行**）新增两条 `hole.hint` 含自定义公制断言；`docs/validation-mechanical-ui-r226-uicopysync.md`。无 Rust 代码/命令 ID/schema/minor/插件/依赖；i18n 键数保持 11083。 |
| 本轮验证 | 本文件 + lane 验证文档；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- Drawing Tables 面板导出提示改为说明“输入 CSV 路径后点击对应导出按钮，可导出焊件切割清单/材料清单/
  图纸清单/修订表”，占位路径改为通用的 `/tmp/table.csv`；焊件切割清单按钮标签不变。
- “模型项目”提示准确描述现行能力：直线线性尺寸、圆直径（Ø）、圆弧半径（R）、完整椭圆长轴直径（Ø）；
  仅顶层模型可见几何、跳过图纸复制图层与重复几何、曲线尺寸越界跳过该项、超过 64 条提示上限并拒绝写入、
  静态不关联；不再出现内部错误码。
- 孔提示在标准螺纹名单后补充自定义公制 `M<公称直径>x<螺距>`（底孔直径为公称直径减螺距）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)          PASS 6752 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)     PASS
python3 scripts/check-i18n.py             PASS 11083 keys, 2 catalogs
python3 scripts/check-file-size.py        PASS 7470 files, limit 1000
python3 scripts/check-file-naming.py      PASS
python3 scripts/check-command-docs.py     PASS 0 mismatches
python3 scripts/check-architecture.py     PASS 42 packages
```

未运行：Rust `cargo check`/`cargo test`/clippy（本轮无 Rust 改动，沿用上一轮 5334/1608 等基线）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主，UI 面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、i18n 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 231 → **232**）；`.ymodel` minor 保持 **97**；无 schema 变更。

边界：仅三个提示键（及一个占位键）文案变化；`drawing.tables.export`（焊件切割清单按钮）与 `weldment.panel.cutexport.placeholder` 保持原值；`hole.hint` 标准名单逐字不变、仅末尾补自定义公制句；`mechanical-hole.test.ts` 现 992 行（距上限 8 行）；`ui-copy-clean-batch*` 仅统计 `draw.kind.*` label，不受本次 hint 文案影响；`pending-copy` 键数 11083 不变；文案面向用户、未引入参考品牌或内部错误码（`drawing.item.model_items.hint` 已移除旧 `drawitem.cap`）；`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
