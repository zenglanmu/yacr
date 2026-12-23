# iOS 宿主（`apps/app-ios`）

> **状态（2026-12-15）**：`apps/app-ios` 是**真实实现的原生 `native-below` Tauri 2 iOS 宿主**。
> 共享 React chrome 跑在 iOS WKWebView 里，**原生 Rust `CadSession` 持有 `cad-db`**，
> `cad-render-wgpu` 用 **Metal** 呈现在 WebView **之下**的原生 `UIView` 上；wasm
> `dom-canvas` 会话不实例化，UI bundle 不携带 `canvas/` wasm。
>
> **验收上限 = 编译与打包流水线**：`.github/workflows/ios.yml` 在 GitHub `macos-latest`
> 上用 Tauri CLI 2.12.3 的**禁用签名**模式 `tauri ios build --no-sign`（内部调用
> `xcodebuild archive` 并传 `CODE_SIGNING_REQUIRED=NO CODE_SIGNING_ALLOWED=NO
> CODE_SIGN_IDENTITY="" CODE_SIGN_ENTITLEMENTS=""`）产出未签名 `.ipa`（`ios-ui` 在 ubuntu
> 构建共享 chrome + 字体包，`ios-unsigned` 在 macOS 生成 Xcode 工程并打包）。**真实设备运行、
> Metal present、文档选择器、Files 落盘、透明合成、旋转/DPI、像素/性能全部 NOT VERIFIED**；
> 未签名 IPA 不能直接装到未越狱设备，需要用户用自己的开发证书/侧载工具重签。

## 载体契约

- **唯一 CAD 权威 = 原生 `CadSession`**：`cad_ui_core::session::CadSession` 在 Tauri 事件循环
  线程创建，持有 `cad-db`、命令/事务与显示表示；`cad-render-wgpu` 通过
  `SurfaceProbePresenter::new_from_raw_handles` 接收
  `RawDisplayHandle::UiKit` + `RawWindowHandle::UiKit(UiKitWindowHandle)`，Metal 呈现到
  CAD 子 `UIView`。宿主上报 `hostProfile.surfaceMode: "native-below"`、
  `documentOwner: "native"`（与 Android 同一模型）。
- **wasm 会话不运行、也不打包**：`apps/desktop-ui` 以 `YACR_RUNTIME=ios` 构建（`Runtime`
  仍是 `unknown -> native-below` 的 Tauri 客户端；与 `android` 同语义），
  `scripts/build-ios-ui.sh` 在构建前删除 `apps/desktop-ui/public/canvas/` 并断言
  `apps/app-ios/dist` 没有 `canvas/`。
- **命令集共享**：`cad_desktop_shell::vendor::register_commands_with_vendor()`；没有 iOS
  专属命令表。宿主配置插件管理器（`FsPluginStore` 在应用沙盒 `Application Support/yacr/plugins`，
  `supported = true`），vendor pass 在持久策略选择解码器时启用。
- **组合方向（DOM on top）**：Tauri 从 `tauri.conf.json` 的 `app.windows` 创建唯一
  `main` 窗口/WKWebView（`transparent: true`，wry 设置 `drawsBackground = NO`）；宿主在
  `with_webview` 回调拿到 WKWebView / UIViewController 指针后，在主线程 tick 里创建只显示的
  子 `UIView` 并用 `insertSubview:belowSubview:` 插在 WKWebView **之下**；每 tick
  `ensure_order()` 幂等复查。CAD 子视图不接管 responder/手势；输入唯一漏斗仍是
  `.native-input` → `probe_input` IPC。
- **几何**：CAD 子视图 frame 取已接受的 React CAD rect（UIKit 点坐标，左上原点 y 向下）；
  表面像素尺寸取 `cad_ui_core::layout::physical_content_size`，与 render session 同一公式；
  `resize_to` 在同一 tick 重配 swapchain。容器边界仍由 Tauri window `inner_size/scale_factor`
  给出（`tao` iOS 的 `inner_size` 基于安全区）。
- **事件循环**：`MainEventsCleared` 驱动 `host::tick`；`redraw::RedrawPump` 只唤醒 loop；
  `ExitRequested`/`Exit` 先 `on_process_exit` + 关闭表面再请求停止。
- **Surface 生命周期**：`AwaitingMap → Ready → Suspended/Closing/Failed`；`try_init_gpu`
  在非主线程显式拒绝（`raw-window-metal` 会 panic）；drop 顺序是先释放 presenter/解绑
  render session，再移除子视图。

## 文件、配置与字体

