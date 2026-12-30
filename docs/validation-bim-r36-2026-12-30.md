# BIM/UI 域 R36：水平竖梃、方向选择面板、文档标签/图层面板审计（2026-12-30，总第 343 轮）

本轮 4 个子代理并行（`r36-mullionh`、`r36-mullionhui`、`r36-doctabs`、`r36-layers`），`r36-registry` 统一接线（共 5 个）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进

| 范围 | 行为摘要 |
|---|---|
| 水平竖梃 `MULLIONH` | 语法 `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]`：截面在 YZ 平面中心 `(x,y,z)`，四角 `(x, y±depth/2, z±height/2)` 绕 +X 逆时针，`exact_solid` 沿 +X 挤出 `length`；x/y/z 有限 ±1e6（`mullionh.x/y/z`）；length/height/depth >0 ≤1e6（`mullionh.size`）；name 可选 trim 1..=64 无控制可空格（`mullionh.name`）；payload `mullionh.payload`；无 modeler `unsupported-runtime: solid-modeler`、kernel busy `mullionh.kernel_busy`、非单闭合 `mullionh.solid`；`Body3d`+SOLID_TYPE_KEY、Model/active layer/draw_order max+1；BIM category `mullion`，显式名或 `auto_name("mullion","Mullion")`（与竖直共享计数；显式重名允许）；psets `Identity Data`（Category/Name/Title）、`Dimensions`（X/Y/Z/Length/Height/Depth/Volume=length*height*depth）+ z 处 native LEVEL 则 Level；`insert_with_bim` 一 revision/一步 undo/redo；诊断 `mullion.created`（消息 MULLIONH）；拒绝零写入。 |
| 竖梃面板方向选择 | `BimMullionTools` 新增方向 `<select class="bim-mullion__orientation">`（竖直/水平，默认竖直）；`mullionDimensionsFor(orientation)`：竖直 高度/宽度/深度、水平 长度/高度/深度；切换方向保留 x/y/z/name、清空全部尺寸草稿；`mullionCommand` 竖直保持 `MULLION`、水平输出 `MULLIONH`，未知方向 null；x/y/z ±1e6、尺寸 >0 ≤1e6、name 同旧；空组安静/部分非法 `bim.mullion.invalid`；新增 5 键 `bim.mullion.orientation/vertical/horizontal/length/horizontal_title`，`bim.mullion.hint` 更新为“竖直或水平竖梃”；CSS `.bim-mullion__orientation` 22px/宽度约束/BIM 作用域。 |
| 文档标签页审计 | ① 关闭/取消按钮 `IconButton size=xs` 18→22px（`.doc-tab__close`/`.doctabs__cancel` 覆盖，取消补 class）；② `.doctabs__list` 改 `flex:1 1 auto; min-width:0; overflow-x:auto; overflow-y:hidden`（thin 滚动条），`.doc-tab flex:0 0 auto`，窄窗条内滚动；③ 页签补 `aria-label={fullLabel??label}`（避免混入关闭按钮名）、`aria-haspopup="menu"`、`aria-expanded`；ContextMenu 键/Shift+F10 在页签下方锚定打开共享菜单；`tabRef` + `onDismiss` restoreFocus 回焦；`.doc-tab:focus-visible` 内收轮廓；④ 真实 `CLOSE`/菜单命令/无 dirty 投影/无 confirm 伪造保持。 |
| 图层面板/BIM 可见性审计 | ① 无文档不再误当空图层表：`LayersPalette` 用真实 `documentLabel` 约束 `canCreate`，`LayersPaletteStatus` 加 `noDocument` 显示 `concept.tags.no_document`；空/无匹配加 `role=status`；② BIM `bim.visibility` 的 `TagsBody`：`available = canCommand('LAYER') && documentLabel !== null`（原 LAYER 为 chrome-local 恒 true 的死代码），保留 `LAYER` 派发；③ 当前图层名补 title、底部状态栏 title；④ `.layers__toolbar`/`-left` flex-wrap；⑤ 过滤项 21→22px、过滤工具/重命名 20→22px、chip action min-height 22、颜色触发器命中区 -5px、form action min-height 22、共享 xs 图标按钮在 `.layers` 内 22×22；⑥ 过滤面板内联重命名 minWidth 0、过滤名称输入右键不抢原生菜单；真实图层 API 通道/稳定 key/aria 锁定。 |

