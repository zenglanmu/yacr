# 机械设计域 UI / 能力复刻第 117 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复并验收。本轮交付：

1. **`HOLE ... THREAD <nominal>` 螺纹装饰圆**（三种孔形式 + Hole 面板输入；构造 CIRCLE 记号）
   （`9591deae4`）。
2. **`MATE CONCENTRIC` 支持球面 B-Rep 面**（球–球同心；球–圆柱/圆锥：球心在轴上）
   （`f40ec4c87`）。
3. **`SHEETFORMAT` 同时迁移视图区框线**（`4ac77a5d2`）。
4. **Drawing“局部视图”面板矩形输入区**（`71017f336`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `9591deae4` | **HOLE THREAD**（lane `holethread`，22 文件）：语法：三种 HOLE 形式末尾可选 `[THREAD <nominal>]`（位于 CBORE/CSINK 之后、必须最后，其它位置 → `hole.invalid_payload`）；语法层 finite/positive/≤1e6 否则 `hole.thread`；宿主 `nominal > 主孔直径` 否则新码 `hole.thread_diameter`（只比主孔 diameter）；`HoleInput` 加 `thread_nominal: Option<f64>`（全部构造点补 None）；切削完全不变，成功时同一事务/一步撤销追加 1 条 Model 空间构造 CIRCLE：显式/POINT 圆心 `(x,y,max.z)`，FACE 圆心 `face.centroid`；radius `nominal/2`；normal `(0,0,1)`；layer 0；draw_order 模型空间 max+1；`render_attributes.construction = true`；`outcome.objects=[body, circle]`；既有 `hole.applied` 原文不变，新诊断 `hole.thread: cosmetic thread Ø{n} (construction circle) at the hole top`；失败零写入；无 schema/minor（construction 属性既有 minor 81）；`hole.rs` 1000 行→把 `HoleCall`/`FakeHoleModeler`/`SHIFTED_SHELL` 抽到 `tests/drawing/hole_fake_modeler.rs`（hole.rs 916 行）；新 `app_hole/thread.rs`；前端：`holeCommand` 第 10 参 `thread`（空/空白不写；非有限/≤0/≤主孔直径返回 null）、`HolePanel` 新增可选“螺纹公称直径”输入（i18n `hole.thread_label`/`hole.thread_invalid`；hint 补 THREAD）、TS HOLE 语法抽到 `apps/desktop-ui/src/commands/argument-hole-grammar.ts`（`argument-commands.ts` 956 行，`ARGUMENT_COMMANDS` 键集/顺序不变）；测试：`hole_thread` 6（三形式 + CBORE/CSINK + 校验零写入 + 构造圆属性/undo）、`hole_thread_arguments` 3（语法）、`hole_arguments`/`hole` 104/`construction` 42 回归、`mechanical-hole.test.ts`。边界：装饰圆非真实螺纹几何；FACE 圆心取面积形心、圆固定在 XY 平面（侧面/斜面不随面法向）；构造圆固定 layer 0（锁定则事务拒绝零写入）。 |
| `f40ec4c87` | **球面同心配合**（lane `sphereconcentric`，8 文件）：`assembly_mate.rs`：`MateRef::Center { anchor }`；`resolve_mate_ref`：`BrepSurface::Sphere { center }` → Center 经 placement 变换（与圆柱/圆锥同源；Torus/Nurbs 仍 None）；`sub_element_delta` Concentric 新增 Center–Center（`t=C1−C2`）/Center–Axis（`t=(C1−A2)−d2·dot(C1−A2,d2)`）/Axis–Center（`t=(A1+d1·dot(C2−A1,d1))−C2`）纯平移分支（flipped 忽略、旋转不变、轴向滑动保留）；Axis–Axis 逐字不变；`apply_mate`：Concentric 合法 = 两边各为 Axis 或 Center，其它仍 `assembly.mate.concentric_reference`（文案加 spherical）；球面用于非 Concentric/Tangent/Symmetric 走既有各码；`flip_last_mate`：toggle 前预校验最后一条 Concentric，任一 ref 解析为 Center → `mateflip.unsupported_reference: the last concentric mate has no flipped solution` 零写入（不 toggle/不动几何/无事务/无 undo）；Axis–Axis concentric 翻转不变；其它 match `MateRef` 点补 Center 臂（tangent/symmetric 返回 None）；无 schema/minor；`assembly_mate_tests.rs` 加 2 个单元测试 + `ref_direction` 补臂；新 `crates/cad-app/tests/assembly_sphere_concentric.rs` 8 项（球–球+旋转保持/undo、球–圆柱双向、球–圆锥双向、保存/重开重解、球+平面/边/圆环/整组件拒绝零写入、其它 mate kind 拒绝、5 种含球 concentric 的 MATEFLIP 拒绝零写入）；边界（文档写清）：球–球不约束旋转、球–轴保留旋转与轴向滑动；`apply_mate` 未在创建时拒绝“同一 Body3d 的两个子元素”（既有问题，保存时 `assembly.mate.duplicate_entity` 拒绝）；`app_assembly.rs` 991 行、新测试 995 行。 |
| `4ac77a5d2` | **SHEETFORMAT 视图区框线迁移**（lane `sheetformatviewframe`）：`sheet_format.rs`（304 行）：旧 `view_frame_segments(old)` 4 条精确匹配线删除（缺失跳过），按 `template_lines(target)` 全 14 项写入（draw_order 0..13：边框 4 → 视图区 4 → 标题栏 6）；成功诊断改为 "14 border, view-frame and title-block lines replaced"；`outcome.objects` = 14 新线 id（模板顺序）+ 移动 TEXT id；检测/TEXT 移动/no-op/拒绝/undo 结构不变；paper viewport/视图实体仍原坐标不动（A3→A4 旧视图可能落新框外——文档化）；`sheet_format.rs` 测试 16 项（视图区框线断言 + 手删旧框线后仍写满 14 条用例；objects 13→17 / 用户移动文本 12→16）；`sheet_view_region`/`sheet_numbers`/`multisheet` 回归 7/8/6。 |
| `71017f336` | **Detail 面板矩形输入**（lane `detailrectui`，7 文件，仅前端）：`detail.ts` 新 `detailRectCommand`（空白/非有限/非有序 → null；输出 `DETAILVIEW RECT ${x1} ${y1} ${x2} ${y2}`；圆形 `detailViewCommand` 未改）；`DetailPanel.tsx` 圆形区后新增 `.drawing-detail__rect` fieldset（4 个默认空 state/`type=number step=any` 输入、独立“创建矩形局部视图”按钮、共享现有 error/notice 与 `role=alert`、`run(command, invalid)` 单 `invoke('cad_command')` 漏斗、invalid 不发命令、不乐观改状态、无 disabled 门与圆形一致）；`style.css` 2 条机械作用域规则；i18n `drawing.detail_panel.rect_title`/`rect_x1`/`rect_y1`/`rect_x2`/`rect_y2`/`rect_button`/`rect_invalid` 7 键 + hint 补 RECT 语法（两目录 10981→10983 键）；新 `detail-rect-panel.test.ts` 221 行。 |
| `8048970bb` | 主控修复：`assembly_sphere_concentric.rs` clippy `type_complexity` → `BodyPlacement`/`FlippedCase<'a>` 别名；`cargo fmt --all`（含上轮 `detail_rect.rs` 的换行）。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r117-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r117-holethread.md`、
`docs/validation-mechanical-ui-r117-sphereconcentric.md`、
`docs/validation-mechanical-ui-r117-sheetformatviewframe.md`、
`docs/validation-mechanical-ui-r117-detailrectui.md`。

## 2. 本轮用户可见变化

- 孔命令可加 `THREAD <公称直径>`：在孔口顶面生成一个虚线构造圆作为螺纹装饰记号，不改变切削
  几何；Hole 面板新增“螺纹公称直径”输入。
- 同轴心配合现在也接受球面：两球同心（球心重合）；球与圆柱/圆锥同心（球心落在轴上）。
- 图纸换幅面时，视图区的矩形框线也一并换成新幅面的框线（不再只换边框与标题栏）。
- 图纸“局部视图”面板新增矩形输入（X1/Y1/X2/Y2 + 创建矩形局部视图按钮），发
  `DETAILVIEW RECT …`。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-ui-core -p cad-app --all-targets --locked     PASS
cargo test -p cad-app --lib --locked                              PASS 4896 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1507 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo test -p cad-app --lib sheet_format --locked                 PASS 16 passed
cargo test -p cad-app --lib sheetformat --locked                  PASS 12 passed
cargo test -p cad-app --lib sheet_view_region --locked            PASS 7 passed
cargo test -p cad-app --lib sheet_numbers --locked                PASS 8 passed
cargo test -p cad-app --lib multisheet --locked                   PASS 6 passed
cargo test -p cad-app --test assembly_sphere_concentric --locked  PASS 8 passed
cargo test -p cad-app --lib assembly::assembly_mate_tests --locked PASS 12 passed
cargo test -p cad-app --test assembly_cone_concentric --locked    PASS 6 passed
cargo test -p cad-app --test assembly_concentric_mate --locked    PASS 5 passed
cargo test -p cad-app --test assembly_tangent_mate --locked       PASS 7 passed
cargo test -p cad-app --test assembly_symmetric_mate --locked     PASS 7 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo test -p cad-app --lib hole_thread --locked                  PASS 6 passed
cargo test -p cad-app --lib hole --locked                         PASS 104 passed
cargo test -p cad-app --lib construction --locked                 PASS 42 passed
cargo test -p cad-ui-core hole_thread_arguments --locked          PASS 3 passed
cargo test -p cad-ui-core hole_arguments --locked                 PASS 9 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6494 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10983 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7236 files, limit 1000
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
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r117-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r117-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r117-detail-rect-panel.png/.log`（probe `probe-r117-detailrect-panel.js`，`/tmp/sw26-r94-a.ymodel`） | typed `MAKEDRAWING` → 点左侧托盘“更多”菜单里的“图纸”分组（drawing 面板组）→ 读 `.drawing-detail__rect` → 输入 X1/Y1/X2/Y2 = 30/30/90/80 → 点“创建矩形局部视图” → 读状态 | `detailTab=true`、`block=true`、`inputCount=4`、`labels=["X1（模型）","Y1（模型）","X2（模型）","Y2（模型）"]`、`button="创建矩形局部视图"`；点击后状态栏 `InvalidInput("drawing.detail_empty: the detail rectangle contains no model LINE/POLYLINE geometry")`（该夹具此矩形内没有模型线，宿主按契约拒绝——证明 UI 已把 `DETAILVIEW RECT …` 送到宿主并回显拒绝）、`errors=[]`。 |

