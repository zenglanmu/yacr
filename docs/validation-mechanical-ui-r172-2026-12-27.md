# 机械设计域 UI / 能力复刻第 172 轮验收（2026-12-27）

本轮 1 条 lane（`sectionhatchangle`，Rust 图纸/会话语法 + 前端面板：`SECTIONVIEW` 可选剖面线角度；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `f584e3803` | **`SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>]` 可选剖面线角度**（lane `sectionhatchangle`，19 文件）：`app_drawing_section.rs`（689 行）：`SectionViewInput` 新增 `hatch_angle_deg: Option<f64>`（全仓构造点同步）；`None`/45°（`==45.0` 特判）走逐字保留旧 45° 分支（默认/ANGLE 45 的 SECTION_ 层坐标/顺序/数量逐位一致，旧断言未改）；通用角 `u=(cosθ,sinθ)`、`n=(−sinθ,cosθ)`，线族 `n·p=offset`（矩形四角投影范围）、步长 `spacing/√2`（旧 45° 实际法向距离）、轴对齐矩形参数裁剪、`HATCH_CAP=40` 守卫同旧；归一化 `rem_euclid(180)`；角度只改剖面线（轮廓 order 6000..6003、`SECTION A-A` 标签、两 viewport、CUTMARK 精确不变）；诊断 `... (rows, hatch <angle> deg) ...`；语法 `drawtitle_argument.rs`（688 行）+ `drawing_arguments.rs` 导出 `parse_sectionview_argument`：4 数值旧形式（payload `None`）/6 token `ANGLE <deg>`（大小写不敏感、任意有限角）→ `Some(deg)`；其它 `drawing.section_argument: SECTIONVIEW takes four finite model coordinates (x1 y1 x2 y2), optionally followed by ANGLE <degrees>; got ...`；host 再校验非有限角度零写入；前端 `section.ts` `sectionViewCommand(x1,y1,x2,y2, angle?)`（空→无 ANGLE；有限→` ANGLE <值>`；非有限→null）；`SectionPanel.tsx` 新增可选角度输入（`drawing.section.angle_invalid` 本地提示，单 `invoke`/role=alert 保持）；i18n +2 键 `drawing.section.angle` / `drawing.section.angle_invalid`（11009→**11011**）；`pending-copy.test.ts` TOTAL_KEYS 11011；无 schema/minor/命令 ID/新诊断码/插件/依赖；测试新 `section_hatch_angle.rs` 444 行 8 项（默认≡45 逐位；ANGL 0/90/30 线族坐标/方向/数量；归一化；只改剖面线；非有限拒绝；一步 undo）+ `cad-ui-core` `section_arguments.rs` 163 行 3 项 + `drawing_section_view.rs` 0° 保存/重开 + 前端 `section-hatch-angle-panel.test.ts` + `drawing-domain.test.ts`/`pending-copy.test.ts` 同步。 |
| `a0a09c530` | 主控修复：新测试 `hatch` 被 `for ... in hatch` 移走后再 `.len()`（E0382 编译错）→ `for &((x1,y1),(x2,y2)) in &hatch`（4 处）；undo 测试修订号断言改为实际语义（section 命令 + undo 各 +1：`Revision(before_cut.0+2)`，非回退）；clippy `manual_range_contains`（4 处改 `.contains`）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r172-sectionhatchangle.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 剖面视图支持指定剖面线角度：`SECTIONVIEW x1 y1 x2 y2` 默认仍 45°，可加 `ANGLE <角度>`（度，任意
  有限值，按 180° 周期归一化，如 −30 等同 150、180 等同 0）；剖面线在该角度下以相同间距铺满剖面
  矩形并裁剪；轮廓、`SECTION A-A` 标签、视口、父视图剖切标记/箭头不受影响；面板新增可选“剖面线
  角度（°）”输入（留空=默认 45°，非法本地提示）；一步撤销。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked      PASS
cargo test -p cad-app --lib section --locked                      PASS 79 passed（修复后）
cargo test -p cad-app --test drawing_section_view --locked        PASS 2 passed
cargo test -p cad-ui-core --lib section --locked                  PASS 7 passed
cargo test -p cad-app --lib --locked                              PASS 5094 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1566 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6583 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11011 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7389 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，但未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 182 → **183**）；`.ymodel` minor 保持 **97**。

边界：45° 特判 `== 45.0`（44.999999999 走通用分支，不保证与 45 逐位相等）；法向步长取旧 45° 实际距离 `spacing/√2`（= max(w,h)/(8√2)）；通用角按法向投影范围生成，条数 ≤40 上限当前实际不可达（保留守卫）；`HATCH_CAP` 截断未构造超限测试；诊断 f64 用 `{}` 打印非整数角；剖面线仍是静态 LINE 图案（空腔/阶梯/局部剖/关联更新未实现不变）；i18n 新键前缀 `drawing.section.*`（与既有 `drawing.section_panel.*` 不同）；TS 面板仅 Node 源扫描/helper 测试无 DOM 渲染验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
