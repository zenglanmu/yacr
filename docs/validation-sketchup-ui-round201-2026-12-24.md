# 概念域 SketchUp 风格 UI 第八十一轮（2026-12-24）

本轮 1 个 worktree lane：Preferences > Files 新增真实导出默认值（plotFormat/DXF/ACIS）；
主控在真实宿主截图发现 DXF/ACIS 在 `cad_settings` 快照不可用（host 快照有字段但
`cad-ui-core::CadSettings` wire 缺字段），补 Rust 投影/测试后复测可用。主控修复两处旧
测试对新增合法 import 过度禁止、运行前端测试/构建/门禁、Rust 定向测试与 cargo build。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo test -p cad-ui-core --lib ref_path_type`（3 passed）、
`cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked`，以及真实
Linux Wayland + P620 的 1920×1011 合成整窗截图人工审阅（截图不入库）。没有参考截图逐像素
diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web
**NOT VERIFIED**；无真实 WebView 重启；无真实 DOM 点击/宿主写入验收。

## 1. Files 导出默认值（export-defaults）

- 新增 `preferences-draft-export-defaults.ts`（157 行）：严格 snapshot 读 `plotFormat`/
  `dxfVersion`/`acisVersion`（闭集来自 Options `PLOT_FORMATS=['svg','pdf']`/
  `DXF_VERSIONS=['2010','2013','2018']`/`ACIS_VERSIONS=['7.0','21.0']`；缺失/非法→null）；
  draft seed/keep/same、3 个 staging helper、only-changed 写计划（顺序 plot→DXF→ACIS；
  baseline/draft 任一 null 不写）。
- `preferences-draft-defaults.ts`：新增 `PLOT_FORMAT_SETTING`/`DXF_VERSION_SETTING`/
  `ACIS_VERSION_SETTING`、`ConceptPlotFormat`/`ConceptDxfVersion`/`ConceptAcisVersion`、
  `isPlotFormat`/`isDxfVersion`/`isAcisVersion`、三个 CHOICES；Settings/Draft/Staged 与
  `ConceptPreferenceWrite` union 纳入三字段。Options 表/helper 语义未改。
- `preferences-draft-settings.ts` 展开新 settings/draft；`preferences-draft-transitions.ts`
  在 refPathType 写之后接 only-changed 写计划；`preferences-settings.ts` 三个严格字符串
  writeVisible case（`typeof value === 'string' && value === write.value`）；
  `preferences-draft.ts`（694 行）adopt/Reset keep/re-export；`useConceptPreferencesDialog`
  EMPTY_SETTINGS/controls；PageContent 转发。
- `ConceptPreferencesFilesPage.tsx` 在引用路径类型组后新增 `concept.preferences.files.
  export_defaults` 组（i18n 两文件仅 +1 组标题 key，总 10563）：三个真实 select id
  `concept-preferences-plot-format`/`-dxf-version`/`-acis-version`，选项来自三个 CHOICES，
  文案 `choice.toUpperCase()`（与 Options 裸 token 一致）；label/help 复用
  `options.field.plotFormat`/`options.help.plotFormat`、`options.setting.dxf_version.
  label/help`、`options.setting.acis_version.label/help`；缺值/非法禁用并显示 neutral
  `concept.preferences.unavailable`，busy 禁用；无新 CSS。
- 测试：新增 `concept-preferences-export-defaults.test.ts`（787 行：三闭集严格 snapshot/
  缺失非法 null/Options 常量与 row/only-changed/写 keys token 字符串/无变化不写/readback
  精确负例（大小写空白类型嵌套 snake_case）/settle waiting-ok-stale-failed/失败保留取消/
  Reset 保留/页面 id-htmlFor-aria-value-disabled-onChange/unavailable/顺序/旧 Files 写序
  回归/复用 i18n/仅 1 新组 key/无新 IPC 存储 CSS/行数/品牌开发词）；更新对话框/settings/
  workspace/draft-split/draft-settings/dialog-hook/refpath 测试字面量与 import 集合（未删/
  放宽语义；settings.test.ts 为守住 1000 行上限压缩若干既有字面量行至 980）。
- **主控测试修复**：首跑 FAIL 2：① `concept-preferences-refpath.test.ts` 禁止 defaults
  出现 `options-tables`，但本轮 defaults 合法导入 Options token 列表，改禁止项
  `/api\/register|plugin/i`（保留纯 helper 边界/无 IPC/存储断言）；②
  `concept-preferences-export-defaults.test.ts` 的 no-side-channel 循环包含
  `preferences-settings.ts`（它必须用 readSettings），改为显式断言 read-back 使用
  `readSettings(invoke)` 且无其它 `invoke(`/`writeSetting`/browser 存储/fetch；未放宽其它
  断言；复跑 5108/0。

## 2. 真实宿主截图暴露并修复快照缺字段（Rust）

- 首次真实 Linux 截图显示新组中“默认打印格式：PDF”可用，但“DXF 版本”“ACIS 载体版本”
  显示“此设置不可用”并禁用。根因：`HostSettings`（cad-host）已有 `dxf_version`/
  `acis_version`，但 `crates/cad-ui-core/src/session/settings.rs` 的 `CadSettings` wire
  结构缺这两个 additive 字段，`cad_settings` 序列化不到 UI；Options 表有 row 不代表实际
  快照有值。主控在 Rust 补全：
  * `CadSettings` 新增 `dxf_version: String`（`#[serde(default="default_dxf_version")]`，
    默认 `"2010"`）与 `acis_version: String`（默认 `"7.0"`），camelCase 序列化为
    `dxfVersion`/`acisVersion`；`From<HostSettings>` 映射 `value.dxf_version`/
    `value.acis_version`；旧 host JSON 缺字段可解码为文档默认。
  * 更新 `crates/cad-desktop-shell/tests/setting_commands.rs` 与 `apps/app-linux/src/
    host/settings_tests.rs` 的 CadSettings 字面量/期望 JSON，wire 字段数 56→58。
  * cad-ui-core 新增契约测试 `session_export_version_settings_report_and_default`（默认
    snapshot/wire，旧 JSON 缺 dxf/acis 默认 2010/7.0）。
- 复跑 `cargo test -p cad-ui-core --lib ref_path_type --locked`：3 passed；
  `cargo test -p app-linux --bin yacr --locked settings`：0 tests（过滤器未命中，仅编译
  通过）；`cargo build` EXIT 0。重新截图确认“DXF 版本 2010”“ACIS 载体版本 7.0”下拉
  可用，并显示 Options help（DXF 2010/2013/2018 说明；ACIS 7.0/21.0 说明）。

## 3. 真实 Linux 宿主截图

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620）打开
四线夹具、首选项→文件并滚动到底部，产出 1920×1011 合成整窗截图（不提交）：
- 修复后：文件位置列表下部（水印图像/导出/分类/模板）、引用路径类型（当前“相对路径”）、
  导出默认值分组：默认打印格式 **PDF**、DXF 版本 **2010**、ACIS 载体版本 **7.0**，
  三者均可用并显示 Options help；help 说明 DXF 2010/2013/2018 与 ACIS 7.0/21.0 语义；
  确定/取消正常，布局未溢出。
- 首次截图暴露的不可用状态已在同一轮修复并复测；未点击确定/未写 host/未重启。合成 DOM
  截图非真实键盘鼠标；真实 select 切换、写入、回读、重启持久化仍 NOT VERIFIED；无参考
  图逐像素 diff。

## 4. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑 FAIL 2（旧测试对合法 options-tables import 与 readSettings 过度禁止）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 5108 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-PiYo4WpQ.css 710,146 B；index-Jo1GC6f7.js 4,451,086 B）

python3 scripts/check-i18n.py       PASS: 10563 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6704 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS

cargo test -p cad-ui-core --lib ref_path_type --locked   PASS 3 passed
  （含新增 session_export_version_settings_report_and_default）
cargo test -p app-linux --bin yacr --locked settings     0 tests（过滤器未命中，编译通过）
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试：`concept-preferences-export-defaults.test.ts`、Rust
`tests_settings/ref_path_type.rs` 新增快照默认/wire 测试、app-linux/desktop-shell 设置
字面量/字段数更新及上述 Preferences 测试修正。**未运行**全量 Rust/clippy/wasm 门禁。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；旧宿主缺 `dxfVersion`/
`acisVersion` 时 Rust `CadSettings` 默认 2010/7.0，但前端严格 snapshot 缺失仍禁用不写；
readback 严格字符串相等；真实 select 切换/OK 写入/回读/重启未做真实 DOM 验收；本轮有
Rust 改动，仅运行上述定向测试与 cargo build，未运行全量 Rust/clippy/wasm 门禁。
