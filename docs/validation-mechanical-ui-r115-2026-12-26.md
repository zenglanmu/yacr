# 机械设计域 UI / 能力复刻第 115 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复编译/测试/格式并验收。本轮交付：

1. **`SHEETFORMAT <A4|A3|A2|A1|A0>` 新命令**（迁移活动图纸图框/标题栏线并移动标题文本，保留
   自定义内容；一事务/一撤销）（`70a8d9b00`）。
2. **`MATEFLIP` 支持 ANGLE / PERPENDICULAR / DISTANCE 配合**（另一侧；预校验零写入）
   （`4f929e5c5`）。
3. **`DRAWSMARTDIM` 两平行线距离标注**（共线拒绝）（`667f5c5f9`）。
4. **DisplayManager 增加 `Decals` 页**（显式“尚未提供”页，无假数据）（`0b595ecb4`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `70a8d9b00` | **SHEETFORMAT**（lane `sheetformatcmd`，33 文件；新命令 ID **30→31/100**）：`crates/cad-app/src/app_drawing_sheet/sheet_format.rs`（新）：活动 paper layout 必需（`drawing.no_sheet`）；payload 错 → `drawing.sheet_format_payload`；识别当前格式：图层 0 上 4 条边框 LINE（`(10,10)-(W−10,H−10)` 四段，容差 1e-9，双向），按 `SheetFormat::ALL` 顺序取首匹配，支持全部 5 种 ISO 格式（复用既有 `SheetFormat` 尺寸表，未造第二份）；无匹配 → `drawing.sheet_frame_missing`；已是目标格式 → `drawing.sheet_format_unchanged` no-op（revision 不变、无 undo）；迁移（一事务/一步撤销）：删旧边框 4 + 旧标题栏 6 条精确模板线，按新格式写边框 4（draw_order 0..3）+ 标题栏 6（8..13）（`create_sheet` 改调共享 `template_lines(format)`，14 线坐标/顺序不变）；按旧锚点找 Title/Sheet/Scale TEXT（同锚点多 TEXT 取第一）移到新锚点、内容原样保留（自定义标题、`SHEET n/N`、自定义比例）；缺失或用户已移动文本跳过不伪造；已有视口/视图区域框线（模板索引 4..7）/视图/BOM 纸面实体不动（`view_region` 只影响之后新建视图与 DRAWTITLE 锚点；`sheet_size` 随新边框派生）；图层 0 锁定 → `layer.locked` 整次零写入；`outcome.objects` 新线 + 移动文本 id；诊断 `drawing.sheet_format`（如 `sheet format A4 -> A3`）；接线：命令 ID/能力/编辑派发/drawing_command、`COMMAND_TABLE` 行、`ARGUMENT_SELECTORS` + parser（`SHEETFORMAT takes a sheet format A4, A3, A2, A1 or A0; got <text>`）、session 方法/argument_command 臂、前端 `ARGUMENT_COMMANDS.SHEETFORMAT`、catalog 行（`draw.kind.sheetformat`，table/annotate）、`command-domains` mechanical 集合、i18n 两目录、host 名称镜像、精确计数快照（`EXPECTED_COMMAND_COUNT` 368→369；`ARGUMENT_COMMANDS` 列表 +`SHEETFORMAT`；`draw.kind.*` label 884→885（batch5/10 的 `LABEL_DIGEST` 重算）；`ARGUMENT_SELECTORS` golden）；`ids.rs`/`command_payload.rs` 仍 1000 行；`app_drawing_items.rs` 未动；测试 `crates/cad-app/src/tests/drawing/sheet_format.rs` 11 项（A4→A3 几何/顺序/文本/尺寸、no-op、错 payload、缺边框、无活动图纸、锁层零写入、undo、A3 后 DRAWTITLE 新锚点、A3→A4、多图纸隔离、用户移动文本跳过）+ cad-ui-core parser 2 项 + 前端 2 项（语法; domain+catalog+i18n）。边界：视图区域框线不迁移（既有视图保持坐标）；多个标准框并存取 A4→A0 首匹配；无托盘/ribbon 按钮（命令行为入口）。插件所有权镜像：`plugins/ai-agent` 本地提交 `fba61ff`（`MECHANICAL_COMMANDS` 加 `SHEETFORMAT`）。 |
| `4f929e5c5` | **MATEFLIP 扩展**（lane `matelip`，12 文件）：新 `crates/cad-app/src/assembly/mate_flip.rs`（`angle_side_delta`/`distance_flip_delta`/`flipped_mate_delta`）；`assembly_mate.rs`（996→637 行）`Angle\|Perpendicular` 分支委托 `angle_side_delta`（flipped → `direction_at_angle(a, b, −θ)` / `−π/2`；0°/180° 无另一侧 → None）；`assembly_mate_tests.rs`（新，从 assembly_mate.rs 移出测试模块，原 flip 拒绝单测改镜像解断言）；`transform_is_noop.rs` 加 `origin_angle_flip_delta`（整组件 Angle/Perp → `local_x_angle_delta(…, −radians)`）；`app_assembly.rs` `flip_last_mate` 白名单加 Angle/Perpendicular/Distance；翻转前预校验非恒等（`flipped_mate_delta`），失败 → 新码 `mateflip.unsupported_reference: the last {token} mate has no flipped solution` 零写入；设计：镜像解 `G(b)=direction_at_angle(a,b,−θ)` 是对合、无不动点 → 与 plane/cylinder tangent 同模式：`MATEFLIP` 命令内一次性施加另一侧 delta，稳态 `solved_mate_entities` 对 Angle/Perp/Distance 保持当前侧，`flipped` 仍持久化/toggle/诊断；重开保持保存侧；整组件 Distance flipped = 另一侧平移 `A − d·value`（距离不变；2 子元素 Distance 本就不可创建 → 拒绝）；Lock/LockRotation/Symmetric/整组件 Coincident 仍 `mateflip.unsupported_kind`；Parallel/Coincident(2)/Concentric(2)/Tangent(2) 不变；`assembly.rs` 导出 helper；`crates/cad-domain/src/assembly.rs` 仅注释；i18n `draw.kind.mateflip.hint` 追加 angle/perp/distance 说明；`assembly_roundtrip/assembly_roundtrip_mate_flip_and_lock_rotation.rs` 旧拒绝列表收窄；新 `crates/cad-app/tests/assembly_mate_flip_more.rs`（10：Angle 2 子元素两侧/翻回/undo/重开、Perp 两侧、整组件 Angle、拒绝零写入、Distance 等）。 |
| `667f5c5f9` | **平行线 smart dimension**（lane `smartdimparallel`，10 文件）：新 `crates/cad-app/src/app_drawing_sheet/parallel_dimension.rs`；`app_drawing_items.rs`（997 行）`draw_smart_angle_dim` 加 model_lines + plan 分派；两 LINE 非平行（sin θ=|u1×u2|>1e-6）→ 原角度逻辑逐字不变；平行（含反向）→ `d=|cross(u1, b2−a1)|`；垂足 `foot=b2+u2·dot(a1−b2, u2)`；纸面 `a_paper=model_to_paper(a1)`、`b_paper=model_to_paper(foot)`；复用 `linear_dimension_entities`（尺寸线/端标记/文本 `{d:.2}`、draw_order 100..103、layer 0、Paper）；一事务/一步撤销；诊断 `drawing.smart_dimension` 含 `distance {:.2}`；共线（d≤1e-9）→ `drawsmartdim.degenerate`（消息含 collinear；旧 `drawsmartdim.parallel` 不再由两线路径产生；角度路径旧守卫保留逐字不变）；a_paper/b_paper 出 `paper_bounds` → `outside_view`；其它几何消息不变；i18n `drawing.item.smart_dimension.hint` 两目录加平行线距离；`ui-copy-clean-batch4.test.ts` 同步；新 `crates/cad-app/src/tests/drawing/smart_dim_parallel.rs` 9 项（水平/垂直/斜/反向/共线/出界/隐藏冻结/多选）；`smart_dim_angle.rs` 旧 parallel/collinear 拒绝用例改共线拒绝。 |
| `0b595ecb4` | **Decals 页**（lane `decalpage`，仅前端，13 文件）：`display-manager.ts` `DisplayManagerTab` 加 `'decals'`；`DISPLAY_MANAGER_TABS` 7 项（appearance→decals→lights→cameras→scenes→shadows→fog）；`display-manager-store.ts` 注释更新（逻辑由 `DISPLAY_MANAGER_TABS` 派生，decals 自动被接受/持久化；旧 6 页时代页仍合法、未知回 appearance）；`MechanicalDisplayManager.tsx` 渲染新 `DisplayDecalsBody.tsx`（20 行：`.display-decals__empty` `role=status`，仅 `t('mechanical.manager.decals.empty')`；无 invoke/store/列表/按钮/假数据）；`mechanical-display.css` 2 条机械作用域规则；i18n `mechanical.manager.decals`（贴花/Decals）与 `mechanical.manager.decals.empty`（尚未提供贴花列表。/The decal list is not available yet.）；新 `display-manager-decals.test.ts`（292 行，7 组）；同步既有断言：mechanical-display-manager（6→7、页序、键盘、i18n 键/文案、CSS token、行数）、mechanical-display-cameras（页序）、mechanical-display-lights（页序+键盘）、mechanical-manager-drag（`mechanical.manager.*` 精确键集加 decals 两键）。 |
| `195c7a660` | 主控修复：`assembly_mate_tests.rs` 数值类型歧义（`let cases: [(MateKind, Option<f64>, f64); 2]`）；`sheet_format.rs` 测试 `match &session.active_space` 借用（原 move）与 undo 后 revision 断言（SHEETFORMAT 与 undo 各 +1 → `before+2`，原断言期望回退）；`app_assembly.rs`/`smart_dim_parallel.rs`/`assembly_mate_flip_more.rs` cargo fmt；`plugins/ai-agent` gitlink（所有权镜像 `SHEETFORMAT`）；cherry-pick 冲突解决（`app_drawing_sheet.rs` 同时保留 `mod parallel_dimension;` 与 `mod sheet_format;`）。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r115-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r115-matelip.md`、
`docs/validation-mechanical-ui-r115-smartdimparallel.md`、
`docs/validation-mechanical-ui-r115-sheetformatcmd.md`、
`docs/validation-mechanical-ui-r115-decalpage.md`。

## 2. 本轮用户可见变化

- 图纸可用 `SHEETFORMAT A3`（或 A2/A1/A0/A4）把活动图纸的图框与标题栏线换成目标幅面，标题栏里
  的标题、页码、比例文字随锚点移动且保留内容；一步撤销。
- 装配配合的“翻转”现在也支持角度、垂直、距离：角度/垂直翻到另一侧、距离换到另一侧偏移；
  翻转结果不满足条件时明确拒绝且不写坏数据。
- 工程图智能尺寸选两条平行线，直接得到两线间距离标注（共线给出明确拒绝）。
- 显示管理器的标签条多出“贴花”页，显示“尚未提供贴花列表。”的明确状态（不伪造列表）。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core -p cad-host --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4866 passed / 0 failed / 3 ignored（重跑 2 次）
cargo test -p cad-ui-core --lib --locked                          PASS 1501 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 401 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-app --lib sheet_format --locked                 PASS 15 passed
cargo test -p cad-app --lib smart_dim_parallel --locked           PASS 9 passed
cargo test -p cad-app --lib smart_dim_angle --locked              PASS 9 passed
cargo test -p cad-app --lib smart_dim --locked                    PASS 40 passed
cargo test -p cad-app --lib assembly::assembly_mate_tests --locked PASS 10 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo test -p cad-app --test assembly_tangent_flip --locked       PASS 6 passed
cargo test -p cad-app --test assembly_tangent_mate --locked       PASS 7 passed
cargo test -p cad-app --test assembly_symmetric_mate --locked     PASS 7 passed
cargo test -p cad-ui-core sheetformat --locked                    PASS 2 passed
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked PASS 15 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6480 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10972 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7216 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches（§2 rows 94, aliases 72, 测量选择子 rows 6）
python3 scripts/test-check-command-docs.py                        PASS
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

**已知测试稳定问题（非本轮回归）**：`cad-app --lib` 并行运行时
`tests::drawing::mesh_solids::mesh_jobs_and_exact_booleans_mutually_exclude::outer_shell_starts_one_union_job_over_two_closed_meshes`
偶发失败（mesh worker 时序）；单跑通过、之后整包并行重跑两次通过（4866 passed）。本轮改动不涉及
该模块。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r115-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r115-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r115-decal-page.png/.log`（probe `probe-r115-decalpage.js`，`/tmp/sw26-r94-a.ymodel`） | 点左侧管理器条 `mechanical.display` → 读 `.sw-display-manager__tabs [role=tab]` → 点“贴花” → 读面板 | `stripButton=true`；`tabLabels=["外观","贴花","灯光","相机","场景","阴影","雾"]`；`decalsTab=true`、`selected="贴花"`；`emptyText="尚未提供贴花列表。"`、`emptyRole="status"`、`decalInvoke=false`。 |
| `r115-sheetformat.png/.log`（probe `probe-r115-sheetformat.js`，`/tmp/sw26-r94-a.ymodel`） | typed：`MAKEDRAWING` → `SHEETFORMAT A3` → 读 `cad_status` | `afterMakeDrawing=[]`、`afterSheetFormatA3=[]`、`statusError=null`、`errors=[]`。截图为软件渲染下图纸视图（相机仍为等轴测，图框/标题栏可见，标题栏保留 `SHEET 1/1` 与 `SCALE 1:0.55` 文本）——不是像素级幅面对比。 |

