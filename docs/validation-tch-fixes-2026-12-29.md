# 天正插件四类问题修复验证（2026-12-29）

触发：用户报告 ①点击天正图元显示“已选 2 个”（疑为双 handle）；②天正属性面板中英混显；
③暖通风管/管件之间未衔接；④切换到三维视图仍显示平面（插件本体已解出三维）。

本轮改动不改变 `cad-db` 唯一权威、不伪造 handle/`EntityId`、不修改选择语义；vendor 派生几何仍只作显示/拾取缓存。

## 1. “选中 2 个” / TCH 是否有两个 handle

- 事实结论：**一个 TCH 对象只有一个 DWG handle**。connector 按 handle 去重抽出 1 条 `VendorRecord`；
  `decodeRecords` 对每条 record 最多产出 1 个 `DecodedEntity{handle: record.handle}`；`cad-db` 中对应 1 行
  `DbEntity.source_handle`。`VendorPrimitive::Block/BlockAffine/BlockFit` 里的 block 是**被引用块定义**的
  handle（渲染展开用），不是第二个选择身份；块内 TCH 成员是另一条 record / 另一个 `EntityId`，经 INSERT
  实例路径选择。
- 真实夹具探针（`unpublic/test-tangent-hvac.dwg` 5366 records、`test-tangent-real.dwg` 10612 records）：
  全库（模型 + 全部块定义）重复 `source_handle` = 0；decode 输出 unique handles 0 重复；模型空间 TCH
  挂在 INSERT 自身 handle 上 = 0。单击路径（`SelectAt` → 单 `PickHit` → `CommandId::Select`）恒选中 1 个
  ref；`SelectionSet` 去重；vendor 派生 `Compound` 多 primitive 仍只 1 个 pick item。
- “已选 2 个”的真实来源：夹具中确实存在**同位置、不同 handle 的两套真实实体**（例：hvac 24 对
  `TCH_PIPE` ↔ `AcDbLine`（24/24 段精确重合）；real 21 对同位置重合，如 `TCH_COLUMN` ↔ `AcDbPolyline`、
  `TCH_SPACE` ↔ `AcDbPolyline`）。两个都是真实 `DbEntity`，不能删除；`PICKADD` 默认 2 为加选，点击重叠的
  另一真实实体（或框选/选择循环候选栈=2）即累加为“已选 2”。未改默认 `PICKADD`、未改选择语义。
- 新增端到端回归 `crates/cad-host/src/tests/vendor_click.rs`：多 primitive Compound、块成员（带 InstancePath）、
  ThreeD + spatial store 均为 1 ref；同位置 TCH + 普通 LINE 是 2 个候选但单击只选 1。
- 测试：`cargo test -p cad-host --lib --locked vendor_click` → 4 passed；
  `cargo test -p cad-app --lib --locked picking::tests::vendor_pick` → 6 passed。

## 2. 天正属性面板中英混显

根因：插件输出稳定机器键/机器值（`TCH_WALL`、`proxy-entity`、`6 protected`、`value (long)`、`items:N`、
布尔 `true/false`、原始属性名），宿主直接原样渲染值；TCH 类 207 个中 104 个缺 `properties.tch.class.*`
翻译；`attributeRowKey` 把中文名替换成 `_`、重复后缀 `#N` 与 `attributes.` 前缀外泄。

修复（翻译全部留在宿主/i18n，插件不加中文文案；ADR 0030 D4）：
- `apps/desktop-ui/src/properties/plugin-labels.ts`：新增 `pluginValueLabel`（class 值、来源、未知图层、
  `tch_base protected`、属性类型/布尔/items 本地化）；`pluginRowLabel` 解码属性名、折叠重复 `#N` 与
  `attributes.` 前缀；未知键显示本地化占位（原机器键留在 `title`）。
- `apps/desktop-ui/src/components/PluginPropertiesPalette.tsx`：值列走 `pluginValueLabel`，被改写的值带原值 title。
- `plugins/tch/src/core/attributes.ts`：`attributeRowKey` 改为可逆 UTF-8 百分号编码（`#` 编码为 `%23`）。
- `crates/cad-ui-core/i18n/zh-CN.json` / `en.json`：各 +126 键（104 个 TCH 类 + 22 个值/类型/来源支撑键），
  两侧键集合一致（共 11264 键）。

验证：`cd plugins/tch && node --test test/vendor-plugin-properties.test.ts` → 7 passed；
`cd apps/desktop-ui && node --test test/plugin-labels.test.ts test/i18n.test.ts test/bundled-plugins.test.ts` → 14 passed；
`npm run typecheck` 退出 0；`python3 scripts/check-i18n.py` OK。

