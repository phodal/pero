# 在 iPad 提出假设，经手机和 Desktop 复核后存回 Notebook

2026-12-02，[#255](https://github.com/phodal/pero/issues/255)。以同一回环部署、项目 `chen-native-handoff` 和三个独立授权账号完成论文、计算原件和 Finding 的交接。部署包含生产 Go 服务、独立 PostgreSQL、显式绑定的 Python Paper Agent 和 Notebook、已配对的 Rust Worker。iPad 与 Android 使用模拟器，Desktop 使用真实 Electron。Shell 构建版本为 `fcd989995`，NSH v0.7.2，iOS 使用预编译 UIKit runner。

## 可核对的身份

| 对象 | 本次取值 |
| --- | --- |
| iPad 导入的论文 | Chen et al. (2020)，Development of Experimental Techniques for Parameterization of Multi-scale Lithium-ion Battery Models。Paper ID `rev_f0e0c2de74596b52197a10c0c26eb87d`，PDF SHA-256 `4e6f5271cc7e43bfc027133741358e08d0ef177bd7543a4c8b3127c80100bb9f` |
| 选区和假设 | 第 1 页选中 `Parameterization`，批注 ID `900e695df62605aa5b5d1886e27fb20b82b33df3378b7e1ae49335418b6859af`。研究者在 Note 写下对 c20-t308 放电末端电压低于起点的预测，并要求与冻结参考比较 61 个点 |
| 实际派发 | Task `task_496b554e38e1a51505f4d1d2b74f5241`，Run `run_5d8f2ebbb3db6bb13804153a298dbbf5`，第 1 代，Worker `worker_dd3b8ae6e9450f3e853a02956cf0132c` |
| 方法与原件 | `pybamm-dfn-chen2020-v1`，方法 SHA-256 `52953a5a8bdd44f39ff29c3a721998d2a4cccebfcbe550c8115cea86155e64a1`。ACP session `a069c551-3136-4313-9c08-cfe9ff27c84c` 中的 `result.jsonl` 共 3932 字节，SHA-256 `d4271ea1a26c8dd28452ee48692dde621b5548a17341922f67ec6c0ab840a567` |

## 用户路径与实际顺序

以下时间为 2026-12-01 UTC。

| 时间 | 实际观察 |
| --- | --- |
| 16:41 | iPad 安装包进入 Paper → Add PDF to project，通过原生 Files 的 On My iPad 选取 3 MB 原始论文。Paper Agent 建立项目修订，原文能够打开 |
| 16:42:45 | iPad 上在 Highlights 阅读器长按原文得到选区，输入假设并点击 Save highlight。Paper Agent 保存了页号、引用文本、标准化矩形和笔记 |
| 16:48:49 | 原 iPad 在 New run 中选择 Chen 2020 PyBaMM Worker、工作区 lab、Agent pybamm-sweep-v1，并从表单派发 Chen2020 iPad verified handoff，冻结输入精确匹配上述方法 SHA |
| 16:48:50 | 已登录的 Android Chrome 项目成员从 Runs 打开该 Task，在 16:48:50.391 看到 running。Worker 新建会话后，控制面在 16:48:50.719 返回实际求解启动事件。16:48:50.948 终止发起端 iPad App 进程，再次读取 Run 仍为 running |
| 16:48:52–54 | 16:48:52.697 Worker 写出原始 JSONL。16:48:53.393 控制面报告 succeeded。16:48:54.980 Android 查看同一 Run 的 Scientific Viewer SVG，逐项核对全部 61 个时间、电压坐标 |
| 16:48:57 | 第三个账号在 Electron Desktop 的 Remote Tasks 查看同一 Run 的冻结 prompt、验收条件、工作区及 Agent。在 Notebook 的 Check source and attach 操作中，Desktop 核对项目、文件 SHA 和 3932 字节 |
| 16:56:32 | 原 iPad 冷启动，以发起者身份打开此次 Run 的文件，从 Add Finding 提交上述数值和限制。Notebook owner 回读条目 `f810a4d9f3184e70bc0bd83d63b1f8cf` 修订 2，Finding `finding-3e47973649cf2104ec84751c7d1fb3c9` 引用证据块 `evidence-259fffa3842cda21fc755a8bb018a706`。证据固定同一 Run、代、字节数和 SHA；限制字段保存论文 ID、所选批注 ID、引用词及实测电池需要另行比较的说明 |

独立检查用冻结方法读取 Worker 磁盘上的新文件，与仓库参考逐点比较。全程 10 A，0 至 600 s，电压从 4.0058143702145195 V 降至 3.4669651266763566 V。61 个样本均通过该方法的数值一致性检查。论文选区记录的是假设来源，实验测量准确性需要另行验证。[可执行方法及比较程序](../../scripts/science/pybamm-sweep/README.md)

本次部署还执行过一个预备 Run。其启动监视器错误读取了任务列表，因此它的结果、进程退出及来源均没有计入上表。本次 iPad 键入冻结 JSON 时，暂时关闭了系统 Smart Punctuation，派发前比对完整字符。正式分发、真实设备和公网部署需单独验证。
