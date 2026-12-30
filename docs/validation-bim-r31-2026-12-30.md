# BIM 域 R31：竖梃创建、属性/类型编辑与明细表面板审计（2026-12-30，总第 338 轮）

本轮 4 个子代理并行（`r31-mullion`、`r31-mullionui`、`r31-propsaudit`、`r31-scheduleaudit`），`r31-registry` 统一接线（共 5 个）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进能力

| 范围 | 行为摘要 |
|---|---|
| 竖梃创建 `MULLION` | 语法 `MULLION <x> <y> <z> <height> <width> <depth> [name...]`：x/y/z 有限 ±1e6（`mullion.x/y/z`）；height/width/depth 有限 >0 ≤1e6（`mullion.size`）；name 可选 trim 1..=64 无控制可空格（`mullion.name`）；payload `mullion.payload`。几何：footprint 矩形在平面 z，`(x±w/2, y±d/2)` 宽 X 深 Y，绕 +Z 逆时针；经 `exact_solid` 沿 +Z 挤出 height 生成精确 B-rep（`Body3d`+SOLID_TYPE_KEY；无 modeler → `unsupported-runtime: solid-modeler`；kernel busy → `mullion.kernel_busy`；非单一闭合体 → `mullion.solid`）；Model/active layer/draw_order max+1；BIM category `mullion`，显式名或 `auto_name` `Mullion N`（显式重名允许），psets `Identity Data`（Category/Name/Title）、`Dimensions`（X/Y/Z/Height/Width/Depth/Volume）+ 若 z 处存在 native LEVEL 则 `Level` pset；`insert_with_bim` 一 revision/一步 undo/redo；诊断 `mullion.created`；拒绝零写入。 |
| 竖梃面板与功能区入口 | `BimMullionTools`（`.bim-mullion`）：X/Y/Z/高/宽/深 6 数值 + 可选名称 + 创建按钮，本地 signed decimal/±1e6/正尺寸/1..=64 无控制名称校验，空组安静/部分非法 `bim.mullion.invalid`，`MULLION ...` 派发；BIM_TRAY 新增 `bim.mullion`（kind `bimMullion`，assembly 后）；Massing & Site > `bim.model_by_face` 面板新增第 3 个 small 行“竖梃”（icon `bimCurtainByFace`，`SHELL_ACTIONS.mullion` 聚焦 `bim.mullion`），同列不增宽：Massing zh 677.5px/en 692px 不变；fixture tray 同步、`pendingTools` 空；11 个 `bim.mullion.*` 新键。 |
| 属性/类型编辑面板审计 | ① PSet 折叠按钮 `aria-controls` 改为仅展开时指向列表（折叠移除不再悬空）；② 类型参数“更新参数”增加 `shell.canCommand(edit.command)` 准入，未准入/忙时禁用且不清草稿（点击与 Enter 双检查）；③ 新增 `typeParameterDraftInput`：输入回到宿主当前值即清草稿（避免旧草稿遮盖后续 status）；④ 额外补 Enter 应用（含 IME `isComposing`/keyCode 229 保护）与 Escape 清草稿、`autoComplete=off`/`spellCheck=false`；⑤ 普通属性行 `title` 用完整源名；⑥ 行错误 `role=alert` 稳定 id + 输入/选择 `aria-describedby`、编辑容器 `aria-busy`、字段 title 回退当前值；⑦ CSS 窄托盘 `min-width:0`/`overflow-wrap:anywhere`/类型应用按钮 ellipsis/select focus-visible/touch-action，无新键。 |
| 明细表面板审计 | ① 新增 stale 状态条（`bim.stale`/`bim.stale_refresh`，`role=status`，busy 刷新禁用）；② 有旧行时刷新失败也显示错误（`role=alert`），旧行保留；③ 无文档时按 `documentLabel` 门控不查询，显示 no_document；④ 首读 loading/waiting 统一 `schedulePanelPhase` 显示既有 waiting（`role=status`）；⑤ 分页器仅在 `queriedFilter == filter` 后显示（`sameBimFilter`）；⑥ 行选择按钮 aria 带行名、行名 title、刷新 no-document 禁用/title；⑦ 分组行 ≥22px、长名/行值 ellipsis、stale/pager/export/head 可换行、分页/提示 `overflow-wrap:anywhere`；共享 tray 类选择器统一 `.bim-dock` 前缀；无新键。 |

