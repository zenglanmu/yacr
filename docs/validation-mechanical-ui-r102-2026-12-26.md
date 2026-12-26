# 机械设计域 UI / 能力复刻第 102 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 测试问题并验收。本轮交付：

1. **真实 `MATE SYMMETRIC`**（两个平面 B-Rep 面关于第三个平面面对称；`.ymodel` minor **83**；
   配合面板 + Quick Mates 菜单加入对称行）（`5b0720733`）。
2. **构造几何线可作 SWEEP 路径/引导线**（SWEEP profile 仍排除构造实体）（`f59b2a079`）。
3. **`DRAWNOTE x y [LEADER <tx> <ty>] <text>`** 可选引线 + 箭头；Note 面板新增可选引线目标输入
   （`cdc68238c` + 修复 `fb411e828`）。
4. **DisplayManager Lights（灯光）页**（真实两个光源；页签顺序 `appearance, lights, cameras,
   scenes, shadows, fog`）（`c67594fbd`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `5b0720733` | **对称配合**（lane `symmetric`）：`MateKind::Symmetric`（token `symmetric`；`MateTable` 校验无标量、Symmetric 行需 3 个 component id + 3 个 sub_element 键、前两组件不同、对称平面所属不得是第二组件，`assembly.mate.symmetric_reference`；`flipped` 可存）；新 `crates/cad-app/src/assembly/mate_symmetric.rs`：镜像第一面 `a1' = a1 − 2·dot(a1−p,n)·n`、`n1' = normalize(n1 − 2·dot(n1,n)·n)`；第二组件绕 anchor a2 旋转 `rotation_between(n2, n1')`（反向用既有 180° 确定性轴）再平移 `a1'−a2`；`translation.matrix_mul(rotated_about(a2))`；幂等、`has_mate` 去重；`apply_mate` 需恰好 3 个平面 Face 子元素（`MateKind::Symmetric`），其它/整组件/整实体/平面属第二组件/非 3 个 → `assembly.mate.symmetric_reference`，带标量 `assembly.mate.value`；非 Symmetric 仍只接受 2 个 ref；`MATEFLIP` → `mateflip.unsupported_kind: symmetric`；持久化组件归属 `components=[F1 实体, F2 实体, 对称平面实体]`（平面在第一组件时 `[A,B,A]`），solve/retain_valid_mates/has_mate 支持 3 组件。minor **83**：`has_mate_symmetric`、`FORMAT_MINOR_MATE_SYMMETRIC = 83`、`document_minor` 最前判定、`<83` 读 gate、`FORMAT_MINOR` 82→83、常量链/`minor.rs` 顶档/归档 pin、新 `crates/cad-store-zip/tests/mate_symmetric_minor.rs`。语法 `MATE SYMMETRIC`（`MATE SYMMETRIC 30` 拒绝）；前端 `argument-assembly-grammar.ts`、`mate-types.ts`（第 9 行 `MATE SYMMETRIC`，标签 `assembly.item.mate_symmetric`）、`mate-kind.ts`、`MateList.tsx`（对称按钮 3 选启用、其它 2 选）、Quick Mates 6 行（重合/同轴心/平行/对称/相切/更多配合）、`selection-quick-mate-options.ts`（symmetric follow-ups 空）；i18n 两键 + more_mates 文案；测试 `crates/cad-app/tests/assembly_symmetric_mate.rs`（7 项：真实 B-Rep 三 box 夹具镜像/幂等/去重/面内滑动/绕法向自由/对称平面在第一组件/快照重开/MATEFLIP/各种拒绝/查看器）、`crates/cad-ui-core` tests_mate、前端 6 测试更新。 |
