# BIM 域 R6：保护层持久化、按面建墙/屋顶、工作平面、彩色图标（2026-12-30，总第 313 轮）

本轮 4 个 worktree 子代理并行实现（`r6-cover`、`r6-byface`、`r6-workplane`、`r6-coloricons`），1 个注册子代理
（`r6-registry`）统一接线；主控合并、测试、修复、截图验收。用户可见文案不出现参考产品名或开发说明；
彩色图标为原创 SVG（不复制官方图标文件/截图）。

## 1. 本轮新增能力

| 能力 | 语法/入口 | 行为与边界 |
|---|---|---|
| 保护层设置 `COVER` | `COVER <distance> [name]`；结构 > 钢筋 > 保护层 action 打开 `BimCover` 面板 | 设置写入新文档表 `tables/rebar-cover.json`（单行 `[{distance, name}]`）；无表=未设置；distance 有限 (0,1e6]，name 默认 `Default`/trim 1..=64 无控制字符；相同值 no-op 不抬 revision；一个 revision 写入；诊断 `cover.updated`。**不记录 undo**（cad-history 尚无该表 patch lane，UNDO 不回退该设置；数据库层 patch/inverse 已备好）。`.ymodel` 写 minor 101→**102**；低 minor 带该表按 `unsupported_minor` 拒绝，旧档无表仍打开。 |
| 按面建墙 `WALLBYFACE` | `WALLBYFACE <thickness> [name]` | 选中恰好一个 `brep:face:<shell>/<face>` 面：面必须为平面、单外环、全直线边、闭合非退化；按面外法向（reversed 取反，placement 映射世界）挤出 thickness 得到精确实体；类别 `wall`，psets Dimensions Thickness/Area/Volume、Identity Data Category/Name/FaceKey、可选 Level（面原点 z）。拒绝 markers `wallbyface.payload/selection/foreign/not_face/not_body/no_exact/not_planar/unsupported_face/thickness/name`；无 modeler `unsupported-runtime: solid-modeler`。边界：仅选中的直线边平面面，无带孔/曲线边/多面/非平面。 |
| 按面建屋顶 `ROOFBYFACE` | `ROOFBYFACE <thickness> [name]` | 同 WALLBYFACE，类别 `roof`、前缀 `Roof`、对应 `roofbyface.*` markers。 |
| 工作平面设置 `WORKPLANESET` | `WORKPLANESET <X|Y|Z> <offset>` | 设置活动视口 `Viewport.work_plane` 为世界轴对齐平面（Z: origin(0,0,offset) U+X V+Y；X: origin(offset,0,0) U+Y V+Z；Y: origin(0,offset,0) U+X V+Z，U×V=-Y）；同步 UCS 名称与 UCS Previous 栈；会话/视图状态，不改文档、不抬 revision/undo；诊断 `workplaneset.applied`；错误 `workplaneset.argument`/`workplaneset.offset` 零变化。Viewer-legal。 |
| 工作平面显示 `WORKPLANESHOW` | `WORKPLANESHOW [ON|OFF|TOGGLE]`（裸=toggle） | 会话状态 `ViewExtras.work_plane_visible`，投影为 `cad_status.ucs.workPlaneVisible`；前端 `WorkPlaneOverlay`（SVG、pointer-events none）在画布上绘制投影的 10×10 工作平面网格（2D 按 camera.center/scale；3D 按实时相机基正交投影；不可用/侧视诚实退化）。`workplaneshow.applied`/`workplaneshow.argument`；无文档写入。边界：世界轴对齐平面；网格为显示覆盖层，不是持久几何。 |
| 彩色 BIM 图标 | BIM 功能区工具行 icon | `icons.tsx` 在原有单色图标表末尾新增 **58 个原创彩色 SVG 图标**（24×24，显式 fill/stroke 多色，无外部资源/复制路径）；`bim-tabs.ts` 58 行主工具切换（墙体/门窗/楼梯/坡道/栏杆/楼板/屋顶/天花板/洞口/房间/面积/颜色方案/标高/轴网/参考平面/梁柱支撑桁架/基础/钢筋/保护层/连接/钢板螺栓焊缝/预制/机电设备/管件/系统浏览器/标记/地形/体量/附加模块等）；Select/Modify/尺寸/文字/视图/导航/族/链接等保留单色。 |

## 2. 共享注册与前端

