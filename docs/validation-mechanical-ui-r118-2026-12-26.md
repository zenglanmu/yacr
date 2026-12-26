# 机械设计域 UI / 能力复刻第 118 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复并验收。本轮交付：

1. **`DETAILVIEW POLY x1 y1 x2 y2 …`** 简单多边形局部视图 + 面板多边形输入（`498209d42` /
   `bcdd1a3dc`）。
2. **`HOLE POINT` 严格体内点 z 作顶面**（`03d068e36`）。
3. **`MATE TANGENT` 平面–球**（球面带半径 ref；`MATEFLIP` 翻侧）（`7d5976193`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `498209d42` | **DETAILVIEW POLY**（lane `detailpoly`，11 文件）：`POLY` 大小写不敏感，后跟偶数个（≥6）有限模型数值（≥3 顶点，按输入顺序闭合）；缺/4 数/奇数/非数/NaN/inf → `drawing.detail_argument: DETAILVIEW POLY takes an even list of at least six finite model values (x1 y1 x2 y2 ...); got <text>`（圆/RECT 解析逐字不变）；`DetailViewInput` 加 `Poly { vertices: Vec<[f64; 2]> }`（去 `Copy`，命令层 `.clone()`；`command_payload.rs` 未动）；校验 `drawing.detail_poly`（非有限/<3/相邻重复（含首尾闭合）/|shoelace| 面积 ≤1e-9/相邻边折返重叠/非相邻边相交（含端点接触与共线重叠））；`app_drawing_detail_poly.rs`（`validate_polygon`/`polygon_bounds`/`clip_to_polygon`/`point_strictly_inside`）；裁剪只处理 Model 空间 LINE+POLYLINE（逐段不合并），丢弃 POINT/CIRCLE/ARC；线段与多边形边求交参数 t（含端点），排序去重 1e-12，子区间中点严格内测（边界视为外，奇偶/半开射线）→ 凹多边形可多段；写出：`DETAIL_<id>` 层 n 条闭合边 LINE + 裁剪副本（draw_order 8000+index 同矩形顺序）+ `DETAIL A`（Paper/layer0，锚点 `(max_x+14, min_y−8)`，纸面）；`DETAILMARK_<n>` 层 n 条多边形标记 LINE（9600+index）+ 父视图 `A` 标签（9610，AABB 右上角投影后沿 45° 外移 2 mm）；viewport 带/`detail_band_split`/跨图纸冻结/一事务一步撤销/`outcome.objects`/诊断 `drawing.detail_created`（矩形/圆形逐字不变）；测试 `detail_poly.rs` 7（三角形裁剪含 draw_order 8007..8009/DETAIL A 8010/视口/outcome 15/undo；marker 9600..9602 + A 9610 位置 (123.814…,148.014…)；U 形凹多边形横线分 2 段；第 3 视口右下带；非法多边形零写入（<3/NaN/相邻重复/闭合重复/共线/蝴蝶结/相邻折返）+ detail_empty；no_sheet；圆/矩形消息逐字与三视口限制）+ `detail_poly_arguments.rs` 3。 |
| `bcdd1a3dc` | **Detail 面板多边形输入**（lane `detailpolyui`，8 文件，仅前端）：`detail.ts` `detailPolyCommand(text)`（空白切分、偶数且 ≥6 token、逐个有限数（`modelNumber`）、输出 `DETAILVIEW POLY ${numbers.join(' ')}`；不检查退化/自交由宿主拒绝）；`DetailPanel.tsx` 新增 `.drawing-detail__poly` fieldset（legend `poly_title`、受控 `polyText` 默认空、`poly_label` span + `poly_placeholder`（`x1 y1 x2 y2 …（每对为模型坐标顶点）`）、`spellCheck=false`、按钮 `poly_button`（创建多边形局部视图）→ `run(detailPolyCommand(polyText), t('drawing.detail_panel.poly_invalid'))`）；共享 error/notice/`role=alert`、invalid 不发命令、单 invoke、无 disabled 门（与圆/矩形一致）；CSS 2 条机械作用域规则；i18n 5 新键 + hint 补 POLY 语法（`drawing.detail_panel.*` 10→15 键）；测试 `detail-poly-panel.test.ts` 218 行 + `detail-rect-panel.test.ts` 同步（button 2→3、导入行）。 |
| `03d068e36` | **HOLE POINT z**（lane `holepointz`，7 文件）：仅 POINT 形式；`app_hole/point_top.rs`（39 行）：`pz > min.z+1e-9 && pz < max.z−1e-9`（严格体内，体显示包围盒）→ `top_z = pz`；否则（≤min/≥max/非有限 z，含既有测试 z=0 等在体底）沿用体顶面（旧行为逐字不变）；THROUGH 深度 = `|top_z−min.z| + max(drop*0.25, 1.0)`（照现有公式只换 top；pz=6,min=0 → 7.5）；盲孔不额外 clamp（既有语义）；CBORE/CSINK 深度校验与位置、THREAD 构造圆圆心 z 全部跟随 `top_z`；XY 仍须在体包围盒内（`hole.outside_body`）；显式/FACE 不变；无 payload/语法/前端/schema/minor；测试新 `hole_point_z.rs` 7（盲孔顶6底4、THROUGH 7.5、CBORE/CSINK、THREAD 圆心 z=6、边界 pz∈{0,10,12,−3} 与显式调用逐字相等、体内 z 但 XY 外仍是 `hole.outside_body`、盲深超底不 clamp；含一步 undo/原位替换）+ 既有 `hole_point` 13/`hole_thread` 6/`hole` 111 回归。 |
| `7d5976193` | **平面–球 tangent**（lane `spheretangent`，12 文件）：`assembly_mate.rs`：`MateRef::Center { anchor, radius: f64 }`（`resolve_mate_ref` Sphere → `radius: |radius|*|scale|`；Concentric Center 分支忽略半径；r117 构造/匹配点同步）；`mate_tangent.rs`：新增 `(Face, Center)`/`(Center, Face)` 纯平移：`signed = dot(C−P, n)`、`target = target_distance(signed, r)`（当前侧 `signed<−1e-12→−r` 否则 +r）、`flipped=true` 取反侧（两侧均可解）；Face–Center 球组件 `T(n*(wanted−signed))`、Center–Face 平面组件 `T(n*(signed−wanted))`；无旋转；`tangent_pair_supported` 组合判定（两圆柱/平面+圆柱/平面+球，任意顺序）导出；`tangent_is_plane_cylinder` 语义扩展为 平面–圆柱 或 平面–球（稳态保持当前侧 one-shot；`transform_is_noop.rs` 注释同步）；`app_assembly.rs`（991→968 行）`apply_mate` Tangent 校验改用 `tangent_pair_supported`，`assembly.mate.tangent_reference`/`mateflip.tangent_unsupported`/`concentric_reference` 文案补 sphere+plane；`MATEFLIP` 白名单/预校验逻辑不变；`draw.kind.mateflip.hint` 两目录补球–平面翻侧；`crates/cad-domain/src/assembly.rs` 仅注释；无 schema/minor；新 `assembly_tangent_sphere.rs` 6（平面先球后 signed +3、翻转 −3、undo 保几何但 session flag 保留、再翻回；球先平面后 anchor z 7↔13；保存翻转行重开保持 −3 侧；球–球/球–柱/球–锥/球–边 `assembly.mate.tangent_reference` 零写入；手工 Center–Center/–Axis/–Edge tangent 行 `MATEFLIP` → `mateflip.tangent_unsupported` 零写入）+ 单测 +2；边界：球–球/球–轴不支持；球–平面只约束球心到平面距离 = 半径、保留旋转与切点自由。 |
| `3d9e0452d` | 主控修复：`assembly_tangent_sphere.rs` 首个翻转断言与后一条相反侧断言矛盾 → 改为 `(flipped_signed + radius).abs() < 1e-9`；`detail_poly_argument.rs` clippy `chunks_exact_to_as_chunks` → `numbers.as_chunks::<2>().0.to_vec()`；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r118-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r118-detailpoly.md`、
`docs/validation-mechanical-ui-r118-detailpolyui.md`、
`docs/validation-mechanical-ui-r118-holepointz.md`、
`docs/validation-mechanical-ui-r118-spheretangent.md`。

## 2. 本轮用户可见变化

- 图纸局部视图新增 `DETAILVIEW POLY x1 y1 x2 y2 …`（任意简单多边形边界，支持凹多边形）；
  Drawing“局部视图”面板新增“多边形局部视图”输入区（文本坐标表 + 按钮）。
- `HOLE POINT` 选中的草图点若 z 严格在体内，就以该 z 平面为孔顶向下切（盲孔/通孔/沉头/螺纹
  装饰圆都跟随）；点 z 在体底/体顶/体外仍按原体顶面。
- 相切配合新增“平面–球”：球心到平面距离 = 半径（保持当前侧），`MATEFLIP` 翻到另一侧。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-app --lib --locked                              PASS 4912 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1510 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo test -p cad-app --lib detail_poly --locked                  PASS 7 passed
cargo test -p cad-app --lib detail_rect --locked                  PASS 6 passed
cargo test -p cad-app --lib detail --locked                       PASS 21 passed
cargo test -p cad-ui-core detail_poly_arguments --locked          PASS 3 passed
cargo test -p cad-ui-core detail_arguments --locked               PASS 3 passed
cargo test -p cad-app --test drawing_detail_view --locked         PASS 1 passed
cargo test -p cad-app --test assembly_tangent_sphere --locked     PASS 6 passed
cargo test -p cad-app --lib assembly::assembly_mate_tests --locked PASS 12 passed
cargo test -p cad-app --test assembly_sphere_concentric --locked  PASS 8 passed
cargo test -p cad-app --test assembly_tangent_mate --locked       PASS 7 passed
cargo test -p cad-app --test assembly_tangent_cylinder --locked   PASS 7 passed
cargo test -p cad-app --test assembly_tangent_flip --locked       PASS 6 passed
cargo test -p cad-app --test assembly_cone_concentric --locked    PASS 6 passed
cargo test -p cad-app --test assembly_concentric_mate --locked    PASS 5 passed
cargo test -p cad-app --test assembly_symmetric_mate --locked     PASS 7 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo test -p cad-app --lib hole_point_z --locked                 PASS 7 passed
cargo test -p cad-app --lib hole_point --locked                   PASS 13 passed
cargo test -p cad-app --lib hole_thread --locked                  PASS 6 passed
cargo test -p cad-app --lib hole --locked                         PASS 111 passed
cargo test -p cad-app --lib construction --locked                 PASS 42 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6504 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10988 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7246 files, limit 1000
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
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r118-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r118-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r118-detail-poly-panel.png/.log`（probe `probe-r118-detailpoly-panel.js`，`/tmp/sw26-r94-a.ymodel`） | typed `MAKEDRAWING` → 更多→图纸（drawing 面板组）→ 读 `.drawing-detail__poly` → 输入 `30 30 90 30 90 80 30 80` → 点“创建多边形局部视图” → 读状态 | `drawingTab=true`、`block=true`、`legend="多边形局部视图"`、`input=true`、`placeholder="x1 y1 x2 y2 …（每对为模型坐标顶点）"`、`button="创建多边形局部视图"`；点击后状态栏 `InvalidInput("drawing.detail_empty: the detail polygon contains no model LINE/POLYLINE geometry")`（夹具矩形区域无模型线，宿主按契约拒绝——证明 UI 已发 `DETAILVIEW POLY …` 到宿主并回显拒绝）、`errors=[]`。 |

