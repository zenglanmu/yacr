# BIM 域 R49：幕墙网格可选组名称 `NAME`、Group 属性与面板字段（2026-12-30，总第 356 轮）

本轮 3 个子代理并行（`r49-gridname`、`r49-gridnameui`、`r49-gridnamereg`），主控合并、测试、截图、提交推送；本轮无新命令 id/新表（无需插件变更）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进

| 范围 | 行为摘要 |
|---|---|
| `CURTAINGRID ... [NAME <name...>]` 组名称 | 语法扩展：在 PANEL/XPOS/ZPOS 之后可选 `NAME <name tokens...>`（NAME 必须最后，余下全部 token 作为名称文本，空格 join 单空格 trim；允许名称包含空格/多 token/看起来像 PANEL/XPOS/ZPOS/NAME 的词；NAME 后无 token → `curtaingrid.payload`；`XPOS NAME foo`/`ZPOS NAME foo` 因位置组缺值 → `curtaingrid.payload`；关键字大小写不敏感、顺序固定 PANEL→XPOS→ZPOS→NAME）。app 校验：`Some(name)` trim 后 1..=64 code points、无 C0/C1 控制字符 → `curtaingrid.name` 拒绝零写；`None` 不校验。语义：仅标记整组，实体 Name 仍自动 `Mullion N`/`Panel N`；每个 frame 与 panel 的 `Identity Data` 在 Title 后追加 `Group = name`（无 NAME 时 psets 精确旧列表不变）；有 NAME 时 `curtaingrid.created` 末尾追加 `; group <name>`（无 NAME 诊断逐字旧）。事务/几何/命名/计数/错误顺序/诊断前缀保持；无 NAME 旧行为逐字。 |
| 面板 UI | `BimCurtainGridTools` 12 字段：前 11 项（X/Y/Z/宽/高/间距/竖梃/深度/嵌板厚度/网格线 X 偏移/网格线 Z 偏移）+ `组名称（可选）`（`bim.curtaingrid.name` = 组名称（可选）/Group Name (optional)）；kind 固定 `'name'`；name 空/空白省略；非空 trim、内部空白折叠单空格（含 NBSP）、按 code points 1..=64、拒 C0/C1/U+2028/U+2029；非法 → `bim.curtaingrid.invalid`；12 字段全空白安静；命令顺序 base→PANEL→XPOS→ZPOS→NAME（NAME 最后、可含空格）；无新字段旧命令逐字；12 输入 title/aria-label/aria-invalid、kind name 用 `inputMode="text"`、22px/窄托盘 wrap（5.5rem 宽度保持）；hint 更新为“...；可选嵌板厚度填充网格，X/Z 偏移可用空格或逗号分列自定义网格线，组名称标记整组。”/en 对应。 |
| 解析/文案/注册 | Rust `parse_curtaingrid_argument`：新增 `NAME` 关键字，遇到后余下全部 token 单空格 join trim 为 name 并 break（即使为关键字词）；裸 NAME → `curtaingrid.payload`；控制字符全局 payload；长度交 app `curtaingrid.name`；构造 `CurtainGridInput{..., name}`；`bim_r27_arguments` helper 补 `name: None` + NAME 正反例。前端 `isCurtainGridArgument` 固定顺序，NAME 最后+≥1 token，名称合并后 1..=64 code points、无控制，否则本地拒；无 NAME 旧语法保持；wire 保留关键字大小写。i18n 新增 1 键 `bim.curtaingrid.name`，**11519→11520**，40 测试文件 96 处计数同步；`bim-r45-registry` 更新 9 键/12 字段（kind [coordinate×3, positive-length×6, positions×2, name×1]、optional 后 4 项）/语法正反；`bim-r47`/`bim-r48` registry 测试新 hint/11520/9 键清单；新 `bim-r49-curtain-grid-name.test.ts`。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **464**、`ARGUMENT_COMMANDS` **427**、`EXPECTED_COMMAND_COUNT` 464）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（命令归属不变，未推送插件）。
- i18n 新增 1 键 `bim.curtaingrid.name`，**11519→11520**；`bim.curtaingrid.hint` 文案更新；40 个测试文件计数/断言同步。
- 修复：三支合并后主控直接跑通全部 Rust/前端测试，无额外派发修复；主控 `cargo fmt`（`bim_r47_curtain_panel.rs` 格式化）。解释边界确认：按“NAME 后余下全部为名称文本”，`NAME a NAME b`/`NAME a XPOS 1` 作为名称接受（名称含关键字词），不是重复/提前关键字拒绝，已在测试注释/本次记录说明。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6357 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1880 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **8143 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11520 keys** |
| `check-file-size.py` | OK，**9179 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r49-2026-12-30/`：`01-groupname.png` + log + README；探针 `scripts/lib/linux-bim/r49-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-groupname.png`：BIM 托盘 More 展开“幕墙网格”（panelPresent=true），12 个输入（含嵌板厚度、网格线 X/Z 偏移、组名称）；填入 `0,0,0,4,3,2,0.1,0.2,0.04,0,1.5,4,0.5,2.5,3,Corner A` 创建按钮可用（createDisabled=false）并点击；实体数 4→14（3 竖+3 横+4 面板，按自定义位置与组名 Corner A），无 alert/错误；画面可见 组名称（可选） Corner A 与 X/Z 偏移字段。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 组名称：仅幕墙网格 frames/panels 的 pset `Group` 标记 + 诊断 group；不创建独立 BIM 组/选择集，不支持按 Group 一键选择/编辑/删除；实体 Name 仍自动 Mullion/Panel；`NAME` 必须最后、余下全部 token 为名称（名称含 `PANEL`/`XPOS`/`ZPOS`/`NAME` 词按文本接受，`NAME a NAME b` 名称是 `a NAME b` 而非重复关键字拒绝）；Rust parser 不校验长度（app 1..=64），前端 grammar 校验 1..=64；允许多字节 64 code points；截图平面投影未目视 Group 属性/材质/颜色；12 字段面板在固定高度托盘需滚动（截图中 12 字段均可见部分? 画面可见前 12 字段到组名称，创建按钮需下滚未目视）；未目视窄托盘。
- 其他幕墙网格缺口仍存：任意面/选中幕墙面拟合、实体组选择编辑、嵌板材质/类型、独立 placement 预览、网格线创建后增删。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