## 2. 注册、计数、i18n

- 基础 `CommandId` 新增 `Mullion`（**461→462**，Work-only）；`ArchCommand::Mullion(MullionInput{x,y,z,height,width,depth,name})`（`payload_extra/mullion.rs`；arch.rs 保持 1000 行）；`app_arch.rs` 注册 `mullion`；`tests/drawing/mod.rs` 注册 `bim_r31_mullion`。
- cad-ui-core：`command_table/r23.rs` 加 MULLION；`ARGUMENT_SELECTORS` 在 ASSEMBLYRENAME 后 +1；新 `bim_r26_arguments.rs`（前 6 token signed decimal；缺失/非数字 `mullion.payload`；余下 tokens join 可选 name，超长/控制交 app `mullion.name`）；`command_vocabulary` +1；`EXPECTED_COMMAND_COUNT` **461→462**；snap_grid +1；旧尾片断言整体 +1 偏移。
- 前端：`ARGUMENT_COMMANDS` **424→425**（末项 MULLION）；grammar `isMullionArgument`（6 signed decimal + 可选 name 1..=64 无控制，requiresArgument）；catalog `bim.mullion.title`+`bimCurtainByFace`；BIM_COMMANDS/command-text/helpers 同步；精确列表/registry/suggestions 同步。
- i18n 新增 11 键（`bim.mullion.title/hint/x/y/z/height/width/depth/name/create/invalid`），**11490→11501**；34 个计数测试同步；插件镜像 BIM 集合加 `MULLION`。
- 修复：scheduleaudit 新增 `.bim-schedule__rows .concept-rows__label` 等共享 tray 类选择器未以 `.bim-dock` 前缀 → 改 `.bim-dock .bim-schedule* ...` 并更新 test；cargo fmt 无 Rust 格式问题。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6302 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1858 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7697 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11501 keys** |
| `check-file-size.py` | OK，**9093 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r31-2026-12-30/`：`01-mullion.png`、`02-massing.png` + 2 log + README；探针 `scripts/lib/linux-bim/r31-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-mullion.png`：展开 BIM 托盘“竖梃”面板（`panelPresent=true`，7 个输入：X/Y/Z/高度/宽度/深度/名称（可选））；填入 `0,0,0,3,1,0.5,Post` 后创建按钮可用（`createDisabled=false`）并点击；实体数 4→5（新增竖梃实体，画面出现实体投影）；无 alert/错误。
- `02-massing.png`：体量和场地页签“按面建模”面板：按钮含 墙（按面）/屋顶（按面）/幕墙（按面）/竖梃（`mullionRowFound=true`），`truncated=[]`（无截断），画面布局紧凑无溢出。
- 两份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 竖梃：仅竖直竖梃（无水平/倾斜/沿幕墙网格布置，非 CURTAINBYFACE 网格成员）；显式重名允许、自动名按已存 mullion 行计数；无 modeler/kernel busy 依赖既有拒绝；测试用 fake extrude modeler（非真实 kernel 实体体积）；Massing 行复用 `bimCurtainByFace` 图标；22px/窄托盘输入换行未目视；截图为平面投影下的灰色实体。
- 属性/类型编辑：`FAMILYTYPEEDIT` 仍无异步拒绝内联回传（单向派发）；派发即清草稿仍是既有权衡（host 异步入队拒绝字段回旧值无错误显示，仅未准入不清草稿）；ARIA 读屏/窄托盘/原生 select 外观未目视。
- 明细表：stale/刷新失败/无文档/筛选门控为源码与 store 模型测试；`.bim-schedule__group-row > span:first-child` 同时影响 System Browser 分组行截断未做视觉回归；窄托盘三列行换行未目视。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