## 3. 暖通风管/管件未衔接

根因（均为插件几何构造，不是字段解码）：
1. `hvac.ts` `nativeFittingPlan` 对 runtime=2 水平弯头误走“立面投影矩形”分支（`axis=±Z` 退化），端口对不上风管；
2. `fitting-geometry.ts` `elbowWire` 用臂间夹角代替偏转角、`R5/R7` 与 `R3/R8` 轴对调、非 90° 半径错；
3. 竖向风管平面截面宽度/高度轴与 3D 棱柱/法兰环约定相反（630×500 旋转 90°）；
4. 竖向风管起终点 1e-9 级漂移被当水平风管画成薄片（阈值改相对容差）；
5. 通用平面弯头非 90° 时 `R0` 直段长硬编码 0.1，改为按 `R0`。

真实夹具 `unpublic/test-tangent-hvac.dwg` 对比（同脚本旧/新源码）：
- 平面弯头端线对风管端边：旧 258/311 错位（最大 828.3）→ 新 0/311（最大 0.2，记录自身端口偏差）；
- 弯头 3D 环对风管端环：平面旧 281/285（最大 647.8）→ 新 0/285；竖向旧 26/26（最大 150.0）→ 新 0/26；
- 竖向风管平面对法兰环：旧 42/44 突出（最大 125）→ 新 0 突出。

改动：`plugins/tch/src/entities/hvac/hvac.ts`、`fitting-geometry.ts`、`test/vendor-plugin-hvac.test.ts`（+4 回归）。
验证：`cd plugins/tch && node --test test/*.test.ts` → 761 passed / 0 failed；`npm run typecheck` OK。

未解（既有缺口，未伪造近似）：3D spatial 中 reducer/tee/offset/cross 仍 `*_3d_pending`，3D 视角下这些管件仍无
几何；斜三通 33eb5 主线非共线 1 例端口偏差 162.3；`hvac-vent-demo` DUCTNODE nodeType 6/7/3 输出空轮廓
（既有 `ductnode_view_pending`）。

## 4. 三维视图仍显示平面

- 插件与宿主接线本身正常：真实 DWG records 直接喂插件，`decodeView(records,'spatial')` 成功
  （real 11.10MB / applied 9431；hvac 7.25MB / applied 10146），YANS 重开路径也成功（real 9.81MB）。
  real 中 4535 墙、1804 门窗、1000 柱等已替换为带真实 z 范围（-3599.8..8900）的几何；剩余未替换 2227 个
  基本全是标注类（TEXT/MTEXT/DIM/ELEVATION 等）。host 按 `ThreeD` 选 spatial、desktop-shell 收 spatial 均有测试。
- 真正根因：`SWITCH2D3D` / `PROJECTION` 从二维进入三维时调用 `Camera::enter_3d`，**保留二维俯视方向（+Z）**；
  正上方看时竖边投影长度为 0、顶/底轮廓与平面轮廓重合 → spatial 与 plan 视觉相同。既有测试断言
  “entering from plan stays top-down”，旧 3D 证据也都是 orbit 后才截帧，故未暴露。
- 修复：`crates/cad-app/src/application_view_set_layer_visibilities.rs` 新增 `enter_3d_observation`：
  在 `Camera::enter_3d` 取景后用 `StandardView::Isometric` 的 eye offset/up hint 倾斜观测；
  `switch_2d3d` 的 TwoD→ThreeD 使用它；`PROJECTION` 仅从二维进入时倾斜，已在三维非俯视时保方向；
  `saved_2d` 位级还原不变。更新对应既有断言与 `docs/view-3d.md`。
- 新增/扩展测试：`crates/cad-host/src/tests/vendor_views.rs`（SWITCH2D3D 后相机斜视、application 与 render
  session 都收到 spatial revision、切回 2D 位级还原并回 plan）、`crates/cad-app/src/vendor.rs`
  （plan/spatial 在 z=0/z=3000 射线各自命中）、`plugins/tch/test/vendor-plugin-spatial.test.ts`（YANS spatial）。
- 验证：`cargo test -p cad-app --lib --locked view_camera` → 18 passed；
  `cargo test -p cad-app --lib --locked spatial_snapshot_drives_picking_at_world_height` → 1 passed；
  `cargo test -p cad-host --lib --locked vendor_views` → 2 passed；
  `cargo test -p cad-desktop-shell --lib --locked vendor::tests` → 3 passed；
  `cd plugins/tch && node --test test/vendor-plugin-spatial.test.ts` → 113 passed。
