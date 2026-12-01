---
kind: verification_report
date: 2026-12-02
---

# 从第二个浏览器读取原 Run 的 PyBaMM 结果

在 [#255](https://github.com/phodal/pero/issues/255) 的 Web Shell 上，两名同项目成员使用各自的浏览器进程和 client token。第一名成员从 390 × 844 窗口派发计算，关闭浏览器后，第二名成员打开同一 Run，在 Scientific Viewer 中读到了 Worker 生成的原始 `result.jsonl`。

## 验收环境

使用当前工作区构建的 Go 控制面、独立 PostgreSQL、已登记的 macOS Rust Worker，以及用 NSH 0.7.2 构建的 Web 包。控制面和两个 Chromium 客户端通过本机回环连接。Worker 的 allowlist 使用仓库随附的固定 ACP 方法，执行 Python 3.12.11、PyBaMM 25.10.2 的 DFN / Chen2020 模拟。两个客户端都没有运行求解进程。[执行方法和冻结输入](../../scripts/science/pybamm-sweep/README.md)

## 同一 Run 的时间线

下表时间为 2026-12-02 上海时间。Task 为 `task_2c2a1b69f86355c227c1e54491326f61`，Run 为 `run_4b4b18c2e6bb03f86b2cc5baabb10e54`，generation 为 `1`。

| 时间 | 观察 |
| --- | --- |
| 00:07:10.688 | 项目成员在 Shell 选中已登记的 Worker 并派发 `c20-t308`。控制面返回 `queued`。 |
| 00:07:12.972 | 原 Run 状态为 `running`。Worker 报告真实求解子进程 27318 与 ACP session `3b9461b5-29a8-4ff0-a43d-ac2baa090adc`。 |
| 00:07:13.145 | 浏览器进程已退出。再次检查时求解子进程仍存活，输出文件尚无数据。 |
| 00:07:15.005 | 原 Run 成功结束。Worker 写出 3,933 字节 JSONL，包含 61 组数据。末端电压为 3.4669651266763566 V。 |
| 00:07:15.634 | 另一成员启动独立 Chromium，重新登录项目并打开原 Task。详情返回同一 Run ID 和 generation。 |
| 00:07:15.715 | 点击 `result.jsonl` 后，浏览器收到原始字节。Scientific Viewer 实际渲染了 JSONL，其末端电压与本地原件相同。 |

Worker 原件、保存在 Run 事件中的原始内容、产物目录和浏览器下载的 SHA-256 均为 `b2e2b34021327681da9dec7f40b1bcc3cc33564b185685cb17e9d5c1de8740b7`。使用仓库的冻结参考独立复核 `c20-t308`，全部样本通过该方法的数值一致性检查。电池实验准确性需要另行验证。[数值检查](../../scripts/science/pybamm-sweep/check.py)

## 来源、权限和复现

- 选取已授权的 PyBaMM Worker，使用 [`task_prompt` 和 `ACCEPTANCE`](../../scripts/science/pybamm-sweep/dispatch.py) 构造输入。Worker 在固定 workspace 执行 [原始 ACP 方法](../../scripts/science/pybamm-sweep/acp.py)。
- 产物来源为 `pybamm-result`。控制面从成功 Run 已持久化的事件中投影原始字节。它核对 ACP session、启动记录、冻结方法、实验、输出文件名、61 组数据和内容摘要。缺失、冲突或已截断的记录没有可下载结果。科学判断仍由 Compute 的参考检查负责。
- 在 Shell 的 Runs 中重新打开同一任务，点击文件名。使用没有该项目权限的 token 请求相同 URL 返回 404。在升级前完成的另一个真实 Run 上也取回了原始文件；再次读取没有启动新计算。
- 另一条普通 Worker 积分任务成功写出本地 `result.json`。该任务没有提交 PyBaMM 文件回执，且没有经托管产物收集器导出，因此它的产物目录为空。Worker 本地文件路径不会成为读取授权。
- 两个 Chromium 进程运行在同一台 Mac。本轮实测覆盖浏览器关闭、同项目第二身份读取，以及无权限身份隔离。实体 iPad 锁屏、独立手机及公网工作站的设备与网络条件仍需相应实测。
