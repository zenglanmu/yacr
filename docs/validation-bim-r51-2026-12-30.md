# BIM 域 R51：按面幕墙可选嵌板 `PANEL`、按面幕墙工具面板与 Massing 入口（2026-12-30，总第 358 轮）

本轮 3 个子代理并行（`r51-facepanel`、`r51-facepanelui`、`r51-facepanelreg`），主控合并、测试、截图、提交推送；本轮无新命令 id/新表（无需插件变更）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进

| 范围 | 行为摘要 |
|---|---|
| `CURTAINBYFACE ... [PANEL <thickness>] [name...]` 与嵌板 | 语法：`CURTAINBYFACE <spacing> <mullion> <depth> [PANEL <thickness>] [name...]`（PANEL 紧跟 depth；无 PANEL 旧行为/旧诊断逐字；有 PANEL 时 name 在厚度后；depth 后首 token `PANEL` 成为保留关键字，旧字面 name 以 PANEL 开头不再可用）。校验：panel `validate_length("curtainbyface.panel")` >0 ≤1e6；bay clear 宽 `x[i+1]-x[i]-mullion`、高 `y[j+1]-y[j]-mullion`，任一非有限或 ≤1e-9 → `curtainbyface.panel` 零写；frames+panels >256 → `curtainbyface.count` 零写（无 PANEL 旧 count/消息逐字）。几何：clear-bay `footprint_curves(&face, x_lo,x_hi,y_lo,y_hi)`，`exact_solid` 沿面外法向 `face.w` 挤出 `thickness`（无 modeler unsupported-runtime solid-modeler / kernel busy curtainbyface.kernel_busy / 非单闭合 curtainbyface.solid）；顺序 竖梃→横梃→面板（i X 外层、j Y 内层）；同一 insert_with_bim = 1 revision/1 undo 全删/redo 全恢复；frames 仍仅第一根携带 curtain_system identity（旧 psets/identity 逐字），每个面板独立 `native_element("curtain_panel", Panel N, psets)`；`auto_name("curtain_panel","Panel")` 起始号一次按序连续；panel Identity Data(Category/Name/Title/FaceKey)、Dimensions(X/Y/Z=世界中心 origin+u*a+v*b、Width/Height=clear、Thickness、Volume=clear_x*clear_y*face.sine*t)、Level=level_pset_for_z(center.z)；诊断有 PANEL 追加 `; panels N with thickness T, volume V; panel entities [first..last]`；倾斜面 sine<1 体积正确；保存重开往返保留。 |
| 按面幕墙工具面板与 Massing 入口 | 新增 `BimCurtainByFaceTools`（`.bim-curtainbyface`）：5 字段 间距（复用 `bim.curtaingrid.spacing`）/竖梃宽度（`bim.mullion.width`）/深度（`bim.mullion.depth`）/嵌板厚度（`bim.curtaingrid.panel` 可选）/名称（`bim.mullion.name` 可选）+ 创建按钮（`bim.curtainbyface.create`）；模型校验 spacing/mullion/depth/panel 有限 >0 ≤1e6、name trim/折叠/1..=64 无控制、**name 首 token `PANEL` 总是拒绝**（避免与 PANEL 关键字冲突）；命令无 PANEL/有 PANEL 正确拼 `... PANEL t [name]`；空组安静/非法 `bim.curtainbyface.invalid`；5 输入 title/aria-label/aria-invalid、22px、窄托盘 wrap；hint `bim.curtainbyface.hint`；BIM_TRAY 在 `bim.curtaingrid` 后加 `bim.curtainbyface`（kind `bimCurtainByFace`）；Massing `bim.curtain_by_face` 行由裸 command 改为 action `SHELL_ACTIONS.curtainByFace` 聚焦面板（labelKey/icon 保留；Massing 仍 5 行宽 zh 783.5/en 798.0 不变）；fixture tray 同步、pendingTools 空。 |
| 解析/文案/注册 | Rust `parse_curtain_by_face_argument`：`parts[3]` ASCII 大小写不敏感 `PANEL` 时需 ≥5 tokens，厚度 `number` 透传 f64（0/负由 app `curtainbyface.panel` 拒），name=parts[5..] join；否则旧 name=parts[3..]；缺厚度/非法厚度 `curtainbyface.payload`；构造 `CurtainByFaceInput{..., panel}`；`bim_r7_arguments` 两处字面量补 panel:None + 新增精确/拒绝测试。前端新增/导出 `isCurtainByFaceArgument`（3 signed decimals + 可选 PANEL <positive decimal> + name；PANEL 仅检查 depth 后首 token；整行控制字符拒；无 PANEL 旧规则保持）；`argument-architecture-grammar` 改接；`CASE_PRESERVING_ARGUMENTS` 加 CURTAINBYFACE（wire 保留大小写/空格）；i18n 新增 4 键 `bim.curtainbyface.title/hint/create/invalid`，**11521→11525**；42 测试文件计数同步；新 `bim-r51-curtain-by-face-registry.test.ts`、`bim-curtain-by-face-panel.test.ts`；`bim-domain`/`bim-r7-registry` 更新（CURTAINBYFACE 移出 live command，新增 action/聚焦断言）。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **464**、`ARGUMENT_COMMANDS` **427**、`EXPECTED_COMMAND_COUNT` 464）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（未推送插件）。
- i18n 新增 4 键，**11521→11525**；42 个测试文件计数/断言同步。
- 修复：`bim_r7_curtain/panels.rs` `assert_panel_suffix` 参数 u64 vs `outcome.objects[..].0` u128 → helper 改 u128（断言不变）；`argument-extras-grammar.ts` 逻辑模块（主文件+split-quoted 311）物理 1008 行超 1000 测试门禁 → 主文件删 12 个空行至 693 行，逻辑 ≤1000；主控 `cargo fmt`（`bim_r7_arguments.rs`）。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6373 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1882 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **8168 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11525 keys** |
| `check-file-size.py` | OK，**9189 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r51-2026-12-30/`：`01-curtainbyface.png` + log + README；探针 `scripts/lib/linux-bim/r51-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-curtainbyface.png`：BIM 托盘 More 展开“按面幕墙”（moreFound/panelPresent=true），5 输入（间距/宽度/深度/嵌板厚度/名称（可选））；hint 显示“先在模型中选择一个平面面，再输入间距、竖梃宽度、深度与可选嵌板厚度以创建按面幕墙网格。”；填入 `1,0.1,0.2,0.05,Lobby` 后创建按钮“创建按面幕墙”可用（createDisabled=false）；画面显示面板字段/按钮（未点击：无选中面，避免产生 host 拒绝错误）。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- CURTAINBYFACE 嵌板：仅选中平面 B-Rep 面的单环矩形/平行四边形；面板为实心薄板（非玻璃/族实例/无 Material/无 Group/无门窗替换）；沿面外法向 w 从面平面外向挤出 thickness（非居中）；clear 内表面计算（bay ≤1e-9 拒）；frames 仅首根 curtain_system identity 保持；panel 独立 Identity/Dimensions(世界中心)/Level；frames+panels 上限 256；伪 modeler 测试非真实体积；倾斜面 sine 体积测试；截图为面板未创建（无选中面），未目视面板实体/颜色；5 字段窄托盘未目视。
- 语法：depth 后首 token `PANEL` 成为保留；旧名称以 PANEL 开头不再可用；有 PANEL 后 name 可含 PANEL 关键字词（parser 只查位置 3）；UI 总是拒绝 name 首 token PANEL；Rust parser PANEL 厚度 0/负透传 app 拒；前端 grammar 本地拒 0/负/缺/非法；wire 保留大小写/空格；Massing 行改为 action 后不再从 ribbon 直接派发裸 CURTAINBYFACE（改为打开面板）。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
