# BIM 域 R10：非矩形/自由洞口、族类型编辑、彩色图标与 UI 像素保真（2026-12-30，总第 317 轮）

本轮 6 个子代理并行（`r10-openingprofile`、`r10-openingfree`、`r10-familyedit`、`r10-uiicons2`、`r10-uiribbon`、`r10-uidock`），`r10-registry` 统一接线。用户可见文案不出现产品名/开发说明；UI 参考 2026 官方帮助页截图（仅下载到 `/tmp` 对照，不复制进仓库）。

## 1. 本轮新增能力

| 能力 | 语法/入口 | 行为与边界 |
|---|---|---|
| 非矩形墙面洞口 `OPENINGPROFILE` | `OPENINGPROFILE <offset> <width> <height> <sill> <CIRCLE|ELLIPSE|ARCH>` | 选中恰一个 wall（同 OPENING host/offset/width/height/sill 契约）；按墙面局部坐标（along/up/normal）生成切割轮廓并沿墙法向贯穿墙厚：CIRCLE 要求 width==height（单条精确圆曲线→圆柱）；ELLIPSE 用 64 段内接闭合 Line 多边形近似（`Approximation="polygonal-64"`，Volume 按实际多边形面积×墙厚）；ARCH 为底边+两竖边+精确半圆 Arc（要求 height>width/2）；一次 ExtrudeProfile+Boolean Subtract 替换墙体几何；墙近面写入闭合 Polyline 边界（CIRCLE/ELLIPSE 32 点、ARCH 19 点）；新 opening BIM（Dimensions/Opening Data/Identity Data，含 Shape、HostEntityId/HostName、可选 Level）；一事务/一步 undo/redo；诊断 `openingprofile.applied`（含 approximate）；markers `openingprofile.selection/host/payload/offset/width/height/sill/shape/kernel_busy`；无 modeler `unsupported-runtime: solid-modeler`。仅墙面；非矩形楼板与通用锚定未实现。 |
| 独立自由洞口 `OPENINGFREE` | `OPENINGFREE <x> <y> <z> <width> <depth> <height>` | 选中 1..=8 个整顶层 Body3d 精确体主机；世界轴对齐切割盒中心 (x,y,z)、宽 X/深 Y/高 Z；对与盒严格相交（三轴重叠 >1e-9）的主机做精确 Boolean Subtract（手构闭合盒 B-rep，每主机一次调用）；无相交 `openingfree.empty`；所有调用成功后才一次事务/一步 undo：原位替换相交主机几何 + 插入一个未填充闭合 Polyline 矩形标记（位于切割盒顶面，承载 opening BIM）并写 Dimensions Width/Depth/Height/Volume（盒体积）、Identity Data CenterX/Y/Z/Width/Depth/Height/FreeOpening=true/HostIds（相交主机 id 逗号连接）；诊断 `openingfree.applied`；markers `openingfree.payload/x/y/z/width/depth/height/selection/not_body/empty/kernel_busy`；无 modeler `unsupported-runtime: solid-modeler`。 |
| 族类型参数编辑 `FAMILYTYPEEDIT` | `FAMILYTYPEEDIT <family> <type> <parameter> <value>`（四字段支持双引号含空格与 `\"`/`\\` 转义；裸 token 不允空白；`""` 空值） | 按 id 升序查 `BimDefinition::Type`（Family/Name 精确匹配、定义 name 精确匹配，多个取 id 最小）；参数优先在 `Revit Type Parameters` pset 按名查找，其次其它 pset（跳过 Family/Revit Type Parameter Metadata）；更新为 `BimValue::Text`；同值 no-op 不抬 revision；否则通过 `apply_bim_definitions` 整表替换（一 revision）+ `DrawingUndoRecord` `bim_definition_patches` lane（一步 undo/redo）；诊断 `familytypeedit.applied`（含 family/type/parameter/定义 id/旧值→新值）；错误 `familytypeedit.payload/argument/family/type/parameter/value/not_found/parameter_not_found/definitions`；不新增表/minor。状态快照 `bimFamilies` 直接从 definitions 投影，下一次快照反映新值。 |
| 彩色图标扩展（UI） | BIM 功能区 icon | 在原有 58 个原创彩色图标基础上新增 **60 个**（合计 118 个）：修改面板 10（移动/复制/旋转/镜像/矩形阵列/对齐/修剪/偏移/删除/特性匹配）、注释/详图 10、视图/图形 4、创建 5、插入/族 9、协作 5、管理/分析/空间 5、体量场地/钢修改器 12；118 行 BM 功能按钮使用彩色图标（Select/属性/文字/测量/纯导航等保留单色）。图标均 24×24、显式多色 fill/stroke、无 currentColor/外部资源。 |
| Ribbon/顶部栏像素保真（UI） | BIM 作用域 CSS（`ribbon.css`） | 参考官方 2026 Help 截图（User Interface/Ribbon/QAT/InfoCenter，下载 `/tmp` 对照）：BIM 标题栏 31px `#d9d9d9`、app-mark 24×24 `#2b7bb3` 方块、隐藏 wordmark、QAT 22×22 按钮/16px 图标/1×16 分隔线、InfoCenter 22px 灰渐变搜索框、选项卡条 22px/File 满高 `#2b7bb3`/active 页签 `#f5f5f5` 无圆角、面板区 `#f5f5f5`、标题 11px `#3c3c3c`、分隔线 `#d8d8d8`、按钮圆角 2px；大按钮图标保持 26px（与现有共享 `Icon` 契约一致）、搜索框宽度 `clamp(170px,20vw,230px)`。 |
| 属性/项目浏览器停靠保真（UI） | `dock.css` / `families.css` | 参考官方 2026 Help 的 Properties/Project Browser/Type Selector 截图：标题条 20px `#d9d9d9`/底边 `#bbbbbb`/字号 11px、focus-within 蓝色左边、类型选择器 26px 高/`#a6a6a6` 边框/内联 CSS 箭头/禁用 `#f5f5f5`、属性列宽 `minmax(72px,44%)`、行高 19px、分组带 `#e6e6e6`、项目浏览器页签 22px/active 蓝色顶线、搜索框 25px、分类头 21px、树 hover/active/行变量、滚动条 12px、托盘 summary 20px、输入 21px、families 参数行 18px；选择器全部限定 BIM/属性 dock 作用域（142+19 个）。 |

