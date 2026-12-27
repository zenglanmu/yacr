# 机械设计域 UI / 能力复刻第 181 轮验收（2026-12-27）

本轮 1 条 lane（`detailellipsepanel`，纯前端 + i18n：DetailPanel 增加椭圆边界输入，UI 补齐 `DETAILVIEW ELLIPSE`；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `61d7e53e5` | **DetailPanel 椭圆边界输入**（lane `detailellipsepanel`，10 文件）：`detail.ts` 新增 `detailEllipseCommand(cx, cy, rx, ry, angle?, scale?)`（cx/cy/rx/ry 有限且 rx>0、ry>0；angle 省略/空/纯空白→不输出，否则有限数追加 ` <angle>`；scale 复用 `detailScale`：空省略、合法 ` SCALE <v>`、非法 null；输出 `DETAILVIEW ELLIPSE cx cy rx ry[ angle][ SCALE s]`）；`DetailPanel.tsx` 新增椭圆 fieldset（中心 X/Y、RX、RY、旋转角（°可选），新状态均 `useState('')`；`applyEllipse` 先校验 `detailScale(scale)` 报 `scale_invalid` 再 `run(detailEllipseCommand(...), ellipse_invalid)`；按钮 `ellipse_button`）；既有圆/矩形/多边形/role=alert/notice/单 invoke 不变；i18n +8 键 `drawing.detail_panel.{ellipse_title,ellipse_cx,ellipse_cy,ellipse_rx,ellipse_ry,ellipse_angle,ellipse_button,ellipse_invalid}` 及 `hint` 更新（加椭圆与 `DETAILVIEW ELLIPSE ... [SCALE]`，保留旧子串），总数 11016→**11024**；`pending-copy.test.ts` TOTAL_KEYS 11024；新 `detail-ellipse-panel.test.ts`（helper 精确/非法；面板源扫描状态/标签/键/按钮/顺序/scale 校验/无 CJK/无新 IPC；双目录键集与总数）与 `detail-rect-panel`/`detail-poly-panel`/`detail-scale` 同步（按钮数 3→4、scale 校验计数 3→4、import 加 `detailEllipseCommand`）；无 Rust/命令/语法/后端改动，`ARGUMENT_COMMANDS` 不变；新 fieldset `drawing-detail__ellipse` 无专用 CSS（复用现有 class）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r181-detailellipsepanel.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 工程图“局部放大视图”面板新增椭圆边界一组：中心 X/Y、长半轴 RX、短半轴 RY、可选旋转角（°，留空
  为 0），并可配合面板上方的“比例（SCALE）”输入；点击“创建椭圆局部视图”即生成椭圆边界的局部
  视图（等价于命令行 `DETAILVIEW ELLIPSE cx cy rx ry [角度] [SCALE <倍率>]`）。提示文字更新说明
  椭圆边界与比例。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                  PASS 6604 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11024 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7403 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：Rust 测试/编译/clippy（本轮无 Rust 改动）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 190 → **191**）；`.ymodel` minor 保持 **97**。

边界：新 `drawing-detail__ellipse` fieldset 无专用 CSS（复用现有 class，换行/托盘高度观感未验证）；提示文字变长；椭圆面板输入不包含角度以外的额外约束（非法由 helper 本地拒绝并提示）；面板仅覆盖圆/矩形/多边形/椭圆四种边界，`SCALE` 空=自动适配；无 DOM 渲染/截图验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
