# 外部工具设置页 测试用例（测试工程师参考）

## 依据与范围

- 已确认规格：[spec.md](./spec.md)，2026-12-26。
- 设计复查：design.md 2026-12-26，决策 1–6 已确认；用例覆盖列表、编辑、保存、变量、测试运行、打开配置与无项目场景。
- 目标版本与构建：v0.1.0 / 分支 feat/v0.1.0/002-external-tools-settings（待实现）。
- 其他依据：上游 F001 外部工具规格 AC 14。
- 代码核对：当前工作区 master 基线，设置页与外部工具配置代码已核对。
- 覆盖范围：设置页工具列表与配置问题、全局/项目工具 CRUD、禁用、变量插入、测试运行、打开配置、无项目提示与回归；不覆盖真实窗口像素级视觉。

## 环境、账号与测试数据

| 代号 | 角色或数据 | 准备方法 | 确认方式或待确认项 |
| --- | --- | --- | --- |
| DATA-GLOBAL | 全局工具配置 | 在配置目录创建 tools.json，含 1 个有效工具与 1 个无效项 | 打开工具设置页可见列表与问题 |
| DATA-PROJECT | 项目工具配置 | 打开临时项目目录，创建 .winc/tools.json | 工具页显示项目范围工具 |
| DATA-EMPTY | 空配置 | 删除全局与项目 tools.json 或保持空数组 | 工具页显示空状态 |

## 具体测试用例

| ID | 功能点 | 优先级 | 前置条件 | 步骤 | 预期结果 | 测试结果 | 结果说明 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| TC-TOOLS-001 | 工具页列出全局与项目工具 | P0 | DATA-GLOBAL、DATA-PROJECT | 1. 打开设置并切到工具页。；2. 查看工具列表。 | 1. 工具页可见。；2. 列表显示工具名称、范围、命令摘要与启用状态。 | 待执行 | — |
| TC-TOOLS-002 | 显示配置问题 | P0 | DATA-GLOBAL 含无效项 | 1. 打开工具页。；2. 查看问题区域。 | 1. 显示配置问题来源与原因。；2. 有效工具仍可使用。 | 待执行 | — |
| TC-TOOLS-003 | 新建全局工具并保存刷新 | P0 | DATA-EMPTY | 1. 点击新建全局工具，填写名称/命令/参数。；2. 保存并查看列表。 | 1. 工具保存成功。；2. 列表立即出现新工具。 | 待执行 | — |
| TC-TOOLS-004 | 编辑已有工具并保存 | P0 | DATA-GLOBAL | 1. 打开工具编辑页，修改命令或参数。；2. 保存并查看列表与配置。 | 1. 原工具被更新。；2. 列表立即刷新且配置内容一致。 | 待执行 | — |
| TC-TOOLS-005 | 复制工具 | P0 | DATA-GLOBAL | 1. 在工具操作中点击复制。；2. 查看列表。 | 1. 生成独立的新工具。；2. 原工具保持不变，新工具与复制源字段一致。 | 待执行 | — |
| TC-TOOLS-006 | 删除工具 | P0 | DATA-GLOBAL | 1. 点击删除并确认。；2. 查看列表与配置。 | 1. 工具从对应范围移除。；2. 列表立即刷新。 | 待执行 | — |
| TC-TOOLS-007 | 禁用与启用工具 | P1 | DATA-GLOBAL | 1. 点击禁用工具并查看列表。；2. 再点击启用并查看列表。 | 1. 禁用状态保存且列表显示禁用。；2. 启用状态保存且列表显示启用。 | 待执行 | — |
| TC-TOOLS-008 | 变量选择插入 | P1 | 打开工具编辑页 | 1. 聚焦命令字段。；2. 打开变量列表并选择 IDEA 宏。 | 1. 变量列表显示可用宏。；2. 选中宏插入当前字段。 | 待执行 | — |
| TC-TOOLS-009 | 测试运行工具 | P0 | DATA-GLOBAL | 1. 点击测试运行。；2. 查看输出或错误。 | 1. 使用当前配置执行。；2. 显示运行输出或失败原因。 | 待执行 | — |
| TC-TOOLS-010 | 打开全局配置 | P1 | DATA-EMPTY | 1. 点击打开全局配置。；2. 查看打开的编辑器标签。 | 1. 打开对应 tools.json。；2. 文件不存在时已创建空 tools 数组。 | 待执行 | — |
| TC-TOOLS-011 | 无项目时项目操作提示 | P1 | 未打开项目 | 1. 打开工具页。；2. 尝试项目工具操作。 | 1. 仅列出全局工具。；2. 项目工具操作提示需要打开项目。 | 待执行 | — |
| TC-TOOLS-012 | 无效配置保存不覆盖 | P1 | DATA-GLOBAL | 1. 清空命令字段并保存。；2. 查看错误与配置文件。 | 1. 显示无效配置错误。；2. 原有效配置文件内容保持不变。 | 待执行 | — |
| TC-TOOLS-013 | 现有设置页与外部工具回归 | P1 | 已配置外部工具 | 1. 打开插件设置页与外部工具命令。；2. 触发一次外部工具命令。 | 1. 既有页面与命令入口正常。；2. 外部工具按原路径执行，审批行为不变。 | 待执行 | — |

## 用例依据与待确认项

| 用例 ID | 需求依据 | 设计或代码依据 | 待确认项或差异 |
| --- | --- | --- | --- |
| TC-TOOLS-001 | AC-01 | design.md 决策 1、4.2；crates/winc-layout/src/settings/pages.rs:20 | 无 |
| TC-TOOLS-002 | AC-02 | design.md 4.1；crates/winc-config/src/external.rs:207 | 无 |
| TC-TOOLS-003 | AC-03 | design.md 决策 2、3；crates/winc-config/src/external.rs | 无 |
| TC-TOOLS-004 | AC-04 | design.md 决策 2、3；crates/winc-config/src/external.rs:80 | 无 |
| TC-TOOLS-005 | AC-05 | design.md 决策 3；crates/winc-app/src/app/settings/tools.rs（待实现） | 无 |
| TC-TOOLS-006 | AC-06 | design.md 决策 3；crates/winc-app/src/app/settings/tools.rs（待实现） | 无 |
| TC-TOOLS-007 | AC-07 | design.md 决策 2、3；crates/winc-config/src/external.rs:207 | 无 |
| TC-TOOLS-008 | AC-08 | design.md 决策 4；crates/winc-config/src/plugin/variables.rs | 无 |
| TC-TOOLS-009 | AC-09 | design.md 决策 5；crates/winc-app/src/app/plugins/confirm.rs | 无 |
| TC-TOOLS-010 | AC-10 | design.md 决策 6；crates/winc-config/src/external.rs:107 | 无 |
| TC-TOOLS-011 | AC-11 | design.md 决策 3；crates/winc-app/src/app/settings/tools.rs（待实现） | 无 |
| TC-TOOLS-012 | AC-12 | design.md 决策 2；crates/winc-config/src/external.rs:207 | 无 |
| TC-TOOLS-013 | AC-13 | design.md 2；现有设置页与插件命令测试 | 无 |
