# BIM 域 R50：幕墙网格可选嵌板材料 `MATERIAL`、Material 属性与面板字段（2026-12-30，总第 357 轮）

本轮 3 个子代理并行（`r50-gridmat`、`r50-gridmatui`、`r50-gridmatreg`），主控合并、测试、截图、提交推送；本轮无新命令 id/新表（无需插件变更）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进

| 范围 | 行为摘要 |
|---|---|
| `CURTAINGRID ... [MATERIAL <material...>] [NAME ...]` 嵌板材料 | 语法扩展：`PANEL→XPOS→ZPOS→MATERIAL→NAME` 固定顺序；MATERIAL 位于 NAME 前，收集 token 直到独立 `NAME` 或结尾（≥1 token；`PANEL/XPOS/ZPOS/MATERIAL` 词可作为材料文本；独立 `NAME` 结束材料并开始组名）；材料值单空格 join trim；必须已给 `PANEL`（否则 `curtaingrid.material` 拒绝零写）；`validate_name("curtaingrid.material", raw)` 1..=64 code points 无 C0/C1 控制；无 MATERIAL 旧行为/psets/诊断逐字。写入：仅 **panel** 的 `Identity Data` 在现有字段后（Group 之后）追加 `Material = <material>`（frame 永不写 Material；无 MATERIAL 逐字旧）；诊断有 MATERIAL 时追加 `; material <m>`（在 group 之前，即 `...; material M; group G`；无 MATERIAL 旧文本逐字）。`MATERIALTAKEOFF` 可解析该 Material 文本属性聚合面板体积（新测试：frames unassigned 6/4.5 + panels Low E Glass 4/2.5，report 2 materials/10 measured/total 7）；事务/几何/计数/错误顺序/命名保持；拒绝零写。 |
| 面板 UI | `BimCurtainGridTools` 13 字段：x,y,z,width,height,spacing,mullion,depth,panel,xpos,zpos,`material`,name；`嵌板材料（可选）`（`bim.curtaingrid.material` = 嵌板材料（可选）/Panel Material (optional)，kind `material`）；空/空白省略；非空 trim、内部空白折叠单空格、1..=64 code points、拒 C0/C1/U+2028/U+2029、拒独立 `NAME` token（大小写不敏感；与 parser 中 NAME 终止材料对齐）；**material 非空且 panel 空 → invalid/命令 null**；`PANEL/XPOS/ZPOS` 词可作为材料文本；命令顺序 base→PANEL→XPOS→ZPOS→MATERIAL→NAME；无新字段旧命令逐字；13 字段全空白安静；13 输入 title/aria-label/aria-invalid、material/name 用 `inputMode="text"`、22px/wrap；hint 更新为“...；可选嵌板厚度填充网格（可指定嵌板材料），X/Z 偏移可用空格或逗号分列自定义网格线，组名称标记整组。”/en 对应。 |
| 解析/文案/注册 | Rust `parse_curtaingrid_argument`：固定顺序，新增 MATERIAL 分支收集到 NAME/结尾（≥1；缺值/顺序错/未知/重复前序/控制字符 → `curtaingrid.payload`；长度由 app 校验；无 PANEL 的 `MATERIAL Glass` grammar/parser 接受，由 app `curtaingrid.material`/UI invalid 拒）；`bim_r27_arguments` helper 补 `material: None`；新增 `bim_r50_arguments.rs`（tests_commands.rs 注册；拆分因 r27 超 1000 行）。前端 `isCurtainGridArgument` 固定顺序，MATERIAL ≥1 token 到 NAME/结尾、合并后 1..=64/无控制，NAME 最后；wire 保留大小写。i18n 新增 1 键 `bim.curtaingrid.material`，**11520→11521**，42 测试文件 100 处计数同步；`bim-r45-registry` 10 键/13 字段（kind [coordinate×3, positive-length×6, positions×2, material, name]、optional 后 5 项）/语法正反；`bim-r47`/`r48`/`r49` registry 更新；新 `bim-r50-curtain-grid-material.test.ts`。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **464**、`ARGUMENT_COMMANDS` **427**、`EXPECTED_COMMAND_COUNT` 464）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（命令归属不变，未推送插件）。
- i18n 新增 1 键 `bim.curtaingrid.material`，**11520→11521**；`bim.curtaingrid.hint` 文案更新；42 个测试文件计数/断言同步。
- 修复：三支合并后主控直接跑通全部 Rust/前端测试（无额外派发修复）；主控 `cargo fmt`（`bim_r50_curtain_grid_material.rs` 格式化）。语义确认：材料文本无法包含独立 `NAME` 关键字（parser 把其当组名起点；UI 本地拒独立 NAME token）；`MATERIAL Glass NAME Corner` = material Glass + name Corner；`MATERIAL NAME` = 缺值 payload；`MATERIAL Glass MATERIAL Steel` 中第二个 MATERIAL 属材料文本（非重复关键字）。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6364 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1882 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **8150 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11521 keys** |
| `check-file-size.py` | OK，**9183 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r50-2026-12-30/`：`01-panelmaterial.png` + log + README；探针 `scripts/lib/linux-bim/r50-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-panelmaterial.png`：BIM 托盘 More 展开“幕墙网格”（panelPresent=true），13 个输入（含嵌板厚度、X/Z 偏移、嵌板材料、组名称）；填入 `0,0,0,4,3,2,0.1,0.2,0.04,0,1.5,4,0.5,2.5,3,Glass A,Corner A` 创建按钮可用（createDisabled=false）并点击；实体数 4→14（3 竖+3 横+4 面板，面板 Material Low?=Glass A、Group Corner A），无 alert/错误；画面可见嵌板材料输入（下方组名称/创建按钮需滚动）。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 材料仅为 panel Identity Data 的 `Material` 文本属性 + MATERIALTAKEOFF 聚合（非文档材质表引用/非渲染颜色/无纹理/无 Ctrl 材质）；frames 永远 unassigned；材料无 PANEL 拒绝；MATERIAL 后独立 `NAME` 关键字无法作为材料文本（parser 语义），UI 本地拒独立 NAME token；`MATERIAL Glass MATERIAL Steel` 视为材料文本；材料 1..=64 无控制；截图为平面投影未目视 Material/材质颜色；13 字段面板在固定高度托盘需滚动（组名称/创建按钮未截图可见）。
- 其余幕墙网格缺口：任意面/选中幕墙面拟合、实体组选择编辑/按 Group 选择、嵌板族/类型/玻璃透明、独立 placement 预览、网格线创建后增删。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
