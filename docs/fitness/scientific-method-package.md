---
kind: verification_report
date: 2026-12-09
---

# 可复用方法与可独立重跑的研究包

[#316](https://github.com/phodal/pero/issues/316) 的这一轮把 PyBaMM 与 Fisher 1936 Table III 放进同一份方法描述和同一个研究包检查。求解仍由 `scripts/science/pybamm-sweep/run.py` 负责，数值比较仍由 `check.py` 负责。Fisher 的重算仍由 `paper_agent.fisher_verify` 负责。这里没有新的工作流引擎、第二份注册表或图数据库，也没有调用模型。

共享字段、两个方法的差异，以及干净目录里的三条命令写在 [方法说明](../../scripts/science/research-method/README.md)。方法许可证记为 `unknown`。PyBaMM 上游依赖许可证是 `BSD-3-Clause`，这不是本仓库的许可证。

## 干净目录

验收在 Apple silicon 的 macOS（Darwin 27.2）上运行。检查器使用 Python 3.12.11。PyBaMM 重跑使用与锁定文件一致的解释器，PyBaMM 25.10.2。命令只记录可执行文件名：

| 命令 | 结果 |
| --- | --- |
| `python3 -I -S verify.py` | 完整性 PASS，科学检查 NOT_RUN，导出 FAIL，结论 FAIL。原因是 `license_unknown` 与 `unauthorized_export` |
| `python3 -I -S verify.py reanalyse` | 科学检查 PASS，导出 FAIL，结论 FAIL。同一组许可证原因 |
| `python -I -S verify.py rerun` | 科学检查 PASS，导出 FAIL，结论 FAIL。新输出没有复用参考行 |
| `python3 -I -S verify.py rerun` | 没有锁定环境。科学检查 FAIL，原因 `owner_failed`，不是 `reused_output` |
| Fisher `python3 -I -S verify.py reanalyse` | 科学检查 PASS。数值重算 PASS，实际值 19.1434，差值 0，`result_verdict` 为 REPRODUCED，`paper_verdict` 为 NOT_ASSESSED |
| 同一包去掉 PDF 后再 reanalyse | 科学检查 FAIL，原因 `owner_failed` |
| Fisher `python3 -I -S verify.py rerun` | 结论 FAIL，原因含 `unsupported_action` |

PyBaMM 的两份输入是 `c05-t298`（2.5 A，末端电压 3.994882074759403 V）和 `c10-t298`（5 A，末端电压 3.82371717328527 V）。比较结果一致，且新字节与冻结参考行不同。Fisher 的重算明确不是原始实验的完整重跑，也不是整篇论文的复现。

未知许可证即使科学检查通过，也不能得到导出 PASS 或总结论 PASS。

合成包的单元测试覆盖了另一条路径：在许可证和导出授权都明确时，`python -I -S verify.py` 与 `reanalyse` 可以得到 PASS。篡改摘要、删除结果、改错单位、改检查器、复用旧输出、取消导出授权，都不能得到 PASS。复制参考字节的 rerun 记为 `reused_output`。只改 JSON 空白或键顺序、科学数值不变的参考结果也记为 `reused_output`。数值不同的 JSON 仍可作为新输出通过。预检在执行前挡住非法输入、缺失环境和不支持的动作。私有路径不会进入包。

## 项目里的方法

项目概览增加方法一节，没有新增项目页签。列表只显示方法名，版本在行尾。选择方法后，`preview` 列出包内文件数、参考文件、仅引用的资产和缺口，不求解。PyBaMM 的参考文件是 `reference.jsonl`。Fisher 在没有 `PERO_FISHER_ATTEMPT` 时把 `evidence/paper.pdf` 标为受限且缺失。选择输入、预检和批准是各自的点击，Python 在后台执行；打开历史或换输入会使尚未返回的结果失效。打开已保存结果只读取 `history.json`：状态测试确认这时 `executions` 仍为 0，晚到的运行结果也不会记入。历史记录包含两次科学检查 PASS、导出 FAIL、许可证 unknown，以及上面的电压和 19.1434 cm²；记录里没有绝对路径、主机名或 `elapsed_s`。

Fisher 的批准在 `admit` 通过后导出 `PERO_FISHER_ATTEMPT` 指向的已有尝试，并运行 `verify.py reanalyse`。用 Python 3.12.11 对已保存的尝试跑了一次：`execute` 为 true，实际值 19.1434，单位 `cm^2`，`result_verdict` 为 REPRODUCED，`paper_verdict` 为 NOT_ASSESSED，导出 FAIL，许可证 unknown。这条回执没有绝对路径。没有该目录时仍报告缺少 `paper.pdf`，不记为科学检查通过。解释器不是 3.12 时，预检先以 `environment_mismatch` 挡住，不会调用检查器。

`pero-ui` 在 nightly 工具链、`native` feature 下编译，方法状态的 7 项测试通过。中英文文案键一致，各 1676 个。

## 尚未覆盖

这一轮没有打开桌面窗口，因此没有看到方法节的实际排版。Windows 和 Linux 没有跑。没有调用模型。GitHub [#316](https://github.com/phodal/pero/issues/316) 已于 2026-12-09 关闭；上面未覆盖的桌面、Windows 和 Linux 范围仍按本记录保留。
