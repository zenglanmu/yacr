# BIM 域 R45：幕墙网格创建 `CURTAINGRID`、面板与 Massing 入口（2026-12-30，总第 352 轮）

本轮 2 个实现代理并行（`r45-curtaingrid`、`r45-curtaingridui`）+ `r45-registry` 统一接线（共 3 个）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增能力

| 范围 | 行为摘要 |
|---|---|
| 幕墙网格 `CURTAINGRID` | 语法 `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>`；x/y/z 有限 ±1e6（`curtaingrid.x/y/z`）；width/height/spacing/mullion/depth 有限 >0 ≤1e6（`curtaingrid.size`）；payload `curtaingrid.payload`；无 name 参数。网格：沿 width 用 spacing 得竖梃 x 位置（从 0 起每 spacing 一个且 `< length - 1e-9*max(length,1)`，末尾恒加 length）；沿 height 同理横梃 z 位置；每轴/合计 > `MAX_CURTAIN_FRAMES`（256）→ `curtaingrid.count` 零写入。几何：竖梃同 MULLION（XY 四角 `(x_i±mullion/2, y±depth/2, z)` 绕 +Z，`exact_solid` +Z 高 height）；横梃同 MULLIONH（YZ 四角 `(x, y±depth/2, z_j±mullion/2)` 绕 +X，`exact_solid` +X 长 width）；每 frame 检查单闭合（`curtaingrid.solid`）；无 modeler `unsupported-runtime: solid-modeler`；kernel busy `curtaingrid.kernel_busy`。BIM：category `mullion`；一次 auto_name 得起始号并按创建顺序连续（与竖直/水平共享计数）；竖梃 Dimensions X/Y/Z/Height/Width/Depth/Volume=mullion*depth*height；横梃 X/Y/Z/Length/Height/Depth/Volume=width*mullion*depth；各自在真实高度 z/z_j 处 `level_pset_for_z`（无 native LEVEL 不伪造）；全部 frame **一次** `insert_with_bim` = 1 revision、1 undo（全删）/redo（全恢复）；Model/active layer，draw_order 连续；`outcome.objects` 按创建顺序；诊断 `curtaingrid.created`（含 counts/origin/dims/spacing/mullion/depth/volume/entities）；拒绝零写入。 |
| 幕墙网格面板与入口 | `BimCurtainGridTools`（`.bim-curtaingrid`）：8 字段 X/Y/Z/宽度/高度/间距/竖梃/深度 + “创建幕墙网格”；signed decimal/±1e6/正尺寸校验；空组安静、部分非法 `bim.curtaingrid.invalid`；`shell.runCommand('CURTAINGRID ...')`；输入 title/aria-label/aria-invalid；22px/窄托盘换行；BIM_TRAY 在 `bim.mullion` 后加 `bim.curtaingrid`（kind `bimCurtainGrid`）；Massing & Site `bim.model_by_face` 第 5 行（第 4 个 small；icon `bimCurtainByFace`；`SHELL_ACTIONS.curtainGrid` 聚焦）；Massing 宽 zh 783.5/en 798.0（+106px 因 small 换至第二列；1920 边距 >1100）；fixture tray 同步、`pendingTools` 空。新增 5 键：`bim.curtaingrid.title`（幕墙网格/Curtain Grid）、hint、spacing（间距/Spacing）、create（创建幕墙网格/Create Curtain Grid）、invalid（请输入有效的幕墙网格原点、尺寸、间距与竖梃。/…）；其余字段标签复用 `bim.mullion.x/y/z/width/height/depth/title`。 |

## 2. 注册、计数、i18n

- 基础 `CommandId` 新增 `CurtainGrid`（**463→464**，Work-only）；`ArchCommand::CurtainGrid(CurtainGridInput{x,y,z,width,height,spacing,mullion,depth})`（`payload_extra/curtaingrid.rs`；arch.rs 保持 1000 行）；`app_arch.rs` 加 `mod curtaingrid;`；`tests/drawing/mod.rs` 注册 `bim_r45_curtain_grid`。
- cad-ui-core：`command_table/r23.rs` 加 CURTAINGRID；`ARGUMENT_SELECTORS` 在 MULLIONH 后 +1（共 17 尾片）；`bim_r26_arguments.rs` 增 `parse_curtaingrid_argument`（8 signed decimal，缺失/非数字/多余 `curtaingrid.payload`；无 name）；`command_vocabulary` +1；`EXPECTED_COMMAND_COUNT` **463→464**；snap_grid +1；旧尾片断言整体 +1 偏移；新 `bim_r27_arguments.rs`。
- 前端：`ARGUMENT_COMMANDS` **426→427**（末项 CURTAINGRID）；grammar `isCurtainGridArgument`（8 signed decimal、requiresArgument）；catalog `bim.curtaingrid.title`+`bimCurtainByFace`；BIM_COMMANDS/command-text/helpers 同步；精确列表/registry/suggestions 同步。
- i18n 新增 5 键，**11511→11516**；37 个测试文件计数同步；插件镜像 BIM 集合加 `CURTAINGRID`。
- 修复：curtaingrid 横梃 Level 查询误用局部 z_positions 未加原点 z → 改 `z + local_z`（实现 bug，缺失 Level）；TwoShellModeler 重复壳 non-manifold → `shifted_shell` 两不相交单位盒，命中 `curtaingrid.solid`；`bim_r26_arguments.rs` round31 tail 断言未随 CURTAINGRID 更新（left 含 CURTAINGRID vs 仅 MULLIONH）→ 改精确 `[MULLIONH, CURTAINGRID]` 并补 round45 断言。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6339 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1871 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **8096 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11516 keys** |
| `check-file-size.py` | OK，**9167 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r45-2026-12-30/`：`01-curtaingrid.png` + log + README；探针 `scripts/lib/linux-bim/r45-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-curtaingrid.png`：BIM 托盘 More 展开“幕墙网格”（moreFound=true，panelPresent=true），8 个输入 X/Y/Z/宽度/高度/间距/竖梃/深度；填入 `0,0,0,4,3,2,0.1,0.2` 后创建按钮可用（createDisabled=false）并点击；实体数 4→10（6 个网格 frame：3 竖 + 3 横），无 alert/错误；画面显示面板字段与创建按钮。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 幕墙网格：仅竖直 XZ 平面、固定间距均分（含两端）、无斜网格/自定义间距列表/沿任意面/洞口/面板填充；frame 数上限 256；无 name/前缀；自动名与竖梃/横梃共享计数；exact_solid fake modeler 测试（非真实 kernel 体积）；Level 仅 z 处 native LEVEL；截图为平面投影；Massing 第 4 small 换第二列使宽 +106px（zh 783.5/en 798.0）为公式计算未真机多语言核对；22px/窄托盘未目视。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
