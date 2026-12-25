| 时间 | 阶段 | 类型 | 决策 | 理由 |
| --- | --- | --- | --- | --- |
| 2026-12-25T19:06:05.583Z | spec | pause | [auto] 确认 AC，进入 design | 硬暂停 Confirm the acceptance criteria |
| 2026-12-26T00:00:00Z | design | judge | [auto] 复用插件命令执行链路，不新建独立执行器 | 现有执行器覆盖 shell 转义、终端/后台、输出回写、菜单/快捷键/命令面板/输入框 |
| 2026-12-26T00:00:00Z | design | judge | [auto] 独立 tools.json 配置载体 | 与 .winc/run.json 的运行配置语义分离，便于全局/项目合并与审批 |
| 2026-12-26T00:00:00Z | design | judge | [auto] 在现有变量解析中同时支持 IDEA $Macro$ 别名，未知 $...$ 原样保留 | 单一解析入口，插件命令同样受益，不破坏 shell 变量 |
| 2026-12-26T00:00:00Z | design | judge | [auto] 项目工具审批复用 RunConfig::approval() 思路并扩展字段哈希 | 与现有运行配置信任模型一致，内容变化后重新确认 |
| 2026-12-26T00:00:00Z | design | judge | [auto] $Prompt$ 单对话框多字段，复用现有输入对话框 | 对齐 IDEA 逐占位符语义，减少多次弹窗 |
| 2026-12-26T00:00:00Z | design | judge | [auto] $ModuleFileDir$/$ModuleName$ 不实现 | Winc 无 Module 概念，避免错误映射 |
| 2026-12-26T00:00:00Z | design | judge | [auto] v0.1.0 复用现有输出模式，不新增控制台 | 控制范围，现有模式覆盖主要回写场景 |
| 2026-12-26T00:00:00Z | design | judge | [auto] gate-config 配置 cargo test、.rs 架构规则、perf.skip、architecture.file | Rust 项目默认 arch 不扫描 .rs，需显式配置避免假绿 |
| 2026-12-26T00:00:00Z | test-cases | judge | [auto] 按 AC-01 至 AC-17 生成 26 条测试用例，覆盖配置/宏/执行/审批/设置页/国际化/回归 | 每个 AC 至少一条用例，依据表逐条映射 |
| 2026-12-25T19:06:47.274Z | design | pause | [auto] 采用复用插件命令执行链路、独立 tools.json、统一 IDEA/内部变量解析、扩展审批哈希、$Prompt$ 单对话框多字段；不实现 Module 宏与独立控制台；宪章 V1/V2/V3 检查通过。依据：discovery 已确认决策与 design.md §3/§9。 | 硬暂停 Confirm the technical approach |
| 2026-12-26T00:00:00Z | tasks | judge | [auto] 拆成 9 个任务：全局最小链路、项目合并审批、宏解析、Prompt、输出、入口、设置页、i18n、e2e 回归 | 每个 AC 至少被一个任务覆盖，依赖严格位于更早 wave |
| 2026-12-25T19:35:05.180Z | merge | pause | [auto] 批准合并到基线分支 master：code-review 为 PASS_WITH_WARNINGS（F1/F2 已修，F3-F14 已记录延后），定向测试与 scripts/test.sh 通过，verification gate 与 arch guard 通过；T007 设置页按计划跳过并已在 verification.md/implementation-notes.md 记录。 | 硬暂停 Approve merge into the release line |