未能验证：
- `HOLE THREAD` 装饰圆、球面同心配合、`SHEETFORMAT` 视图区框线迁移、`DETAILVIEW RECT` 成功的
  真实 GUI 选择/渲染（Rust：`hole_thread` 6、`assembly_sphere_concentric` 8、`sheet_format` 16、
  `detail_rect` 6 等；未做 UI 选择/提交探针）。
- Hole 面板“螺纹公称直径”输入在真实托盘中的可见性（该面板默认不在左侧管理器带状条/更多菜单
  可见集合，需在“管理器页签”对话框启用——Rust 测试 + 前端源码断言覆盖；未做真机面板探针）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 仍只圆柱面
   （圆锥相切未做）；镜像零部件无派生零件/镜像实例标记；球面在非同心配合、角/距离配合 `MATEFLIP`
   的 i18n hint 文案仍是旧范围（本轮的球面同心翻转拒绝未进 hint）。
2. 草图：圆角/倒角仅两条 LINE（无多段线拐点/保留原线）；构造线不能作 LOFT 轴；`DRAWSMARTDIM`
   不支持 SPLINE/小轴直径/旋转视图；FIX 以当前几何为准；MIDPOINT/SYMMETRIC 仅点-线/两点-线；
   PIERCE 的 ARC 用支撑圆。
3. 孔：THREAD 只生成装饰构造圆（非真实螺纹几何、FACE 顶面固定 XY 平面、层 0）；无线程表/标准
   孔规格；`HOLE POINT` 忽略点 z；FACE 曲边环按采样多边形、外环取 |A| 最大环不校验嵌套/重叠。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线（边框/视图区/标题栏）与文本锚点，视图/视口坐标
   不迁移、多标准框并存取首匹配；设计表无 Design Table 文件；`DRAWTITLE` 依赖底边图框；
   EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout 页签未实现；树选项仅“滚动到选中项”
   一个选项；`DETAILVIEW` 仅轴对齐矩形/圆。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持
**31/100**；能力计数 105 → 109）；`.ymodel` minor 不变（**90**）。行为变更：`HOLE` 可选
`THREAD <nominal>` 追加构造圆（无 THREAD 行为不变）；`MATE CONCENTRIC` 接受球面（球–球、
球–圆柱/圆锥）；`SHEETFORMAT` 现在也迁移视图区框线（取代第 115 轮“视图区域框线不动”的
边界）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/
`fba61ff`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
