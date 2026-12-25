| 时间 | 阶段 | 类型 | 决策 | 理由 |
| --- | --- | --- | --- | --- |
| 2026-12-25T19:50:35.015Z | route | route | start sdd | auto 模式启动（task: 使用 SDD 实现 001-external-tools 的 T007 工具设置页：列表、增删改查、变量选择、测试运行、打开配置与保存后刷新） |
| 2026-12-26T00:00:00Z | plan-release | judge | [auto] 选择 full-sdd 轨道，新增 F002-external-tools-settings | T007 涉及 winc-layout/winc-app/winc-config 跨模块设置页 UI 与写回，需完整 spec/design/test-cases |
| 2026-12-26T00:00:00Z | discovery | judge | [auto] 新增 SettingsPage::Tools 专用页，并在 winc-config::external 增加原子写回 API | 增删改查/变量菜单需要自定义行区域；配置 crate 保持唯一写入方 |
| 2026-12-25T19:51:34.147Z | discovery | pause | [auto] 确认需求边界：新增工具设置页，列出全局/项目工具与配置问题，支持新建/编辑/复制/删除/禁用、变量选择、测试运行、打开配置，保存后立即刷新；无项目时仅管理全局工具。采用 SettingsPage::Tools 专用页 + winc-config::external 原子写回 API；不新增独立编辑器、不改变 IDEA 宏语义与执行/审批模型；门禁无覆盖，性能 skip，宪章 V1/V2/V3 确认。 | 硬暂停 Confirm the requirement boundary |
| 2026-12-25T19:51:51.095Z | spec | pause | [auto] 确认 AC-01..AC-13：列表与配置问题、全局/项目工具新建/编辑/复制/删除/禁用、变量选择插入、测试运行、打开配置、无项目提示、无效配置不覆盖与回归保护。观察方式：布局/状态测试验证列表与操作，配置读写测试验证持久化与刷新，UI 命中测试验证按钮，现有测试验证回归。 | 硬暂停 Confirm the acceptance criteria |
| 2026-12-26T00:00:00Z | design | judge | [auto] 采用通用 Setting 行系统 + SettingsPage::Tools + 编辑子页；配置写回放 winc-config::external；变量用动作行插入活动字段；测试运行复用插件命令路径；打开配置时不存在则先写空配置 | 最小改动且满足 AC-01..AC-13 与 INV-4；宪章 V1/V2/V3 检查通过 |
| 2026-12-25T19:53:18.333Z | design | pause | [auto] 确认技术方案：SettingsPage::Tools 通用行系统 + 工具编辑子页；winc-config::external 提供原子写回；变量以动作行插入活动字段；测试运行复用 refresh_plugins + run_plugin_command_by_id；打开配置不存在时先写空配置；已知坑与宪章 V1/V2/V3 检查通过。 | 硬暂停 Confirm the technical approach |
| 2026-12-26T00:00:00Z | test-cases | judge | [auto] 生成 13 条 TC-TOOLS-001..013，覆盖 AC-01..AC-13 | 每条 AC 至少一条可观察用例 |
| 2026-12-26T00:00:00Z | tasks | judge | [auto] 拆成 3 个任务：T001 配置写回、T002 布局行模型、T003 应用状态/操作/视图 | 每个 AC 至少一个任务覆盖，T003 依赖 T001/T002 |
| 2026-12-25T20:25:42.474Z | merge | pause | [auto] 批准合并到基线分支 master：code-review 为 PASS_WITH_WARNINGS（F1–F5 次要延后），定向测试与 arch guard 通过，verification gate 通过；未验证项已在 verification.md 记录。 | 硬暂停 Approve merge into the release line |