## 2. 注册、计数与文案

- `CommandId` 新增 `OpeningProfile`、`OpeningFree`、`FamilyTypeEdit`（基础计数 **425→428**，均 Work-only）；`ArchCommand` 新增 3 变体与 `OpeningProfileInput`/`OpeningFreeInput`/`FamilyTypeEditInput`；`app_arch.rs` 注册 `opening_profile`/`opening_free`/`pub mod family_type_edit`；`app_arch/opening.rs` 头注释更新（OPENINGPROFILE/OPENINGFREE 已实现，非矩形楼板与通用锚定仍留待实现）；`tests/drawing/mod.rs` 注册 3 个 R10 测试模块。
- cad-ui-core：`command_table/r10.rs` 3 行（`OPENINGPROFILE/OPENINGFREE/FAMILYTYPEEDIT`）；`ARGUMENT_SELECTORS` +3（`RELOADLATEST` 后）；新 `bim_r10_arguments.rs`（OPENINGPROFILE 5 token/shape 大写规范化、OPENINGFREE 6 数字、FAMILYTYPEEDIT 调 `cad_app::parse_family_type_edit_argument`，错误 `familytypeedit.argument: ...`）；新增 tests_commands/bim_r10_arguments.rs；`command_vocabulary` +3；`EXPECTED_COMMAND_COUNT` **425→428**；snap_grid selector 列表 +3。
- 前端：`argument-architecture-grammar.ts` 加 3 语法（含 `isFamilyTypeEditArgument` quote-aware parser）；`argument-commands.ts` 末尾顺序 `RELOADLATEST, OPENINGPROFILE, OPENINGFREE, FAMILYTYPEEDIT`，`ARGUMENT_COMMANDS` **387→390**（末项 `FAMILYTYPEEDIT`）；`command-text.ts` `FAMILYTYPEEDIT` 保留大小写；`catalog-extended.ts` 3 行（复用 `bim.item.opening` ×2、`bim.item.load_family_type`，图标 `bimOpening`/`bimLoadFamilyType`）；`command-domains.ts` BIM 域 +3；`helpers-host-names-b.ts` +3；`command-suggestions.test.ts` 的 `open` 前 8 建议更新为含 OPENINGFREE/OPENINGPROFILE。
- 文案：`bim.pending.kernel`（zh/en）仅剩“族几何加载、图例数据、独立明细表对象暂不可用”；`bim.item.opening.hint` 更新指向 OPENINGPROFILE/OPENINGFREE（保留“非矩形/not available yet”兼容既有断言）；同步 `domain-pending-copy`/`ui-copy-clean-batch9`（加负向断言不得再把非矩形/独立洞口、族类型编辑说成不可用）。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 `OPENINGPROFILE/OPENINGFREE/FAMILYTYPEEDIT`（子模块提交 + gitlink）。
- i18n 键数保持 **11332**（未新增键）；fixture `pendingTools` 仍为空数组；无新 Cargo 依赖/patch；无新文档表/minor（保持 105）。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6037 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1724 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **633 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；集成测试 **6+5+8+6+4** 通过 |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7014 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS（修复 opening_profile E0505、opening_free Registration 私有/未用 mut/useless_conversion、family_type_edit 生命周期/format 嵌套/生命周期签名格式） |
| `check-i18n.py` | OK，**11332 keys** |
| `check-file-size.py` | OK（修整 `bim_r10_opening_free.rs` 后；全仓文件数见最终门禁） |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r10-2026-12-30/`：`01-architecture.png`、`02-structure.png` + 2 log + README；探针 `scripts/lib/linux-bim/r10-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-architecture.png`：建筑选项卡；118 个彩色图标集合中的修改工具（移动/复制/旋转/镜像/阵列/对齐/修剪/偏移/删除/特性匹配）均已显示彩色图标；`coloredInline=79`；测量：`titlebar h31 bg rgb(217,217,217)`、`activeTab h20 bg rgb(245,245,245)`、`paletteHead h20 bg rgb(217,217,217)`、`typeField h26`、`statusbar h24`；`cad command rejected=0`、`done:true`。
- `02-structure.png`：结构选项卡；梁/支撑/柱/基础/钢筋/保护层/连接/修改连接/角切割/切口/缩短/斜接/钢自动化等彩色图标；`coloredInline=72`；相同 chrome 测量；`cad command rejected=0`、`done:true`。
- 参考官方截图来自 help.autodesk.com Revit 2026 GetStarted 页面（仅 `/tmp` 对照，未入库）；当前证据为真实宿主合成点击截图，非像素 diff 回归。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- `OPENINGPROFILE` 几何在 fake modeler 上验证命令/轮廓契约；真实 SolidCore 对圆/椭圆多边形/拱形 cutter 的 Boolean Subtract 与曲面 tessellation 未运行；ELLIPSE 为 64 段多边形近似、边界为近似 Polyline；仅墙面，未实现非矩形楼板/通用锚定。
- `OPENINGFREE` 仅选中 1..=8 个 Body3d 顶层层主，手构切割盒真实内核布尔未运行（fake modeler 覆盖）；标记为未填充 Polyline 矩形，非实体洞口填充；体积为切割盒体积而非各主机去除量之和。
- `FAMILYTYPEEDIT` 只更新 `BimDefinition::Type` psets 文本值，不重算族几何/实例参数；仅支持双引号/`\"`/`\\` 语法；同名 type 多个时取 id 最小；真实族几何加载仍未实现。
- UI 像素保真仅相对官方截图做采样调整，未做逐像素 diff；大图标仍 26px（官方约 32px，受现有共享 Icon/测试契约约束）；参考图搜索框约 17px 而实现保留 22px 可用高度；项目浏览器仍为 8 个分类页签而非官方单树 + 原生图标工具条；类型选择器无缩略图预览；`OPENINGPROFILE`/`OPENINGFREE`/`FAMILYTYPEEDIT` 无功能区入口（命令行/面板待后续）。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