- **打开（`OPEN`）**：`UIDocumentPickerViewController`（`initWithDocumentTypes:inMode:`
  `UIDocumentPickerModeImport`，`public.data` + `public.item`）；在主线程通过
  `AppHandle::run_on_main_thread` 呈现，worker 线程在有界通道（600 s）上等待 delegate 回调。
  导入模式给本地副本路径，直接读取字节后走共享 `.ymodel` 档案 / importer 漏斗。
  取消 = `Cancelled`；无 root view controller、present 失败、超时 = 显式 `Failed`。
  **真机选择器交互 NOT VERIFIED**。
- **保存（`SAVE` / `EXPORT` / `PLOT`）**：暂未接模态保存选择器；`begin_save` 选择应用沙盒
  `Documents/<default_name>`（`safe_save_name` 拒绝空名、`.`/`..`、路径分隔符），
  `write_atomic` 走同一 POSIX 原子替换（临时文件 → `sync_all` → 旧字节 `.bak` → `rename`）。
  应用沙盒的 `Documents` 通过 `src-tauri/Info.ios.plist` 的 `UIFileSharingEnabled` +
  `LSSupportsOpeningDocumentsInPlace` 暴露到 Files app / Finder 文件共享；用户可把文件放进去
  再在应用内打开/另存取出。**Files app 交互、真机落盘 NOT VERIFIED**。
- **配置/偏好**：`NSHomeDirectory()/Library/Application Support/yacr/{config.json,preference.json}`
  （`platform::home_dir` 在 iOS 用 `NSHomeDirectory()`，其它 target 用 `$HOME`，测试在 Linux 跑）；
  `HOME` 不可解析时为显式非持久（不发明路径）。
- **恢复快照**：`<config>/recovery/<key>.ymodel` + `.json`，同一原子替换（ADR-0037 D12）；
  `CadSession::set_persistence` 在会话创建时安装。
- **`.ymodel` 归档**：`ymodel_archive::ZipArchive`（`cad-store-zip`）在 tick 里安装
  `set_document_archive`；不安装时逻辑上会以 `unsupported-runtime: ymodel` 拒绝。网格布尔/修复
  注入 `ManifoldMeshModeler`（ADR-0061）。
- **字体包**：`scripts/build-ios-ui.sh` 用共享 `scripts/lib/font-package.sh` 把字体包
  stage 到 `apps/app-ios/font-assets`；`tauri.conf.json` 的
  `bundle.resources: {"../font-assets": "font-assets"}` 让 `tauri ios init` 复制进 Xcode
  `assets` 资源目录；`platform::bundled_font_dir` 在 app bundle 候选路径里寻找
  `fonts.json`，找到则作为 `HostOptions.fonts_dir`，找不到保持 `None`（不猜路径）。
- **插件**：Options → Plugins 的五个 `cad_plugin_*` 由共享 `cad-desktop-shell` 命令提供，
  存储位于 `Application Support/yacr/plugins`；`configure_startup(..., true)` 启用
  `native-below` 插件管理器与 vendor pass。
- **版本/发布页**：`cad_open_release_page` 用 `UIApplication.openURL:` 打开共享固定 URL；
  非主线程时 `run_on_main_thread` + 2 s 有界等待，失败映射为 `update.open_url_failed`。

## 目录与构建

```
apps/app-ios/
  package.json                 @tauri-apps/cli 2.12.3（devDep）+ ios:* 脚本
  package-lock.json
  src-tauri/
    Cargo.toml                 name "app-ios", [lib] app_ios, staticlib/cdylib/rlib
    build.rs                   仅在 target_os=ios 时 tauri_build::build()
    tauri.conf.json            frontendDist "../dist"; beforeBuildCommand = build-ios-ui.sh
    Info.ios.plist             UIFileSharingEnabled / LSSupportsOpeningDocumentsInPlace
    capabilities/default.json  main 窗口的 cad_event listen/unlisten
    icons/icon.png             共享仓库图标
    src/lib.rs                 native-below 模块清单；非 iOS target 显式 NOT IMPLEMENTED
    src/entry.rs               #[tauri::mobile_entry_point] run；事件循环
    src/host/                  init / tick* / popup / recent / host_read / release / fonts / layers
    src/ios_surface*           UIKit 子 UIView + UiKitWindowHandle + Metal presenter 生命周期
    src/platform*              PlatformFiles（UIDocumentPicker 打开 + Documents 保存）、
                               ConfigStore、ReactSurface、bundled_font_dir、原子写
    src/ymodel_archive.rs      .ymodel 档案适配器（cad-store-zip）
    src/recovery_store*        Application Support/yacr/recovery
    src/main_thread.rs         cad-desktop-shell 主线程调度适配器
    src/redraw.rs              RedrawPump
  dist/                        生成：YACR_RUNTIME=ios chrome（无 canvas/）
  font-assets/                 生成：字体包（Tauri bundle.resources 源）
```