- 仍无 3D 的类：标注/符号/文字类有意保留 2D；仅 kind-5 block 引用类（阀门/设备/风口/水泵等）的 3D 取决于块内容；
  未进 modelFromRecords 的类保持平面线框；real 中 1 个 `TCH_COLUMN` 未替换（解析/高度拒绝）。

## 集成与门禁

- `bash scripts/build-vendor-plugin.sh` 已重建 `plugins/tch/dist/index.js` 与 `apps/desktop-ui/public/plugins/tch.js`
  （两处均 gitignored，不外泄）。
- `cargo fmt --all -- --check` PASS；`cargo clippy -p cad-app -p cad-host -p cad-desktop-shell -p cad-engine
  --all-targets --locked -- -D warnings` PASS；`python3 scripts/check-i18n.py`、`check-file-size.py`、
  `check-architecture.py` PASS。
- 插件子模块 `plugins/tch` 的改动（`src/core/attributes.ts`、`src/entities/hvac/hvac.ts`、
  `src/entities/hvac/fitting-geometry.ts`、3 个测试文件）**未提交**；父仓库未提交。

## NOT RUN / 边界

- 真实 GUI/GPU/像素级目视验收（SWITCH2D3D 等轴测画面、属性面板、真实夹具点击）NOT RUN；本轮为契约/单元/脚本级证据。
- 全量 `cargo test --workspace`、全量 `npm test` NOT RUN（只跑改动范围定向测试）。
- Windows/macOS/Android/Web 运行时 NOT VERIFIED；无真机/真实 GPU 结论。
- 真实夹具位于 `fixtures/unpublic/`，未入库；真实 frame 的数值对比脚本在 /tmp，未入库。

## 5. 实机截图验收（r306，2026-12-29）

工具：项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD GPU readback + WebKitGTK WebView snapshot 合成全窗口，不是系统截屏）。环境：真实 Wayland 会话 + Vulkan（Quadro P620），窗口 1853×1011。驱动：`YACR_PROBE_CAD_SCRIPT_FILE` 合成 DOM/cad_command 事件（不是真实鼠标/键盘）。夹具：`plugins/tch/fixtures/samples/hvac-vent-demo.dwg`（TCH_AIRLETS 32 / TCH_DUCTNODE 54 / TCH_VENTPIPE 63 等）。

- 2D + 选中 + 插件属性：合成单击世界点 (55977.814, 30312.772) 上的 TCH 风管节点 → `cad_status.selection.count=1`、handle=AEE、type=TCH_DUCTNODE、vendor_derived=true、vendor_primitives=14；Ctrl+1 打开属性面板 → DOM 命中 `.plugin-properties`，面板标题“天正风管节点 插件属性”，行标签/值全中文（类型=天正风管节点、来源=未知图元、天正基类版本=4…），无 TCH_/proxy-entity 裸值。截图 `docs/evidence/tch-fixes-r306-2026-12-29/r306-tch-2d-props.png`，日志同目录 `.log`；可见青色天正风管/管件叠加在平面上，管件处衔接。
- 3D：`cad_command SWITCH2D3D` → ack accepted、`camera` 由 present 变 absent（进入三维）；截图 `r306-tch-3d.png` 显示斜向透视三维（状态栏“3D 透视”，ViewCube 顶/前/右），风管为带 z 高度的三维管线，不再是平面俯视。
- 验收过程中发现并修复的两个新缺陷：
  1. **选天正图元后 GPU 会话失效**：点击 vendor-backed TCH 图元后 presenter 报 `apply_ready_updates failed: StaleResult` 并把 device 标 failed（之后 `capture.no_frame: no GPU device attached`）。根因：`BaseInputIdentity` 不含 vendor 快照 revision；插件 pass settle 后 base 批次 613→921，但 `base_publication_revision` 不前进，发布被当成 suffix-only commit，只上传 overlay（resident=615），下一次选择 flags 提交 `keep_prefix=921 > resident=615` → StaleResult。修复：`crates/cad-engine/src/render/backend_kind.rs` 的 `BaseInputIdentity` 增加 `vendor: Option<u64>` 与 `vendor_identity: usize`（来自 `state.vendor`）；新增纯状态回归 `render::contracts::navigation::base_input_identity_includes_the_vendor_snapshot_revision`。修复后：选中成功、capture 成功，且 2D 首次可见 vendor 派生风管几何（修复前初始 2D 画面只有底图、没有风管叠加）。
  2. **Ctrl+1 不请求插件属性提供者**：快捷键只翻转 `propertiesOpen`，不调用 `requestProperties`，TCH 面板不出现（只有 ribbon/PROPERTIES 命令的 `openProperties` 路径才请求）。修复：`apps/desktop-ui/src/shell/use-shell-shortcuts.ts` 的 Ctrl+1 改为经 `shortcutAction(layout,'properties')` 路由：已开则 `setPropertiesOpen(false)`，未开则调用 provider-aware 的 `openProperties()`；`App.tsx` 传入 `propertiesOpen/openProperties`；同步 3 个源码契约测试（properties/mobile-actions/popup-lifecycle）。