| `f59b2a079` | **构造线作 SWEEP 路径/引导线**（lane `sweeppath`）：`crates/cad-app/src/app_sweep_guide.rs` 的 `plan` 按角色过滤 construction——profile 候选（闭合 LWPOLYLINE/CIRCLE/face 等）仍跳过构造实体；开放链（ARC/SPLINE/open polyline）与 LINE 行接受构造实体进入 path/guide；LINE 行携带 construction 标记延迟定角（有显式闭合轮廓时全部 LINE 组成 path；无显式轮廓时只用非构造 LINE 组成 LINE 环 profile、构造 LINE 行作 path；否则沿用 `sweep.path_missing`）；轮廓排除后拒绝仍为既有 `sweep.profile_degenerate`/`sweep.profile_missing`；非构造分支/错误码/顺序未变。测试 `crates/cad-app/src/tests/construction.rs` 新增 7 个 SWEEP 用例（构造 LINE 路径 + 普通闭合轮廓 / 闭合 polyline 轮廓 / 混合链路径 / 构造引导线 / 构造 ARC 路径采样 / 构造轮廓线仍排除 / 纯构造轮廓仍排除）；`docs/compatibility.md` 第 100 轮段落的“SWEEP profile·path·guide 均跳过构造实体”更新为“profile 排除，第 102 轮起路径/引导线接受”。无 schema/minor 变更。 |
| `cdc68238c` + `fb411e828` | **注释引线**（lane `noteleader`）：语法 `DRAWNOTE x y [LEADER <tx> <ty>] <text>`（`drawing.note_argument` 码；文本首词 `LEADER` 进入引线形式为已记录歧义）；`DrawNoteInput.leader: Option<[f64;2]>`；`draw_note` 校验引线坐标有限（`drawing.note_leader`）且与注记点不重合（`drawing.note_leader`）；同一事务追加引线 LINE（(x,y)→(tx,ty)，纸张、layer 0、`draw_order` 790）+ 目标点 V 形箭头两条腿（3.0 mm、±15°、791/792），TEXT 800 不变；无引线 `objects.len()==1`，有引线 4；一步撤销全部。前端 `drawNoteCommand(x,y,text,leaderX='',leaderY='')`（两侧空=旧形式；只填一侧/非法 → null；有效 → `LEADER tx ty` + 规范化小数）；`NotePanel.tsx` 新增两个可选引线目标输入（默认空；本地校验失效显示 `drawing.note_panel.invalid` 不派发）；i18n 2 对键 + hint/invalid 更新；测试 `crates/cad-app/src/tests/drawing/note.rs`（引线几何/坐标/方向/draw_order/拒绝/撤销）、`crates/cad-ui-core` note_arguments、`drawing-note.test.ts`。`fb411e828` 主控修复：`note.rs` 测试 `dx` 显式 f64（`hypot` 歧义）；`drawing_note.rs` 持久化测试不再断言 `draw_order`（快照解码不持久 draw_order，是运行时值），改为比较纸面 LINE 数量前后一致（+3 引线/箭头腿）。 |
| `c67594fbd` | **Lights 页**（lane `lights`，仅前端）：`display-manager.ts` 加 `'lights'`，顺序 `appearance, lights, cameras, scenes, shadows, fog`；`MechanicalDisplayManager.tsx` 渲染新 `DisplayLightsBody.tsx`；复用 `readDisplay(invoke)`（真实 `cad_display.shadows`: enabled/cast/azimuth/elevation）与 `DisplayBody` 同款刷新，写命令走 `shell.runCommand`（既有 `shadowsToggleCommand`/`shadowsSunCommand`/`shadowsSunValues` helper）；两行真实光源：**方向光（太阳）**（状态开/关=shadows.enabled、使用太阳光开关、方位角/仰角输入+应用、太阳投射阴影只读摘要）与**相机头灯**（只读始终开启+说明）；无文档/读取失败 `role=alert`；无 localStorage/新 IPC/新命令名；i18n 12 对键；测试 `mechanical-display-lights.test.ts` + `mechanical-display-manager.test.ts`（6 页签/键盘/渲染）、`mechanical-display-cameras.test.ts`、`mechanical-manager-drag.test.ts` 同步。 |
| `f3a3fdfcf` | 主控修复：`cargo fmt`（sweeppath 等文件的 fmt 差异）；`crates/cad-ui-core/src/session/tests/tests_mate.rs`：`MATE SYMMETRIC` 无文档时的拒绝为 `assembly.mate.symmetric_reference`（三参考校验先于文档查找），测试按对称专属分支接受该码（其它值-less kind 仍要求 doc/needs_two_components/missing）；lights 无文档文案改为“打开文档后才能使用灯光”/“Open a document to use lights”。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r102-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r102-symmetric.md`、
`docs/validation-mechanical-ui-r102-sweeppath.md`、
`docs/validation-mechanical-ui-r102-noteleader.md`、
`docs/validation-mechanical-ui-r102-lights.md`。

## 2. 本轮用户可见变化

- 配合面板新增“对称配合”行（需选中 3 个平面面：两个被对称面 + 一个对称平面）；Quick Mates 菜单
  加入“对称配合”（重合/同轴心/平行/对称/相切/更多配合）；对称配合不支持翻转。
- 草图构造线现在可以作 SWEEP 的路径/引导线（轮廓仍不接受构造线）。
- 注释面板新增“引线目标 X（可选）/引线目标 Y（可选）”；`DRAWNOTE ... LEADER tx ty <text>`
  在图纸上写出引线与箭头。
- DisplayManager 新增“灯光”页（在“外观”与“相机”之间）：真实方向光（太阳）状态/开关/方位角/
  仰角/投射阴影摘要与只读的相机头灯。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked PASS
cargo test -p cad-domain --lib assembly --locked                  PASS 16 passed
cargo test -p cad-app --lib --locked                              PASS 4680 passed / 0 failed / 3 ignored
cargo test -p cad-app --test assembly_symmetric_mate --locked     PASS 7 passed
cargo test -p cad-app --test assembly_face_mate --locked          PASS 7 passed
cargo test -p cad-app --test assembly_tangent_mate --locked       PASS 7 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo test -p cad-app --test drawing_note --locked                PASS 1 passed（修复后）
cargo test -p cad-app --test drawing_multisheet --locked          PASS 1 passed
cargo test -p cad-app --lib tests::drawing::note --locked         PASS 5 passed
cargo test -p cad-app --lib construction --locked                 PASS 27 passed
cargo test -p cad-app --lib sweep --locked                        PASS 55 passed
cargo test -p cad-ui-core --lib --locked                          PASS 1453 passed / 0 failed / 1 ignored
cargo test -p cad-ui-core note_arguments --locked                 PASS 4 passed
cargo test -p cad-db --lib snapshot --locked                      PASS 123 passed
cargo test -p cad-store-zip --test mate_symmetric_minor --locked  PASS 4 passed
cargo test -p cad-store-zip --test config_description_minor --locked PASS 4 passed
cargo test -p cad-store-zip --test construction_minor --locked    PASS 4 passed
cargo test -p cad-store-zip --test mate_tangent_minor --locked    PASS 4 passed
cargo test -p cad-store-zip --test archive --locked               PASS 18 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6351 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10826 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7100 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 点击由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r102-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r102-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r102-lights-page.png/.log`（probe `probe-r102-lights.js`，`/tmp/sw26-r94-a.ymodel`） | 左管理器切 DisplayManager → 点“灯光”页签 → 读 DOM | `tabs=["外观","灯光","相机","场景","阴影","雾"]`、`lightsTab=true`、`body=true`；labels 含 `方向光（太阳）, 状态, 方位角, 高度角, 太阳投射阴影, 相机头灯, 状态`；values `关闭, 关闭, 始终开启`；`checkboxes=1`、`inputs=["on","135","45"]`。 |
| `r102-note-leader.png/.log`（probe `probe-r102-noteleader.js`，`drawing-mechanical.ymodel`） | 点 `Sheet1` → 点“视图调色板”（切到 Drawing 管理器）→ 展开“注释”区 → X=35,Y=190、文字 `SEE DETAIL`、引线目标 80/160 → 点“添加注释” | `panel=true`、`inputs=5`、`textSet=true`、`leaderXSet=true`、`leaderYSet=true`；实体 26→30（+引线+2 箭头腿+文字）；`afterError=null`；notice `DRAWNOTE 35 190 LEADER 80 160 SEE DETAIL`；`alert=null`。 |

