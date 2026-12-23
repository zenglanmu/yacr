# 概念域 SketchUp 风格 UI 第四十四轮（2026-12-23）

本轮 1 个 worktree lane：Preferences > Shortcuts 真实导入/导出 JSON 文件。主控合并、修复
一处测试扫描（helper 注释中的 “document.” 命中纯度检查）、运行前端测试/构建/门禁，并在
真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图和 WebView 能力探针（anchor download 写入 ~/下载、navigator.clipboard 可用；合成
脚本，非真实用户）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它
平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView 重启；本轮
无 Rust 改动，未运行 Rust 定向测试。

## 1. Shortcuts 导入/导出（shortcuts-io）

- 新 `shortcuts-io.ts`（95 行）纯序列化/解析：导出文档 `{ "version": 1, "shortcuts":
  { "LINE": "x" } }`，2 空格缩进 + 末尾换行，command 键排序，只写 string 覆盖（null/
  默认/无覆盖不导出，键经 canonicalize）；固定文件名 `yacr-shortcuts.json`、version 1、
  上限 65536 字符。
- `shortcut-overrides.ts` 397→470 行：新增 `validateShortcutOverrides(raw)`（严格校验，
  返回首个错误）与 `replaceShortcutOverrides(input)`（全量校验通过后经现有 changed/
  commit/save/notify 一次提交；非法输入不改快照/存储/不通知；等值表 no-op）；现有 API/
  存储 key `yacr.concept.shortcuts`/version 1 语义不变。
- `ConceptShortcutsPage.tsx` 324→449 行：真实 Export（Blob + URL.createObjectURL + 临时
  `<a download="yacr-shortcuts.json">` + click + remove + setTimeout 后 revoke）与
  Import（隐藏 `<input type="file" accept=".json,application/json">` + fileInputRef.click()
  + File.text()）。Import 解析→校验→replaceShortcutOverrides；失败显示局部
  role="alert"（data-shortcut-io-error），不关闭 Preferences、不改捕获状态；处理入口即
  清空 input.value，可重复选同一文件；busy/capturing 时隐藏 input 与两按钮禁用，处理器
  内再守卫；错误映射新 i18n；搜索/方向键/捕获/清除/Reset/aria 保持；新增 state 2
  （ioError/busy）+ ref 1（fileInputRef），总 useState 6/useRef 2。
- `ConceptPreferencesDialog.tsx`：移除 footer 里 shortcuts 专用的 2 个 disabled
  Import/Export 占位按钮（否则与页内真实按钮重复）；无其它改动。CSS 新增
  `.concept-preferences__shortcut-io` 与隐藏 `.concept-preferences__shortcut-file`；
  i18n `shortcuts.import/export` 文案改 Import…/Export…（导入…/导出…）并新增
  import_file/import_invalid/import_version/import_unknown_function/import_invalid_key/
  import_conflict/import_too_large 中英（共 10539）。
- 语义：导入=**替换全部 overrides**（非 merge；空 shortcuts 清空自定义）；version 存在
  时必须 1（缺失允许）；根/条目未知字段、非对象 shortcuts、非 string/null 值、未知
  命令、非法 key、同 key 重复、与其它命令默认 key 冲突均整文件拒绝；null 仅允许用于
  有默认键的命令（清默认），命令自绑默认键按现有语义视作无覆盖被丢弃；command 归一化
  （line→LINE），同一命令两种拼写照 conflict。导出排除 null：已清除默认不会写进文件，
  重新导入恢复默认；手写文件仍可用 null；冲突规则复用 setShortcut/默认表语义；无新
  Rust/IPC/命令/网络/依赖/存储 key，组件不直接写 localStorage。
- 测试：新增 413 行 `concept-shortcuts-io.test.ts`（序列化确定/只覆盖非 null/排序、
  parse 合法/未知命令/非对象/未知版本/非法 key/重复 key/过大/空、apply 原子失败不改
  store、成功替换/清空/订阅通知/持久化 version1/key 不变、Export Blob-anchor-revoke
  源码、Import input change/File.text/清 value/同文件重选/错误 role/捕获 busy、无新
  IPC/命令/依赖/组件直接 localStorage、旧行为不回归、CSS/i18n 无品牌）；更新
  `concept-shortcuts-edit`（dialog 无占位）、`concept-shortcuts-arrows`（state 4→6、
  ref 1→2、页行数阈值 400→520）、`concept-preferences-split`（dialog import/export
  断言改为 doesNotMatch）。**主控修复**：首跑失败 1 项——纯度测试扫描 helper 原文
  禁止 `'document.'`，命中注释中 “export document.”；已先剥离块/行注释再扫描（保留
  合法注释，不放宽代码检查），复跑 4718/0。**边界**：真实文件选择/File.text 错误路径/
  revoke 时机未在真实浏览器验证（仅源码/纯函数+anchor download 探针）；导入不做文档级
  事务外回滚（存储写失败仍按现有语义内存生效、persisted:false）；导出文件名固定不带
  日期/品牌。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（helper 注释 document. 纯度扫描）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4718 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-DbKSNHGN.css 707,238 B；index-CT6kPz5P.js 4,372,840 B）

python3 scripts/check-i18n.py       PASS: 10539 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6572 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并后新增/更新测试：`concept-shortcuts-io.test.ts`、`concept-shortcuts-edit.test.ts`、
`concept-shortcuts-arrows.test.ts`、`concept-preferences-split.test.ts`；主控另提交测试
修正 `test: strip helper comments in shortcuts io purity scan`。

## 3. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Preferences 的“快捷键”页；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 合成整窗截图并人工查看（不提交）：

- **Preferences > 快捷键**：搜索框、命令列表（选择/颜色桶/删除/直线/… 带默认键）、右侧
  添加快捷键、已分配区（空）、全部重置（禁用，无自定义）、新增“导入…”“导出…”真实
  按钮；底部确定/取消正常，页面布局未溢出。footer 不再有重复的禁用双子按钮。
- 实际导入文件选择/导出文件保存与错误路径未做真实 DOM 用户点击验收（anchor download
  已由独立合成探针确认会写入 ~/下载；本页按钮由 Node 测试/源码断言覆盖），仍 NOT
  VERIFIED；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启/文件选择器交互验收；导入为全量
替换（非 merge）、导出排除 null（清默认不往返保留）、严格格式/冲突校验、空 shortcuts
清空；存储写失败仍按现有持久化语义（内存生效、persisted 标记）不额外回滚；未做真实
文件选择/导出保存人工验收；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
