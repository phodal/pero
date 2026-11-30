# Pero Research Workspace

Native Shell 工作台支持离线导入和阅读本地 PDF。连接已有 Go 控制面后，可以打开获准项目、Paper 的固定 PDF 修订，以及 Worker Run 和它发布的产物。参见 [#255](https://github.com/phodal/pero/issues/255) 和 [架构决策](../docs/adr/0048-native-shell-research-workspace.md)。

## 开发

安装 [Native Shell v0.7.2](https://github.com/longbridge/nsh/releases/tag/v0.7.2)，再从仓库根目录运行：

```sh
npm ci
npm ci --prefix apps/scientific-viewer
node shell/reader/prepare.mjs
nsh check shell
nsh run shell --target macos
```

`prepare.mjs` 使用 Scientific Viewer 锁定的 PDF.js 生成隔离阅读器。更新 PDF.js 依赖后，重新生成阅读器。GPUI 开发宿主使用 `nsh run shell --target gpui`。iPad 模拟器使用 `nsh run shell --target ios --device <UDID>`，或通过 `nsh package shell --target ios-simulator -o <output>` 构建可安装的模拟器 App。

## 在 Pero Desktop 中打开

在启用 `native-shell` 的 macOS 版 Pero 打开「论文」，从论文库顶部的「…」菜单选择「打开研究工作台」。正式打包运行
`npm run package:macos-native`，生成 `target/native-package/Pero-macos-arm64.dmg`。
该入口固定 Native Shell v0.7.2、校验下载并将工作台编译进桌面二进制。
从 DMG 将 Pero 和 Pero Computer Use 一起复制到 Applications。公开分发需要单独完成 Developer ID 签名和公证。
在准备好 [Pero Native 开发依赖](../desktop/README.md) 后，运行：

```sh
node shell/reader/prepare.mjs
nsh build shell --release -o shell/.nsh/out
node scripts/cargo.mjs +nightly-2026-10-28 build --locked -p pero-ui --features native-shell --bin pero-native
target/debug/pero-native
```

可选的 `native-shell` Cargo feature 将 JS 源码和声明的 capabilities 编译进桌面程序。
`AppView` 在当前窗口运行该工作台。关闭后回到原来的桌面会话。再次打开时可直接访问本地 Papers，进入共享工作区时重新连接。

## iPhone、iPad 与 App Store

iPhone 和紧凑的 iPad 窗口通过顶部项目菜单切换项目，通过底部系统标签栏切换
Overview、Paper 和 Runs。宽 iPad 窗口在侧栏提供这两组导航。Paper 打开后正文占用
阅读区，翻页控件在底部。Paper ID 和修订 SHA-256 可从「Source details」查看，
Run ID 和产物 SHA-256 可从「Run details」查看。PDF 的可访问文本取决于原文件
是否带文字。

用与 `nsh.json` 中 Bundle ID 匹配的 App Store 发行描述文件构建：

```sh
node shell/reader/prepare.mjs
mkdir -p target/ios
rsvg-convert --width 1024 --height 1024 --output target/ios/Pero.png resources/app-icon.svg
nsh package shell --target ios --icon target/ios/Pero.png \
  --sign "$PERO_IOS_DISTRIBUTION_IDENTITY" --profile "$PERO_IOS_APP_STORE_PROFILE" \
  -o target/ios
```

省略 `--sign` 和 `--profile` 可生成供检查的未签名设备包。提审前：

- 以 Apple 当期要求核对包内可执行文件的 SDK（`xcrun vtool -show-build`）和
  `PrivacyInfo.xcprivacy`。用签名包实测 iPhone、iPad，并在 App Store Connect 验证 IPA。
- 在 App Store Connect 填写公开的隐私政策 URL、支持 URL、隐私披露、年龄分级和出口合规。
  [隐私政策](../docs/privacy/research-workspace.md) 的应用内链接使用默认分支，发布该页面后
  验证未登录也能打开。隐私披露应涵盖实际服务部署及其数据留存。
- 在 App Review Notes 提供可用的 HTTPS 服务地址、受限测试令牌、Paper ID 和修订
  SHA-256，并安排测试项目、可执行的示例 Run 和可读产物。审核全程保持服务和测试令牌可用。

参见 [Apple 审核指南](https://developer.apple.com/app-store/review/guidelines/) 和
[Apple 提交要求](https://developer.apple.com/news/upcoming-requirements/)。

## 本地 Papers

打开工作台直接进入本地书库。点「Import PDF」，在系统文件选择器选择不超过
32 MiB 的 PDF。iPhone 和 iPad 可以选「我的 iPhone／iPad」或 Files 提供的
iCloud Drive 等位置。云端文件需要先下载。导入后，工作台保留本地副本，
可以退出后离线重开。来源详情中可以查看原文 SHA-256。

## 共享工作区

1. 点「Shared workspace」。在已经运行的 Pero 控制面上准备一个获准访问共享项目的 client token，并为提交执行登记项目 Worker。输入服务 origin 和该令牌，选择共享项目。桌面开发可用 `http://127.0.0.1:<port>`，设备连接使用设备信任的 HTTPS。
2. 在 Paper 中输入已导入的 `paperId` 和 64 位修订 SHA-256。两项取自现有导入回执。阅读器校验原文后打开，并提供逐页浏览。
3. 在 Runs 中选 Worker，填写任务目标、验收条件和执行配置。提交成功后可在项目概览或 Runs 重新打开这条 Run。通过刷新查看最新状态、产物清单与 SHA-256。64 KiB 以内的纯文本、Markdown、JSON、CSV、TSV 和日志支持只读预览。
4. 若派发回执丢失，在同一草稿上重试会沿用请求 ID。若已经关闭连接或应用，先从项目重开已有 Run 核对提交结果。

## 发布 Web 构建

```sh
nsh package shell --target web -o <output>
```

将生成目录与 Go 控制面的 `/api/client/v1/*` 路由挂在同一 HTTPS origin。预览需要 WebAssembly 和 NSH 使用的沙箱 iframe。若入口统一设置 CSP，允许 NSH 的 WebAssembly 和阅读器自身脚本。Go 控制面当前使用同源 API，无需为独立站点开放 CORS。

例如在已有 HTTPS 反向代理中，使用以下 Caddy 路由。将 `root` 指向生成的站点目录。

```caddyfile
handle /api/client/v1/* {
    reverse_proxy 127.0.0.1:8787
}
handle {
    root * "/path/to/Pero Research Workspace"
    file_server
}
```

运行证据见 [Native Shell 验证记录](../docs/fitness/native-shell.md)。
