# BIM 域 R47：幕墙网格可选幕墙嵌板 `PANEL`、面板字段与解析/文案（2026-12-30，总第 354 轮）

本轮 3 个子代理并行（`r47-curtainpanel`、`r47-curtainpanelui`、`r47-curtainpanelreg`），主控合并、测试、截图、提交推送；本轮无新命令 id/新表（无需插件变更）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进

| 范围 | 行为摘要 |
|---|---|
| `CURTAINGRID ... [PANEL <thickness>]` 嵌板 | 语法扩展为 8 个数值 + 可选 `PANEL <thickness>`；无 PANEL 时旧行为（frame 几何/命名/psets/计数/诊断/错误）逐字不变。thickness 有限 >0 ≤1e6（`curtaingrid.panel`）；bay 数 `(xs.len()-1)*(zs.len()-1)`，每 bay clear 宽 `xs[i+1]-xs[i]-mullion`、clear 高 `zs[j+1]-zs[j]-mullion`；任一 bay ≤1e-9/非有限 → `curtaingrid.panel` 零写；frames+panels >256 → `curtaingrid.count` 零写（`... N frames + M panels = T elements; the limit is 256`）。面板几何：x∈[x_i+m/2, x_{i+1}-m/2]、z∈[z_j+m/2, z_{j+1}-m/2]、y∈[y-t/2,y+t/2]；footprint XY 四角在 z_low 绕 +Z，`exact_solid` 方向 +Z、distance=cleared height、marker curtaingrid；category `curtain_panel`；`auto_name("curtain_panel","Panel")` 起始号一次、按 bay 顺序（i X 外层、j Z 内层）连续、与 mullion 计数互不影响；Identity Data(Category/Name/Title)、Dimensions X/Y/Z=面板中心、Width/Height/Thickness/Volume=w*h*t、Level=level_pset_for_z(cz)；竖梃→横梃→面板同一 `insert_with_bim` = 1 revision/1 undo 全删/redo 全恢复；outcome.objects 同序；诊断无 PANEL 保持原文本，有 PANEL 追加 `; panels N with thickness T, volume V; panel entities [...]`；无 modeler/kernel busy/双壳沿 curtaingrid.* 拒绝零写。 |
| 面板 UI | `BimCurtainGridTools` 9 字段：X/Y/Z/宽度/高度/间距/竖梃/深度/嵌板厚度（可选，`bim.curtaingrid.panel` = 嵌板厚度/Panel Thickness）；可选字段空/空白不输出 PANEL（旧 8 参数命令逐字），非空正数有限 ≤1e6 输出 `... PANEL <thickness>`；仅 panel 非法/必填缺失报 `bim.curtaingrid.invalid`；9 字段全空且 panel 空安静；9 输入 title/aria-label/aria-invalid、22px、宽度约束；`CURTAIN_GRID_FIELDS` 9 项（第 9 项 optional/positive-length）；`bim.curtaingrid.hint` 更新为“输入网格原点、范围、间距与竖梃尺寸以创建幕墙网格；可选嵌板厚度填充网格。”/en 对应；创建按钮仍仅 command 非 null 启用、单次 runCommand。 |
| 解析/文案/注册 | Rust `parse_curtaingrid_argument` 接受 8 或 10 tokens；10 时第 9 token ASCII 大小写不敏感 `PANEL`、第 10 用 `parse_signed_decimal` 透传 f64（0/负交 app 校验 `curtaingrid.panel`）；缺失值/多余/错误关键字/非数字/控制字符 → `curtaingrid.payload`；构造 `CurtainGridInput{...,panel:Some/None}`；`bim_r27_arguments` helper 补 panel 并新增 PANEL 正反例。前端 `isCurtainGridArgument` 允许 8 或 10 tokens，PANEL 大小写不敏感、thickness 必须 >0 有限 signed-decimal（0/负/缺/多/非法本地拒）；i18n 新增 1 键，**11516→11517**，38 测试文件 88 处计数同步；`bim-r45-registry` 更新 6 键/9 字段/语法正反；新 `bim-r47-curtain-panel-registry.test.ts`。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **464**、`ARGUMENT_COMMANDS` **427**、`EXPECTED_COMMAND_COUNT` 464）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（命令归属不变，未推送插件）。
- i18n 新增 1 键 `bim.curtaingrid.panel`，**11516→11517**；`bim.curtaingrid.hint` 文案更新；38 个测试文件计数/断言同步。
- 修复：无需派发额外测试修复（三支合并后主控直接跑通全部 Rust/前端测试）；主控注册 `mod bim_r47_curtain_panel;` 并 `cargo fmt`（`bim_r27_arguments.rs` 格式化）。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6346 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1874 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **8129 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11517 keys** |
| `check-file-size.py` | OK，**9174 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r47-2026-12-30/`：`01-curtainpanel.png` + log + README；探针 `scripts/lib/linux-bim/r47-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-curtainpanel.png`：BIM 托盘 More 展开“幕墙网格”（moreFound/panelPresent=true），9 个输入（含“嵌板厚度”）；hint 显示“...；可选嵌板厚度填充网格。”；填入 `0,0,0,4,3,2,0.1,0.2,0.04` 创建按钮可用（createDisabled=false）并点击；实体数 4→14（6 frames 3 竖+3 横 + 4 panels），无 alert/错误；画面显示面板 9 字段与创建按钮。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 幕墙嵌板：仅竖直 XZ 平面规则网格；bay 面板为实心矩形薄板（非玻璃透明/非族实例/无门窗替换/无材质）；嵌板只按 clear 内表面计算（bay 宽/高 ≤ mullion 拒绝）；仍不支持自定义网格线位置、任意面/斜网格、整组命名/选择编辑、独立 placement 预览；上限 256 含 frames+panels；自动名 Panel N 独立计数；fake modeler 测试非真实 kernel 体积；Level 按面板中心 z；截图为平面投影（未目视嵌板不同材质/颜色）；22px/窄托盘第 9 字段未目视。
- 解析：Rust 端 `PANEL` 值 0/负透传 app 拒绝 `curtaingrid.panel`；前端 grammar 本地拒 0/负；wire 大小写保留；`PANEL` 仅接受单 thickness；无 name/group 参数。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
