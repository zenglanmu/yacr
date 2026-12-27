# 机械设计域 UI / 能力复刻第 173 轮验收（2026-12-27）

本轮 1 条 lane（`sectionhatchscale`，Rust 图纸/会话语法 + 前端面板：`SECTIONVIEW` 可选剖面线缩放因子；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `073a1f63e` | **`SECTIONVIEW ... [SCALE <factor>]` 可选剖面线缩放因子**（lane `sectionhatchscale`，20 文件）：`app_drawing_section.rs`：`SectionViewInput` 新增 `hatch_scale: Option<f64>`（构造点 7 处同步）；`SECTION_HATCH_SCALE_MAX = 1000.0`（对齐 `VIEW_SCALE_MAX`，解析/宿主/前端/面板同界）；语法 `ANGLE <deg>` 与 `SCALE <factor>` 任意顺序各至多一次（大小写不敏感）；factor 有限 >0 ≤1000；拒绝码/文案 `drawing.section_argument: SECTIONVIEW takes four finite model coordinates (x1 y1 x2 y2), optionally followed by ANGLE <degrees> and/or SCALE <factor>; got ...`；host 再校验非有限/非正/超界零写入；`None`=1.0；旧逐位 45° 分支条件 `angle == 45.0 && scale == 1.0`（SCALE 1/1.0/ANGLE45 SCALE1 与 r172 逐位一致）；通用 `step=(spacing/√2)*scale`；`HATCH_CAP=40` 守卫保留（`ANGLE 0 SCALE 0.1` 截断为 40 条）；诊断 `(rows, hatch <angle> deg, scale <scale>)`；只改剖面线；一步 undo/保存重开；前端 `section.ts` `sectionViewCommand(x1,y1,x2,y2, angle?, scale?)`；`SectionPanel.tsx` 可选缩放输入（`drawing.section.scale_invalid`）；i18n +2 键 `drawing.section.scale` / `drawing.section.scale_invalid`（11011→**11013**）；`pending-copy.test.ts` TOTAL_KEYS 11013；无 schema/minor/命令 ID/新诊断码/插件/依赖；新 `section_hatch_scale.rs` 8 项（None≡SCALE1≡ANGLE45 SCALE1 逐位；SCALE2 默认 45 通用 5 条截距步长 25；ANGLE0 SCALE2 3 条；ANGLE30 SCALE0.5 19 条；只改剖面线；cap 40；非法零写入+上界 1000；一步 undo）+ `cad-ui-core` `section_arguments.rs` 4 项（接受/反序/27 组拒绝/分派）+ `drawing_section_view.rs` scale 保存重开 + 前端 `section-hatch-scale-panel.test.ts` 与 `drawing-domain.test.ts`/`pending-copy.test.ts` 同步。 |
| `73ebcf09e` | 主控修复：`cargo fmt --all`（`app_drawing_section.rs` 守卫换行等）；clippy `manual_is_multiple_of`（`tokens.len() % 2 != 0` → `!tokens.len().is_multiple_of(2)`）；重跑 clippy 10 crate 通过、`section` 测试通过。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r173-sectionhatchscale.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 剖面视图可同时指定剖面线角度与缩放：`SECTIONVIEW x1 y1 x2 y2 [ANGLE <角度>] [SCALE <缩放>]`
  （两选项任意顺序，可只给其一；缩放必须 >0 且 ≤1000，默认 1；省略/1.0 与既有 45° 线逐位一致）；
  缩小缩放值让剖面线更密（受 40 条上限保护）、放大更疏；只改剖面线，其余不变；面板新增可选
  “剖面线缩放”输入（留空=默认 1.0，非法本地提示）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked      PASS
cargo test -p cad-app --lib section --locked                      PASS 87 passed（修复后）
cargo test -p cad-ui-core --lib section --locked                  PASS 8 passed
cargo test -p cad-app --test drawing_section_view --locked        PASS 3 passed
cargo test -p cad-app --lib --locked                              PASS 5102 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1567 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6587 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11013 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7391 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，但未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 183 → **184**）；`.ymodel` minor 保持 **97**。

边界：45° 逐位旧分支仅在 `scale == 1.0` 且 `angle == 45.0` 时生效（44.999999999 或 scale≠1 走通用分支）；缩放上限 1000（对齐 `VIEW_SCALE_MAX`）；`HATCH_CAP=40` 截断现在可由小缩放触发（`ANGLE 0 SCALE 0.1` 夹具截断为 40 条，超过部分静默截断——既有语义）；诊断 f64 用 `{}` 打印非整数角/缩放；剖面线仍静态 LINE 图案（空腔/阶梯/局部剖/关联更新未实现不变）；i18n 新键前缀 `drawing.section.*`；TS 面板仅 Node 源扫描/helper 测试无 DOM 渲染验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