未能验证：
- `MATE SYMMETRIC` 的真实 GUI 三面选择与面板“对称配合”点击（Rust 测试用合成 B-Rep 三 box
  夹具验证求解/镜像/幂等/重开/拒绝；面板仅模型/源码断言）；Quick Mates 的对称命令真实派发
  未点验。
- 构造线 SWEEP 路径/引导线的真实 GUI 选择（Rust 测试覆盖 7 个 SWEEP 用例）。
- 注释引线在图纸上的视觉呈现（探针验证命令/实体数/通知；截图见 `r102-note-leader.png`，未逐一
  核对像素箭头形状）。
- Lights 页开关/方位角/仰角写命令的真实渲染变化（探针只读页面状态；`SHADOWS` 命令行为既有
  测试覆盖）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals 真实数据；Lights 页仅有方向光与相机头灯（无强度/颜色/更多灯源）。
2. 配合：`CONCENTRIC` 仅圆柱面、`TANGENT` 仅圆柱–平面与圆柱–圆柱外切；对称配合只接受平面面
   参考（不支边/圆柱/整组件），第二面面内偏移会被拉回镜像 anchor（见 lane 文档）；`MATEFLIP`
   不支持对称。
3. 构造线不能作 LOFT/REVOLVE 轴/中心线；无草图右键“改为构造线”；SWEEP 构造线+显式闭合轮廓+
   独立开放链同选仍按 `sweep.ambiguous` 拒绝。
4. 孔：无草图点/孔面法向/螺纹与标准规格；注释：无背景遮罩/多段引线/符号/关联附着，引线无引号
   转义（文本首词 `LEADER` 歧义）。
5. 修订表静态；Design Table 未实现；Markup/Layout 页签未实现；自定义页签仅 catalog 命令；
   真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（`MATE`/`DRAWNOTE`/`SWEEP`
沿用；Lights 为前端页面），插件 `ai-agent` 所有权镜像无需再改（第 99/100 轮的本地子模块提交
`7972997`/`b8de27e` 仍**只在本地**，推送前需先在 `yacr-ai-agent` 远端发布）。
