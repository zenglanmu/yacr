# 机械设计域 UI / 能力复刻第 216 轮验收（2026-12-28）

本轮主控先用项目自带截图基础设施做真实宿主截图探针（发现并记录 bug），再派 1 条 lane（`paper2dview`，Rust cad-app：纸面空间从 3D 视图切入时进入 2D 平面并框住图纸；worktree 隔离，完成后清理），主控合并、修复并重截截图验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `1ddb389a4`） | **纸面空间进入 2D 平面**（7 文件）：`framing_rect.rs`（328 行）：`fit_active_space` 检测 `SpaceId::Paper(_)` → 无论当前 2D/3D 都 `framing_rect → plan_camera` 并写 `ViewMode2d3d::TwoD { saved }`；3D→纸面 plan 眼高取 saved 2D `eye.z`（saved 不可用回退 `Camera::top_view_2d().eye.z`）；模型空间语义不变；`layout_command.rs`（659 行）`LAYOUTMERGE` 后重框目标纸面；`space.rs` 文档；`AGENTS.md` 语义句；新 `tests/drawing/paper_view.rs` 488 行 8 项（MAKEDRAWING/SPACE/LAYOUT SET/NEWSHEET/两纸切换/纸面 FIT 回 2D + ZOOM PREVIOUS 恢复 3D/LAYOUTMERGE/模型 3D FIT 保持 3D 对照）；无前端/i18n/命令 ID/schema/minor/诊断码变更；旧测试无需改。 |
| 本轮证据 | `docs/evidence/mechanical-ui-r216-2026-12-28/`：`probe-r216-drawing-annotations.js`、`r216-drawing-annotations-before.png/.log`（修复前：paper 但 3D 线框）、`r216-drawing-annotations.png/.log`（修复后：A4 图纸 2D 显示）、`r216-drawing-open.png/.log`（打开已有 2D 图纸对照）；主控验证记录见 §4。 |

## 2. 本轮用户可见变化

- 在三维零件/装配文档里运行“新建图纸”（`MAKEDRAWING`）或切到已有图纸（`SPACE`/布局页签/`NEWSHEET`/`LAYOUT SET`/`LAYOUTMERGE`）时，视图现在进入图纸的 2D 平面并框住 A4 图纸（此前会停在 3D 透视，画面继续显示 3D 零件，看不到图纸和刚生成的注释）；在图纸空间执行“缩放范围/适合窗口”也会回到 2D 纸面；模型空间的 3D 适合窗口仍保持 3D 视角。
- 真实界面证据：新建图纸并在图纸空间执行标注命令（气泡、基准特征、形位公差、表面粗糙度、孔标注、注释）后，图纸边框、标题栏（YACR DRAWING / SHEET 1/1 / SCALE 1:0.05）、投影视图与注释可见（见 §4 截图；软件渲染，1600×931 内容区）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo test -p cad-app --lib paper --locked                         PASS 108 passed
cargo test -p cad-app --lib fit --locked                           PASS 71 passed
cargo test -p cad-app --lib drawing --locked                       PASS 2649 passed
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib --locked                               PASS 5307 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1583 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                            PASS 403 passed
cargo test -p cad-db --lib --locked                                PASS 608 passed
cargo test -p cad-constraint --lib --locked                        PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked                PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1          PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
python3 scripts/check-i18n.py                                      PASS 11079 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7448 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

真实宿主截图（`scripts/capture-full.sh`，Weston headless 1600×1000 + lavapipe 软件 Vulkan，内容区 1600×931，页面内合成 IPC 由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动，非 OS 键鼠；新建 debug 宿主编译 `Compiling cad-app` 57.18s 后运行）：

| 截图 | 输入/探针 | 读回与观察 |
|---|---|---|
| `r216-drawing-annotations-before.png` | `/tmp/sw26-r94-a.ymodel`（3D 零件）+ `probe-r216-drawing-annotations.js`（MAKEDRAWING/DRAWVIEW FRONT/DRAWBOM/BALLOON/DATUMFEATURE/GEOMTOL/SURFACEFINISH/HOLECALLOUT/DRAWNOTE） | 全部命令 accepted；`documentKind=drawing`、`entityCount=43`、`activeSpaceBefore/After={paper,1}`、tabs `["工程图","草图","评估","视图","选项"]`、按钮含新建图纸/投影视图/线性标注/工程图符号/材料明细表等；**截图显示 3D 零件线框与“3D·透视”状态，A4 图纸不可见（bug 证据）**。 |
| `r216-drawing-open.png` | 已有 2D 图纸 `docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel` + r96 探针点 Sheet1 | `kind2=drawing`、`activeSpace2={paper,1}`、状态栏 2D；图纸边框/标题栏/视图正常显示（对照）。 |
| `r216-drawing-annotations.png`（修复后） | 同 before 输入与探针（重编 cad-app 后） | 全部命令 accepted、`activeSpace={paper,1}`；**截图显示 A4 图纸 2D 平面：边框、标题栏（YACR DRAWING / SHEET 1/1 / SCALE 1:0.05）、投影视图内容与上方注释可见；状态栏 Sheet1、2D**。观察：上方注释文字在该缩放下有裁切/重叠（记录为后续差距，未在本轮改动）。 |

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠 / 真实鼠标键盘交互验收（截图只用软件 Vulkan + 合成 IPC）。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁，以及 Weston headless + lavapipe（软件 Vulkan）下用项目自带 `scripts/capture-full.sh` 得到的真实宿主截屏（CAD readback + WebKitGTK snapshot，内容区 1600×931，页面内合成 IPC）；不能推广为真实 GPU、真机、物理输入、像素 golden 或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 223 → **224**）；`.ymodel` minor 保持 **97**。

边界：本轮修复仅改变视图模式/相机（`fit_active_space` 纸面分支）与 `LAYOUTMERGE` 后自动重框；模型空间 3D FIT 语义不变；`VIEW RESTORE`/`VPMAX`/`SCENE RESTORE` 显式快照恢复、`cad_set_view` 显式放置、`LAYOUT NEW/COPY`（不切空间）未改；纸面 FIT 自动切 2D 属行为变更（旧测试无冲突断言）；3D→纸面 plan 眼高取 saved 2D 相机 `eye.z`，saved 不可用回退 `Camera::top_view_2d().eye.z`；空图纸 `EmptyLayout` 仍保持相机/模式不变并报 `layout.fit_empty`；上方注释文字在缩放后有裁切/重叠（见修复后截图），未在本轮修复；`paper_view.rs` 488 行、`framing_rect.rs` 328 行、`layout_command.rs` 659 行、`space.rs` 179 行；截图仅软件渲染、非像素 golden；`argument-commands.ts` 999 行、`mechanical-hole.test.ts` 996 行、`command_payload.rs` 999 行、`command_id/extended.rs` 1000 行、`command_id/ids.rs` 999 行、`app_drawing_detail.rs` 995 行；无前端测试/构建变化（本轮前端未改）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