引擎工程由 `tauri ios init --ci` 生成到 `src-tauri/gen/apple`（**不提交**，CI 生成；忽略
`gen/`），因此需要 `xcodegen` + CocoaPods。`tauri.conf.json` **不设** `beforeBuildCommand`：
`scripts/build-ios.sh` 在 `dist`/`font-assets` 缺失时先显式调用 `scripts/build-ios-ui.sh`，然后
用 `tauri ios build --no-sign --ci --target aarch64`。之所以不能绕过 Tauri CLI 直接跑
`xcodebuild`：tauri-cli 2.12.x 的生成工程 "Build Rust Code" 阶段会向正在运行的
`tauri ios build` 的本地 options server（`gen/apple/.tauri/cli-options-server.json`，带 token）
读取 CLI options；直接 `xcodebuild` 会因该 server 未运行为显式失败。`--no-sign` 是该版本的
官方禁用签名模式（`cargo-mobile2` 的 `skip_codesign()` 传上面的 `CODE_SIGNING_*`，
`tauri-cli` 再把归档 `.app` 打成 `Payload/<App>.app` 的 `.ipa`）。

### 本地 / CI 构建（未签名 IPA）

```bash
# 前置（macOS）：Xcode + xcodegen + cocoapods + rustup target add aarch64-apple-ios
bash scripts/build-ios-ui.sh           # 共享 chrome（YACR_RUNTIME=ios）+ 字体包
bash scripts/build-ios.sh --release    # tauri ios init --ci + tauri ios build --no-sign --ci
# 产物：target/ios/Yacr-<version>-ios-release-unsigned.ipa（+ .sha256）
```

CI 入口 `.github/workflows/ios.yml`（仅手动 `workflow_dispatch`，不随 push 自动运行）：

- `ios-ui`（ubuntu-latest）：`npm ci` in `apps/desktop-ui` → `scripts/build-ios-ui.sh`
  （`WITH_FONTS=1`）→ 上传 `ios-ui-dist`（`apps/app-ios/dist` + `font-assets`）。
- `ios-unsigned`（macos-latest）：下载 UI artifact → `npm ci` in `apps/app-ios` →
  `brew install xcodegen cocoapods` → `bash scripts/build-ios.sh --release` → 上传
  `yacr-ios-release-unsigned`（`target/ios/*.ipa` + `.sha256`）。

`tauri ios build --no-sign` 会跑禁用签名的 `xcodebuild archive`（`CODE_SIGNING_REQUIRED=NO
CODE_SIGNING_ALLOWED=NO CODE_SIGN_IDENTITY="" CODE_SIGN_ENTITLEMENTS=""`）并产出
`Payload/Yacr.app` 的 `.ipa`；脚本再解包校验 `.ipa` 里 `Payload/*.app/Info.plist` 与可执行
文件存在、且没有任何 `_CodeSignature`/`embedded.mobileprovision` 条目，然后复制到
`target/ios/Yacr-<version>-ios-<profile>-unsigned.ipa` 并生成 `.sha256`。
**流水线不读任何 secret/签名材料，不公证、不上传商店；产物是未签名（未加密）IPA，需自行
重签/侧载后才能装到真实设备。**

## 静态契约与测试

- `python3 scripts/test-ios-host.py`：workflow、脚本、manifest/conf/source/UI runtime 的
  静态断言 + 变异自测（`core-quality` 运行）。
- Linux 开发机可运行平台无关契约：`cargo test -p app-ios --locked`（35 passed：
  `PlatformFiles` 单飞/取消/失败、原子写/`.bak`、`.ymodel` 往返、recovery、i18n 标签、
  非 iOS 显式拒绝等）。
- 本机**交叉类型检查**（无 Apple SDK，仅替代 `objc2-exception-helper` 的 C 步骤 + fake
  `xcrun`/`xcrun` SDK 路径；`cargo check` 不链接）：
  `cargo check -p app-ios --target aarch64-apple-ios --lib --locked` 与
  `cargo clippy -p app-ios --target aarch64-apple-ios --lib --locked -- -D warnings` 通过；它覆盖
  tauri/objc2/UIKit 调用的 Rust 类型，但**不是** Xcode 构建、链接、签名或运行证据。
- **NOT RUN / NOT VERIFIED**：GitHub Actions `ios-unsigned` 本身未在本机运行（本机无
  macOS/Xcode）；真实设备安装/启动/触摸、WKWebView 透明合成、Metal adapter/present、
  `UIDocumentPicker` 选择器、Files app 文件共享/落盘、配置/恢复快照、字体加载、旋转/安全区/
  DPI、后台恢复、性能/功耗、重签流程全部未验证。