- 复跑命令（env）：`YACR_PROBE_CAD_SCRIPT_FILE=docs/evidence/tch-fixes-r306-2026-12-29/probe-select-props.js YACR_PROBE_CAD_SCRIPT_AT=12 YACR_PROBE_CAD_SCRIPT_READBACK=6 bash scripts/capture-full.sh --dwg plugins/tch/fixtures/samples/hvac-vent-demo.dwg --out <png> --at 24`；3D 用 `probe-switch3d.js`（AT=10，`--at 20`）。
- 验收边界：探针触发为合成 DOM/IPC 事件，不是真实鼠标/键盘；Linux Wayland 真 GPU（Vulkan）；截图只证明布局/DOM/几何观感，不冒充 Windows/macOS/Android/Web 运行时或人眼全流程验收。

## 6. 补验：TCH 墙体在三维视图的高度（r306 追加，2026-12-29）

- `r306-tch-3d.png` 用的是 `hvac-vent-demo.dwg`：该文件里建筑墙体是**普通 ACAD 多段线/线**（解码诊断只有 TCH_AIRLETS/DUCTNODE/VENTPIPE/MULTILEADER/PIPEVALVE，没有 TCH_WALL/TCH_OPENING），
  spatial 视图只替换有三维参数模型的 TCH 类，普通 2D 图元按 CAD 常规继续以平面线显示，所以该截图里只有风管是三维、墙体仍为两根平面线，属预期；**不能**用它证明 TCH 墙体三维。
- 用带 `TCH_WALL` 的夹具复验：
  - `electrical-demo.dwg`（TCH_WALL=74、TCH_OPENING=28）：`SWITCH2D3D` + 两次 `ZOOM 2`，状态栏“3D 透视”、ViewCube 顶/前/右；两层平面被拉起为有高度的墙体棱柱（黑/彩色墙线有 Z 向竖边与顶边），桥架（TCH_CABLETRAY）位于抬高 Z 的三维位置。截图 `docs/evidence/tch-fixes-r306-2026-12-29/r306-tch-3d-walls-electrical.png`（日志同名 `.log`）。
  - `radiator-demo.dwg`（TCH_WALL=153、TCH_OPENING=81）：插件 `decodeView(spatial)` 输出 3269/3507 实体带 Z，Z 范围 -25..3012.5；3D 截图 `r306-tch-3d-walls-radiator.png` 可见墙体棱柱、门/窗 3D 块与散热器。
- 复验时发现并修复：**3D 门/窗源块被按“单位块”二次放大**。`$TCHSYS$WIN3D`/`$TCHSYS$DOOR3D`（及图纸内定义的 TCH 3D 门窗块）是**名义尺寸真实几何**（探针：WIN3D 局部 1200×50×1800、DOOR3D 约 900×60×2100），
  但 `openingSourceBlockPrimitives` 原来对 block3d 也发 kind-5 原样 scale={width,thickness,height}，导致 3D 视图中门窗块被放大数百倍（radiator-demo 首帧整屏是巨大的蓝/褐门窗面，遮住墙体）。修复：
  - 插件 `entities/architecture/opening.ts`：block3d 改为 kind-7 fit 块（`targetSize={width,thickness,height}`、`anchor=CENTER_XY`、rotation=opening.angle），由宿主量取块内真实尺寸后缩放到洞口大小；
    2D 单位符号块（block2d 回退）仍走原 kind-5 affine。`mirror` 通过块 fit 新标志保留（BLOCK_FIT_FLAG_MIRROR_X=2 / MIRROR_Y=4；宿主 `vendor.rs`+`append_vendor_fragments.rs` 应用符号，`cad-ui-core` 解析门禁与插件 `abi/types.ts`/`block-fit.ts` 同步放宽 known flags 到 1|2|4）。
  - 测试：插件 `node --test test/*.test.ts` 762 passed（更新 spatial opening block 3 项并新增 unit 2D fallback 1 项、block-fit flags 校验）；cad-app `block_fit` 6 passed（新增 mirror flag 测试）；cad-ui-core `block_fit` 3 passed。
