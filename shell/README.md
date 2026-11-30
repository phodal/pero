# Pero Research Workspace

Native Shell 工作台的首个可运行版本。使用项目客户端令牌连接已有 Go 控制面，打开获准项目、Paper 的固定 PDF 修订，以及 Worker Run 和它发布的产物。参见 [#255](https://github.com/phodal/pero/issues/255) 和 [架构决策](../docs/adr/0048-native-shell-research-workspace.md)。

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

macOS 开发构建通过侧栏底部的「研究工作台」进入。在准备好 [Pero Native 开发依赖](../desktop/README.md) 后，运行：

```sh
node shell/reader/prepare.mjs
nsh build shell --release -o shell/.nsh/out
node scripts/cargo.mjs +nightly-2026-10-28 build --locked -p pero-ui --features native-shell --bin pero-native
target/debug/pero-native
```

可选的 `native-shell` Cargo feature 将 JS 源码和声明的 capabilities 编译进桌面程序。
`AppView` 在当前窗口运行该工作台。关闭后回到原来的桌面会话，再次打开需要重新连接。

## 连接与使用

1. 在已经运行的 Pero 控制面上准备一个获准访问共享项目的 client token，并为提交执行登记项目 Worker。输入服务 origin 和该令牌，选择共享项目。桌面开发可用 `http://127.0.0.1:<port>`，设备连接使用设备信任的 HTTPS。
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