未能验证：
- `DETAILVIEW POLY` 成功时的纸面像素、`HOLE POINT` z 顶面的真实切割、平面–球相切的真实求解/
  渲染（Rust：`detail_poly` 7、`hole_point_z` 7、`assembly_tangent_sphere` 6 等；未做 UI 选择探针）。
- 圆/矩形/多边形在真实渲染下的完整 `DETAIL A`/标记位置（由测试数值断言覆盖）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 仍只支持
   平面–圆柱/圆柱–圆柱/平面–球（球–球、球–轴、圆锥相切未做）；镜像零部件无派生零件/镜像实例
   标记。
2. 草图：圆角/倒角仅两条 LINE（无多段线拐点/保留原线）；构造线不能作 LOFT 轴；`DRAWSMARTDIM`
   不支持 SPLINE/小轴直径/旋转视图；FIX 以当前几何为准；MIDPOINT/SYMMETRIC 仅点-线/两点-线；
   PIERCE 的 ARC 用支撑圆。
3. 孔：THREAD 仅装饰构造圆（非真实螺纹几何、FACE 顶面固定 XY、层 0）；无线程表/标准孔规格；
   `HOLE POINT` 的 z 规则只在严格体内生效（仍只沿 −Z、不要求点落面上）；FACE 曲边环按采样多
   边形、外环取 |A| 最大环不校验嵌套/重叠。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线与文本锚点，视图/视口坐标不迁移、多标准框并存取
   首匹配；设计表无 Design Table 文件；`DRAWTITLE` 依赖底边图框；EXTRUDECUT 无 UI 参数栏；
   Design Table、Markup/Layout 页签未实现；树选项仅“滚动到选中项”一个选项；`DETAILVIEW` 边界
   圆/轴对齐矩形/简单多边形（无圆角、带弧边界、样条边界）；`DETAILVIEW POLY` 多边形的 AABB
   标签与父标记（非逐顶点标注）。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持
**31/100**；能力计数 109 → 113）；`.ymodel` minor 不变（**90**）。行为变更：`HOLE POINT`
在点 z 严格体内时以该 z 为孔顶（否则仍体顶）；`MATE TANGENT` 新增平面–球；`DETAILVIEW` 新增
POLY 语法形式（圆/RECT 不变）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/
`1d2056c`/`fdbfe9b`/`fba61ff`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