## 2. 注册、计数、i18n

- 基础 `CommandId` 新增 `MullionH`（**462→463**，Work-only）；`ArchCommand::MullionH(MullionHInput{x,y,z,length,height,depth,name})`（`payload_extra/mullion_h.rs`；arch.rs 保持 1000 行）；`app_arch/mullion.rs` 含 `mullion_horizontal`；`tests/drawing/mod.rs` 注册 `bim_r36_mullion_horizontal`。
- cad-ui-core：`command_table/r23.rs` 加 MULLIONH；`ARGUMENT_SELECTORS` 在 MULLION 后 +1；`bim_r26_arguments.rs` 增 `parse_mullion_h_argument`（6 signed decimal + 可选 name；`mullionh.payload`；name 交 app）；`command_vocabulary` +1；`EXPECTED_COMMAND_COUNT` **462→463**；snap_grid +1；旧尾片断言整体 +1 偏移。
- 前端：`ARGUMENT_COMMANDS` **425→426**（末项 MULLIONH）；grammar `isMullionHArgument`（复用 `isMullionArgument`，requiresArgument true）；catalog MULLIONH labelKey `bim.mullion.horizontal_title`+`bimCurtainByFace`；BIM_COMMANDS/command-text/helpers 同步；精确列表/registry/suggestions 同步。
- i18n 新增 5 键，**11506→11511**；`bim.mullion.hint` 文案更新；35 个测试文件计数同步；插件镜像 BIM 集合加 `MULLIONH`。
- 修复：mullionh fake modeler 重复面导致 non-manifold 未命中 `mullionh.solid` → 用两个不相交单位盒；mullionhui 测试 `tags()` 在 `=>` 的 `>` 截断 select → 改完整 slice；newtoolsaudit 旧固定字段契约 → 按方向/动态维度更新；layers audit `key={flag.key}` 实际在 `LayerDetails.tsx`/`cad_` 仅在注释 → 改断言；主控 clippy `doc_lazy_continuation`（mullion.rs 模块文档行首 `*`）→ 重排文档；cargo fmt。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6319 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1863 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7812 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11511 keys** |
| `check-file-size.py` | OK，**9116 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r36-2026-12-30/`：`01-mullionh.png` + log + README；探针 `scripts/lib/linux-bim/r36-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-mullionh.png`：展开 BIM 托盘“竖梃”面板（`panelPresent=true`），方向 select options `[竖直, 水平]`；切到 `horizontal` 后 `orientationValue=horizontal`，字段标签变为 `方向/X/Y/Z/长度/高度/深度/名称（可选）`（7 个输入）；填入 `0,0,2,5,0.5,0.25,Rail` 后创建按钮可用（`createDisabled=false`）并点击；实体数 4→5，无 alert/错误。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 水平竖梃：仅 X 方向（+X 挤出，截面 YZ）；无 Y 方向/沿幕墙网格布置；与竖直共享 category/命名计数；测试 fake extrude modeler（非真实体积）；截图为平面投影；22px/窄托盘未目视。
- 竖梃面板：水平时清空尺寸草稿（保留位置/名称）；切换方向后旧尺寸不保留；方向下拉窄托盘观感未目视。
- 文档标签：键盘菜单/Shift+F10/焦点恢复/横向滚动为源码契约；真实菜单锚点/读屏命名/22px 关闭按钮对齐/滚动条外观未目视。
- 图层面板：`LayersPalette` 已接近 1000 行（994）；行内操作列 shared `IconButton xs` 仍 18px（参考网格固定 56px 列，改 22 会溢出 3 按钮列，已知限制）；无文档/空/错误/命令/aria 为源码契约；窄窗换行/tooltip/触控未目视。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
