# 概念域 SketchUp 风格 UI 第七十七轮（2026-12-24）

本轮 2 个并发 worktree lane，新增真实全栈设置：把已存在的 root `refPathType`
（`full`/`relative`/`none`）接入 `cad_set_setting`/`cad_settings` 快照，并在
Preferences > Files 提供真实下拉。主控合并、修复 refpath 测试的 async 语法、运行前端
测试/构建/门禁、Rust 定向测试与 cargo build，并在真实 Linux 宿主截图审阅 Files 页。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo test -p cad-host --lib xref_path_type_preference`
（6 passed）、`cargo test -p cad-host --lib profiles`（10 passed）、
`cargo test -p cad-ui-core --lib ref_path_type`（2 passed）、`cargo build -p app-linux
--bin yacr --features tauri/custom-protocol --locked`（目标目录清空后冷构建 12m22s，EXIT 0），
以及真实 Linux Wayland + P620 的 1920×1011 合成整窗截图人工审阅（截图不入库）。没有参考
截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/
Android/Web **NOT VERIFIED**；无真实 WebView 重启；无真实 DOM 点击验收。

## 1. Rust host：refPathType 设置通道（refpath-rust）

- 既有 root preference `refPathType`（`crates/cad-host/src/settings_root.rs` 的
  `ref_path_type`/`ROOT_PREFERENCE_KEYS`、`HostCore::ref_path_type()`，并已投影到
  `cad_status.uiConfig.refPathType`）原不在 `cad_set_setting` 表/SettingsSnapshot。
- `settings/settings_unknown_key.rs`：`CadSettingKey` 新增 `RefPathType`（追加末尾；
  `ALL` 60→61；key/parse `"refPathType"`）；validate 仅接受 Text 且
  `cad_db::XrefPathType::parse(token).is_some()`（trim+ASCII 大小写不敏感，落盘规范化为
  canonical token）；非法 token/Bool/Number/Real/TextList 返回 `SETTINGS_INVALID_VALUE`。
- `settings/cad_setting_value.rs`：`CadSettingKey::RefPathType =>
  self.apply_ref_path_type(&value)`。`settings_root.rs` 实现 `apply_ref_path_type`：
  parse→`root_preferences.ref_path_type=Some(...)`→`persist_preference()`，失败恢复旧值并
  返回 `settings.not_persisted`；持久化为既有 `refPathType` leaf，默认 `relative`，
  `clear_user_preference` 回默认。
- `settings_snapshot.rs`：`HostSettings` 新增 `pub ref_path_type: String`，`settings()` 从
  `root_preferences.ref_path_type().as_str()` 投影（默认 relative）。`cad-ui-core`
  `CadSettings` 新增 `ref_path_type: String`（serde camelCase `refPathType`，
  `#[serde(default="default_ref_path_type")]` 缺省 `relative`，旧 host 快照可解码）；
  `From<HostSettings>` 同步。
- `profiles.rs`：`RefPathType` 加入 `PROFILE_EXCLUDED_SETTING_KEYS`（16→17；路径类默认
  设置不捕获/不应用），保持 whitelist+excluded == ALL；未改其它 profile 行为。
- 测试：`xref_path_type_preference.rs` 扩展（key 表/parse/validate、默认 relative、三
  token apply/persist/readback、大小写空白规范化、reload、clear、非法拒绝不写盘、持久化
  失败回滚）；新增 `cad-ui-core/src/session/tests/tests_settings/ref_path_type.rs`（默认/
  wire/parse_setting_request/apply_setting 后 settings/status uiConfig/非法拒绝/startup/
  旧 host 缺字段默认）；15 个 cad-host 设置/profile key 计数断言 60→61；更新
  `apps/app-linux/src/host/settings_tests.rs`、`crates/cad-desktop-shell/tests/
  setting_commands.rs` 的 CadSettings 字面量/wire 期望（字段 55→56，`refPathType`）。
- **主控验证**：`cargo test -p cad-host --lib xref_path_type_preference --locked` 6
  passed；`cargo test -p cad-host --lib profiles --locked` 10 passed；
  `cargo test -p cad-ui-core --lib ref_path_type --locked` 2 passed；
  `cargo test -p cad-host --lib settings_unknown_key --locked` 0 tests（no filter match）；
  `cargo build` 先因 /home 100% 磁盘满导致 ld Bus error，清理 target 后冷构建 12m22s
  EXIT 0。