- cad-app：`CommandId` 新增 `RebarCover`、`WallByFace`、`RoofByFace`、`WorkPlaneSet`、`WorkPlaneShow`（前 3 个 Work-only，后 2 个 Viewer-legal）；`ArchCommand` 5 个变体 + `RebarCoverInput`/`WallByFaceInput`/`RoofByFaceInput`/`WorkPlaneSetInput`/`WorkPlaneShowInput`；`app_arch.rs` 注册 `by_face`/`rebar_cover`/`work_plane`；`drawing_command_set` 分发 cover/byface；`application_view_dispatch` 分发 workplane；`application_edit_dispatch`/`capabilities` 只加前 3 个；`lib_reexports` 导出 5 个 input；`tests/drawing/mod.rs` 注册 3 个 R6 测试模块。
- cad-ui-core：`command_table/r6.rs` 新增 5 行；`ARGUMENT_SELECTORS` 5 个新 selector（`COVER`/`WALLBYFACE`/`ROOFBYFACE`/`WORKPLANESET`/`WORKPLANESHOW`），`WORKPLANESHOW` 通过 `bare_typed_argument` 支持裸调用；新 `bim_r6_arguments.rs` 解析器/测试；`CommandId` 词表 404→**409**；前端 `ARGUMENT_COMMANDS` 长度 360→**365**。
- desktop-ui：`bim.cover` pending 改 action `SHELL_ACTIONS.cover` → 打开托盘 `bim.cover`（kind `bimCover`，`BimCoverBody`）；wall_by_face/roof_by_face、work_plane_set/work_plane_show 改 live 命令；catalog/domain/grammar/actions/panel-actions/tray/slots/registry/tray-body 同步；`helpers-host-names-b.ts` 加 5 命令；fixture `pendingTools` 27→**22**（移除 cover/wall_by_face/roof_by_face/work_plane_set/work_plane_show），tray 加 `bim.cover`；`test/bim-r6-registry.test.ts` 新增；`bim-domain.test.ts`/`bim-argument-grammar.test.ts`/`domain-pending-copy`/`ui-copy-clean-batch9` 及 19 个键数文件同步。
- i18n：新增 `bim.cover.{hint,distance,name,apply,invalid}` 5 键，**11297→11302**；`bim.pending.kernel` 去掉已实现的“钢筋保护层”，把“按面建墙/屋顶/幕墙”改为“按面建幕墙”；`bim.pending.steel` 去掉“工作平面工具暂不支持”改为“已有可用命令”。
- 插件镜像：`plugins/ai-agent` 的 `command-ownership.ts` 加入 `COVER/WALLBYFACE/ROOFBYFACE/WORKPLANESET/WORKPLANESHOW`（子模块提交 + 父仓库 gitlink）。
- 无新依赖/patch；无 Cargo 锁变更。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **5896 passed，0 failed，3 ignored**（并行时既有 `mesh_jobs_and_exact_booleans_mutually_exclude` 偶发时序失败；串行通过） |
| `cargo test -p cad-ui-core --lib --locked` | **1692 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **616 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-store-zip --lib --locked` | **49 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `cargo test -p cad-representation --lib --locked` / `cad-scene` | 427 passed / 103 passed（上一轮回退；本轮无变更） |
| `(cd apps/desktop-ui && npm test)` | **6919 passed / 0 failed** |
| `cargo fmt --all -- --check` | PASS（合并后执行 `cargo fmt --all`；byface clippy 修复后再检查） |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-host -p cad-representation -p cad-scene -p cad-render-wgpu --lib --locked -- -D warnings -A clippy::module-inception` | PASS（修复 by_face.rs 的 `neg_cmp_op_on_partial_ord`） |
| `check-i18n.py` | OK，**11302 keys** |
| `check-file-size.py` | OK，**8694 files，limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-file-naming.py` / `check-fixture-manifest.py` | PASS（0 mismatches / 42 packages / 无非法命名 / 50 fixtures） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r6-2026-12-30/`：`01-icons.png`、`02-workplane.png`、`03-cover.png` + 3 log + README；
  探针 `scripts/lib/linux-bim/r6-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620。
- `01-icons.png`：建筑选项卡显示彩色 BIM 图标（墙/门/窗/楼梯/坡道/栏杆/楼板/屋顶/天花板/洞口/房间/面积/颜色方案/标高/轴网/参照平面等），日志 `coloredIcons=44`（当前选项卡内带显式颜色的 SVG 元素数）、`done:true`、无 rejected 行。
- `02-workplane.png`：`WORKPLANESET Z 0` + `WORKPLANESHOW ON` 后 `cad_status.ucs.workPlaneVisible=true`、`overlaySvg=1`；画布左下可见投影的 10×10 工作平面网格；日志无 rejected 行。
- `03-cover.png`：点击结构选项卡→保护层按钮，左侧托盘出现保护层面板（提示“设置保护层默认厚度与名称。”、保护层厚度 input=30、名称、应用按钮）；`clickedTab=结构`、`coverPanelPresent=true`、`coverPanelText` 含提示/字段。
- 证据仅布局/行为证据，不做像素 diff、性能或全场景渲染结论；新增 5 条命令未逐一做 GUI 操作截图（Rust 契约测试覆盖）。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- `COVER` 设置不进撤销历史（UNDO 不回退）；`WALLBYFACE`/`ROOFBYFACE` 仅平面单外环直线面，未在真实 solidcore 上对非轴对齐轮廓运行（fake modeler 契约 + 编译验证）；`WORKPLANE` 网格为 DOM 覆盖层，未覆盖真实 GPU 透视/裁剪/打印；彩色图标仅目视当前 3 张截图与源码契约，未做 16px 全量可读性/暗色主题回归。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