未能验证：
- `SHEETFORMAT` 的 A3/A2/A1/A0 纸面像素与图框比例目视对比（Rust `sheet_format` 11 项；探针只证明
  命令在真实宿主被接受且无错误，截图为等轴测视图下的图纸，不是正面像素证据）。
- `MATEFLIP` Angle/Perp/Distance 与 `DRAWSMARTDIM` 平行线距离的真实 GUI 选择/渲染（Rust：
  `assembly_mate_flip_more` 10、`smart_dim_parallel` 9 等；未做 UI 选择探针）。
- Decals 页在真实托盘滚动/窄宽下的视觉（未目视；探针验证页存在/文案/无按钮）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 仍只圆柱面
   （圆锥相切未做）；同心不支持球面；镜像零部件无派生零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE（无多段线拐点/保留原线）；构造线不能作 LOFT 轴；`DRAWSMARTDIM`
   不支持 SPLINE/小轴直径/旋转视图；TANGENT side 不持久化；FIX 以当前几何为准；MIDPOINT/
   SYMMETRIC 仅点-线/两点-线；PIERCE 的 ARC 用支撑圆。
3. 孔：`HOLE FACE` 仅平面面，形心为边界取样平均、不校验孔在体内；无线程/标准孔规格；
   `HOLE POINT` 忽略点 z。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换边框/标题栏线（视图区域框线/视图坐标不迁移）、无
   ribbon/托盘按钮、多标准框并存取首匹配；设计表无 Design Table 文件；`DRAWTITLE` 依赖底边图框；
   `LAYOUTMERGE` 不参与页码维护；EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout 页签未
   实现；树选项仅“滚动到选中项”一个选项。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮新增一个命令名 **`SHEETFORMAT`**（新命令 ID
计数 30 → **31/100**；能力计数 96 → **100/100**）；`.ymodel` minor 不变（**89**）。行为变更：
`DRAWSMARTDIM` 两平行线由 `drawsmartdim.parallel` 拒绝改为距离标注（共线 → `drawsmartdim.
degenerate`）；`MATEFLIP` 新增 Angle/Perpendicular/Distance（`flipped` 为一次性侧移 + 持久化
记录，稳态求解保持当前侧，重开保持保存侧）。`plugins/ai-agent` 本地提交新增 `fba61ff`
（机械所有权含 `SHEETFORMAT`），与此前 `7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b` 一样
仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