## 2. Preferences > Files 的 Reference path type（refpath-prefs）

- 新设置词汇：`REF_PATH_TYPE_SETTING='refPathType'`、`ConceptRefPathType`
  （full|relative|none）、`isRefPathType`、`REF_PATH_TYPE_CHOICES`、
  `withConceptPreferencesRefPathType`，扩展 settings/draft/staged/write union；
  `conceptPreferencesSettingsFrom` 严格读 snapshot `refPathType`（仅三 token，缺失/非法
  →null，不猜 relative）；`conceptPreferencesDraftFrom` 原样 seed；`conceptPreferencesWrites`
  仅 baseline/draft 均非 null 且不同写 `{field/key:'refPathType', value}`；
  `conceptPreferenceWriteVisible` 精确字符串比较；Reset Workspace 保留；沿用既有唯一
  writeSetting/settle/失败保留/取消丢弃。
- `ConceptPreferencesFilesPage.tsx` 在文件位置分组后新增真实 select：label htmlFor/
  aria-label/value/disabled；缺失 neutral unavailable option/title；help 文案；保留
  support paths/fonts/locations 原顺序与行为。`ConceptPreferencesPageContent`/hook/controls
  新增 refPathType/onRefPathType；EMPTY_SETTINGS 字段同步；i18n 两文件各 +5
  （reference_path_type/ref_path_help/ref_path_full/relative/none），总 10562。
- 测试：新增 `concept-preferences-refpath.test.ts`（严格 snapshot/token 列表/dirty/
  写 key/回读精确比较/waiting-ok-stale-failed/失败取消 Reset/UI 控件与旧 Files 设置
  键盘回归/无新 IPC 存储/i18n 品牌 CJK）；更新 Files/split/draft-split/pages-split/copy/
  settings/dialog/background/workspace 的对象字面量与源码断言（未删/放宽断言）。
  **主控测试修复**：首跑 refpath 测试文件在同步 test 回调中使用 `await writeSetting`
  → SyntaxError；给该测试加 async；未改断言，复跑 5059/0。

## 3. 真实 Linux 宿主截图

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620）打开
四线夹具、切 concept、Window→首选项、点击侧栏“文件”并滚动内容到底部，产出 1920×1011
合成整窗截图（不提交）：
- Preferences > 文件页底部显示“引用路径类型”分组（label 与 help“保存引用时按所选类型
  记录路径。”），select 当前值 **“相对路径”**；上方“文件位置”列表（模型/组件/材质/样式/
  纹理图像/水印图像/导出/分类/模板）正常，确定/取消正常，布局未溢出。
- 这是合成 DOM 事件/截图；真实鼠标/键盘、select 切换/OK 写入/回读/重启未人工验收，仍
  NOT VERIFIED；未对细像素做参考 diff。

## 4. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（refpath 测试同步回调 await SyntaxError）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 5059 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  EXIT 0

python3 scripts/check-i18n.py       PASS: 10562 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6695 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS

cargo test -p cad-host --lib xref_path_type_preference --locked   PASS 6 passed
cargo test -p cad-host --lib profiles --locked                    PASS 10 passed
cargo test -p cad-ui-core --lib ref_path_type --locked            PASS 2 passed
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
  （/home 磁盘满后清 target 冷构建 12m22s）
```

新增/更新测试：`concept-preferences-refpath.test.ts`、`settings_unknown_key`/profiles/
xref_path_type_preference（Rust）、`tests_settings/ref_path_type.rs`、app-linux/
desktop-shell 设置字面量测试及上述 Preferences 源码扫描测试。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；refPathType validate 采用
XrefPathType::parse 的 trim/ASCII 大小写不敏感（落盘 canonical），profiles 中该 key
归类为 excluded（路径类）；旧宿主无 snapshot 字段时前端 null→禁用不写、CadSettings
serde default relative 供旧 host JSON；未做真实 DOM 点击/写入验收；本轮有 Rust 改动，
仅运行上述定向测试与 cargo build，未运行全量 Rust/clippy/wasm 门禁。
