---
kind: verification_report
date: 2026-12-02
---

# 手机上的 Run 放电曲线与领域 App 边界

两位项目成员在 390 × 844 深色手机视口和 1024 × 820 浅色平板视口中，分别从 Runs 打开同一 PyBaMM 产物。手机以单列显示，平板将 Viewer 放在 Run 旁边。曲线直接使用 Scientific Viewer 既有的响应式 SVG 组件，横轴是秒，纵轴是端电压（伏）。

## 从原始 Run 核对显示值

1. 在 `battery-handoff` 中打开 `PyBaMM c20-t308 2026-12-01T16:07:10.618Z`，选择 Artifacts 中的 `result.jsonl`。控制面返回同一 generation 1 的原始 3933 字节，SHA-256 为 `b2e2b34021327681da9dec7f40b1bcc3cc33564b185685cb17e9d5c1de8740b7`。Run ID 为 `run_4b4b18c2e6bb03f86b2cc5baabb10e54`。[原始 Worker 计算与断连恢复记录](native-shell-pybamm-handoff.md)
2. 从左到右检查 `c20-t308` 的 61 个采样点。起点为 0 s、4.0058143702145195 V。点按末点，读数为 600 s、3.4669651266763566 V。通过聚焦 SVG 后使用方向键也可逐点读取。
3. 展开 Table (61 samples)，逐行比较 61 组 `time_s` 与 `voltage_v`。展开 Original JSONL，逐字节比对 Worker 保存的原文件。结果中的电流、容量、方法摘要和运行环境仍在原件中。来源详情沿用同一 Artifact 引用。
4. 项目成员使用不同身份通过生产 Go/PostgreSQL 的项目授权与文件读取。两种视口中绘图区实际分别为 362 px 和 484 px，坐标、单位和读数在可见范围内，页面没有横向溢出。图表只展示模拟输出；独立科学校验见上述原始计算记录。

## iPad 派发后在 Android 重开

在另一套独立的 `chen-native-handoff` 项目中，iPadOS 模拟器从原生工作台派发 `Chen2020 iPad verified handoff`。Run 为 `run_5d8f2ebbb3db6bb13804153a298dbbf5`，generation 为 1。iPad 应用在 Run 仍为 running 时退出。Worker 磁盘中此前只有新的 ACP session 目录，原件在 iPad 退出 1.749 秒后写出。

Android API 35 模拟器上的 Chrome 先看到此 Run 正在执行，完成后打开同一 `result.jsonl`。下载的 3932 字节 SHA-256 为 `d4271ea1a26c8dd28452ee48692dde621b5548a17341922f67ec6c0ab840a567`，与该 Worker 原件及项目清单一致。界面显示 SVG 曲线与 61 个采样，最后一组为 600 s、3.4669651266763566 V。独立使用仓库冻结参考复核了该次计算的全部采样。[数值检查](../../scripts/science/pybamm-sweep/check.py)

## 各领域可用的动作

在两个视口分别打开手机的 Workspace actions → Project apps 或宽窗 Overview 的 Apps，然后进入 Scientific Viewer。两个入口都到达可选择原始产物的 Runs。该列表没有下面四个领域 App 的完整工作面板。下表列出移动实测范围与现有拥有者。

| 领域 | 移动浏览器中可做的事 | 由领域 App 或 Host 承担的事 |
| --- | --- | --- |
| 计算 / Compute | 从 Runs 查看已登记 Worker 的运行记录、结果与输出字节。此前已从移动视口实际派发上述 PyBaMM Run。 | SSH、Slurm 连接设置，远端准备、提交、停止与采集仍由 Compute 和 Rust Host 管理。[Compute](../../apps/compute/README.md) |
| 数据 / Data | 在 Viewer 中按时间查看端电压，逐点读数，展开精确值表格和原始 JSONL。同一图形和数据在窄窗与分栏中可读。 | 导入 Data 数据集、保存视图、创建持久化 ChartDocument 和修改目录需要 Data App。[Data](../../apps/data/README.md) |
| Virtual Cell | 项目中已发布的 Viewer 支持格式可从对应 Run 读取。本次只有电池 Run 进入实测。 | 单细胞图谱、扰动与反应分析、三维体素视口和相关数据根归 Virtual Cell。本次没有运行细胞模型。[Virtual Cell](../../apps/virtual-cell/README.md) |
| Control Lab | 同样可从已有 Run 打开可预览的产物。本次没有获得 Control Lab 的项目 Run 产物。 | 冻结控制规格、运行候选搜索、锁定候选、执行最终场景和验收归 Control Lab。本次没有运行其求解器。[Control Lab](../../apps/control-lab/README.md) |

上述记录使用真实 Worker 产物与本地生产服务。Chromium 与 WebKit 都在两种触屏视口完整重复了文件、曲线、表格和原始 JSONL 的核对。物理设备、线上部署和科研领域 App 自身的验收需分别记录。
