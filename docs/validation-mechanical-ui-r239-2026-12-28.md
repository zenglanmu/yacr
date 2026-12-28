# 机械设计域 UI / 能力复刻第 239 轮验收（2026-12-28）

本轮 1 条 lane（`viewpaletterotate`，前端 + i18n：View Palette 增加“旋转角度（度，可选）”输入，把上一轮 `DRAWVIEW ROTATE` 暴露到界面；worktree 隔离，完成后清理），主控合并并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `e70e495e5`） | **View Palette 旋转输入**（14 文件）：`view-palette.ts` 107 行 `viewPaletteCommand(direction, scaleText='', rotateText='')`；`ViewPalette.tsx` 208 行新增 rotation state/输入/独立错误；`drawing-view-palette.css` 156 行加 `__rotation-error` 局部样式；i18n +2 键（11095→11097）；`view-palette.test.ts` 196 行、`drawing-view-palette.test.ts` 334 行、i18n 总数测试同步；`AGENTS.md` View Palette 句。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r239-viewpaletterotate.md`；本轮无截图探针（helper/源扫描测试钉住）。 |

## 2. 本轮用户可见变化

- Drawing 视图调色板（View Palette）在“视图比例”下方新增“旋转角度（度，可选）”输入：留空/0 等同不旋转；
  填任意有限角度（如 90、-30）后点击视图按钮会生成带旋转的 `DRAWVIEW <方向> [SCALE <k>] [ROTATE <deg>]`
  （旋转作用于所选方向视图副本，顶视不动）；旋转非法（非数字/非有限）在本地提示“旋转角度必须是有限数字。”
  且不派发；比例与旋转的错误各自独立显示；`STANDARD` 三视图填旋转时由宿主拒绝并显示原因。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)          PASS 6761 passed / 0 failed（含 tsc；较上轮 +3）
(cd apps/desktop-ui && npm run build)     PASS（含 build:plugins）
python3 scripts/check-i18n.py             PASS 11097 keys, 2 catalogs
python3 scripts/check-file-size.py        PASS 7487 files, limit 1000
python3 scripts/check-file-naming.py      PASS
python3 scripts/check-command-docs.py     PASS 0 mismatches
python3 scripts/check-architecture.py     PASS 42 packages
```

未运行：Rust `cargo check`/`cargo test`/clippy/fmt（本轮无 Rust 改动，沿用上一轮 `cad-app --lib` 5403 / `cad-ui-core --lib` 1612 等基线）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主，UI 观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建（含插件 bundle 重新生成）与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 243 → **244**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：旋转输入仅前端组合命令，宽度/布局复用既有 `drawing-view-palette__scale` 类（CSS 仅加 rotation-error 局部规则）；`STANDARD`+非空旋转本地不拦截（host `drawing.view_rotate` 拒绝显示在既有 error 区）；`type="number"` 浏览器可能阻止非数字键入（与既有 scale 输入一致）；输入值 canonical 由 `String(Number(...))` 生成（`2.50`→`2.5`、`-0`→`0`）；`view-palette.ts` 107 行、`ViewPalette.tsx` 208 行、`drawing-view-palette.css` 156 行、`view-palette.test.ts` 196 行、`drawing-view-palette.test.ts` 334 行；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行、`mechanical-help-center.test.ts` 989 行未动；无渲染/像素验证。
