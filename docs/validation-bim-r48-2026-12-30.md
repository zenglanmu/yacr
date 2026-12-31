# BIM 域 R48：幕墙网格自定义网格线位置 `XPOS`/`ZPOS`、面板字段与解析/文案（2026-12-30，总第 355 轮）

本轮 3 个子代理并行（`r48-gridpos`、`r48-gridposui`、`r48-gridposreg`），主控合并、测试、截图、提交推送；本轮无新命令 id/新表（无需插件变更）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进

| 范围 | 行为摘要 |
|---|---|
| `CURTAINGRID ... [PANEL] [XPOS ...] [ZPOS ...]` 自定义网格线 | 语法扩展：8 base + 可选 `PANEL <thickness>` + 可选 `XPOS <p...>` + 可选 `ZPOS <p...>`（固定顺序 PANEL→XPOS→ZPOS）；未给某轴位置时该轴仍用 spacing 均分（含两端），给了则用显式局部偏移（相对 x/z 原点），不自动补端点。位置校验（app）：数量 ≥2、有限、0..=length 含端点、严格递增（无容差，重复/递减拒绝）→ `curtaingrid.positions` 拒绝零写；`spacing` 仍按旧规则 >0 ≤1e6。绝对网格线 = x+p / z+p；竖梃/横梃/面板/clear bay/psets/Level/Volume 全由此派生；frames >256 或 frames+panels >256 → `curtaingrid.count`；panel clear 宽/高 ≤1e-9/非有限 → `curtaingrid.panel`；无 XPOS/ZPOS 时几何/命名/psets/诊断/错误逐字旧行为；显式位置场景诊断沿用 `spacing {spacing}` 文案与 panel 后缀；单事务/一步 undo/redo。 |
| 面板 UI | `BimCurtainGridTools` 11 字段：前 9 项 X/Y/Z/宽度/高度/间距/竖梃/深度/嵌板厚度 + `网格线 X 偏移`（`bim.curtaingrid.xpos` = 网格线 X 偏移 / X Grid Positions）+ `网格线 Z 偏移`（`bim.curtaingrid.zpos` = 网格线 Z 偏移 / Z Grid Positions）；xpos/zpos 可选，空/空白省略；支持空格/英文逗号/混合分隔，输出统一单空格；每 token signed decimal（允许 +/0/小数，无指数/裸点），至少 2 个、严格递增、≥0 且 ≤ width/height；空 token（`0,,2`、首尾逗号、连续逗号）拒绝；非法/仅可选非法 → `bim.curtaingrid.invalid`；8 必填+panel+xpos+zpos 全空才安静；命令顺序 PANEL→XPOS→ZPOS；无新字段旧命令逐字；`CURTAIN_GRID_FIELDS` 11 项（kind 分布 coordinate×3、positive-length×6、positions×2；optional 后 3 项）；11 输入 title/aria-label/aria-invalid、22px、窄托盘 wrap；hint 更新为“...；可选嵌板厚度填充网格，X/Z 偏移可用空格或逗号分列自定义网格线。”/en 对应。 |
| 解析/文案/注册 | Rust `parse_curtaingrid_argument`：8 base + 固定顺序 `PANEL <t>`、`XPOS <p...>`、`ZPOS <p...>`；关键字 ASCII 大小写不敏感；每组至少 1 个 signed-decimal，收集到下一关键字/结尾；缺值/未知/重复/乱序/关键字当值/非数字/控制字符/多余 → `curtaingrid.payload`；值 0/负/越界透传 app（app 校验 positions / panel）；构造 `CurtainGridInput{..., panel, x_positions, z_positions}`；`bim_r27_arguments` helper 补空 vec + 新增 XPOS/ZPOS 正反例。前端 `isCurtainGridArgument` 固定顺序，PANEL thickness 本地拒 0/负，XPOS/ZPOS 仅校验 signed-decimal 形状（0/负透传，UI model/app 校验）；grammar 不接受逗号 token（UI 模型先拆分输出空格）；wire 保留关键字大小写。i18n 新增 2 键，**11517→11519**，39 测试文件计数同步；`bim-r45-registry` 更新 8 键/11 字段/语法正反；新 `bim-r48-curtain-grid-positions.test.ts`。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **464**、`ARGUMENT_COMMANDS` **427**、`EXPECTED_COMMAND_COUNT` 464）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（命令归属不变，未推送插件）。
- i18n 新增 2 键 `bim.curtaingrid.xpos/zpos`，**11517→11519**；`bim.curtaingrid.hint` 文案更新；39 个测试文件计数/断言同步。
- 修复：`bim_r48_curtain_grid_positions` 诊断面板 volume 断言精确 `1.05` vs 浮点 `1.0500000000000003` → 改解析数值容差 1e-9 并保留实体范围/顺序；未用 `horizontal` 警告清理；clippy `neg_cmp_op_on_partial_ord`（`!(position > prev)`）→ `position <= prev`（位置有限先已校验）；主控注册 `mod bim_r48_curtain_grid_positions;` 并 fmt。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6353 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1878 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **8136 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11519 keys** |
| `check-file-size.py` | OK，**9177 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r48-2026-12-30/`：`01-gridpositions.png` + log + README；探针 `scripts/lib/linux-bim/r48-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-gridpositions.png`：BIM 托盘 More 展开“幕墙网格”（panelPresent=true），11 个输入（含嵌板厚度、网格线 X 偏移、网格线 Z 偏移）；填入 `0,0,0,4,3,2,0.1,0.2,0.04,0,1.5,4,0.5,2.5,3` 创建按钮可用（createDisabled=false）并点击；实体数 4→14（3 竖+3 横+4 面板，按自定义 XPOS 0/1.5/4、ZPOS 0.5/2.5/3 生成），无 alert/错误；画面显示面板与 X 偏移字段（面板高度限制下 Z 偏移/创建按钮需滚动查看）。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 自定义网格线：仅竖直 XZ 平面；XPOS/ZPOS 为局部偏移、必须 0..=width/height 且严格递增；不自动补端点（可自定义不含边界的网格线）；不支持任意面/斜网格；显式位置仍要求 spacing 参数且校验；上限 256 含 frames+panels；伪 modeler 测试非真实 kernel 体积；Level/诊断沿用旧文案（spacing 仍显示原值）；截图为平面投影，未目视不同位置布局/材质/颜色；11 字段面板在固定高度托盘需滚动，Z 偏移/创建按钮可能被折叠（截图可见 X 偏移，Z 偏移/按钮需下滚）未目视滚动后观感。
- 解析：Rust parser 每组 positions 至少 1 个，app 要求 ≥2；0/负/越界透传 app 拒 `curtaingrid.positions`；前端 grammar XPOS/ZPOS 仅形状校验（0/负通过），UI model 本地拒 0/负/越界/单值；grammar 不接受逗号 token（UI 拆分）；wire 大小写保留；`PANEL` 仅单 thickness。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
