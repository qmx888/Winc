# 实现差异记录

> 运行日志,不是设计文档。实现过程中每遇到一处「与 spec / design 不一致,或规格没写到的决定」就追加一条,不攒到最后补写。
> 只记事实与理由;为什么这么设计的论证在 design.md,这里记「实际怎么做的、为什么偏离、代价是什么」。
> 推翻已确认决策的偏差不写在这里:先停下问用户,确认后再记。

## 完成定义(DoD)

- 实现进行中持续更新本文件,不是收尾时的总结。
- 每个条目含:任务号与位置、规格怎么说、实际怎么做、原因、影响与代价。
- 没有偏差时不伪造条目:写一行「无偏离,按 spec/design 实现」并注明日期。
- 复制完模板后删掉下面这条示例,用自己的条目替换它。

---

## 差异条目

### 示例条目(实现时删除)

- **位置**: 文件路径 / 函数或模块
- **规格**: spec 或 design 的原文要求;未规定时写「未规定」
- **实际**: 具体做法
- **原因**: 为什么必须这样(约束、工具限制、发现的真实行为)
- **影响**: 受影响的 AC、接口、数据、性能、后续任务
- **代价/未解决**: 已知短板、临时方案、需要跟进的事项

<!--
每条按上面的字段写。字段可以少写但不要编:规格没写就说「未规定」,没评估影响就写「未评估」。
-->

### T001 外部工具配置写回（2026-12-26）

- **位置**: `crates/winc-config/src/external.rs`（`write_tools` / `save_global_tools` / `save_project_tools`、JSON 序列化辅助）；`crates/winc-config/src/external/tests.rs`
- **规格**: design 决策 2 要求在 `winc-config::external` 增加原子写回 API，保留禁用项为 `disabled: true` 条目；无效输入不覆盖原文件。
- **实际**: 新增 `write_tools`、`save_global_tools`、`save_project_tools`；写入前校验 id/命令非空与标识唯一；序列化启用工具核心字段及菜单/快捷键/按钮/条件；禁用 id 写成独立 `disabled: true` 条目；使用 `files::write_atomic`。
- **原因**: 设置页不直接写文件，复用配置 crate 的原子写与解析约定。
- **影响**: 覆盖 AC-03/04/05/06/07/12；后续 T003 设置页调用该 API。
- **代价/未解决**: 序列化暂不保留 `when.settings`/`when.values` 等未在解析器支持的字段；菜单 `icon` 未持久化。

### T002 工具设置页分类、行模型与 i18n（2026-12-26）

- **位置**: `crates/winc-layout/src/settings/{pages.rs,listed.rs,tools.rs,names.rs,controls.rs,settings.rs}`；`crates/winc-i18n/locales/{en-US,zh-CN}/tools.ftl`
- **规格**: 新增 `SettingsPage::Tools` 与工具行/字段/动作/问题模型，覆盖列表、问题、变量、编辑字段。
- **实际**: 新增 `SettingsPage::Tools`（ALL 16、title、first、sections、Setting::page 映射），`Setting::{Tool,ToolField,ToolAction,ToolProblem}`；`Listed` 增加 `tools/tool_page/tool_problems`；新增 `settings/tools.rs` 生成列表/编辑/变量 sections 与 17 个 IDEA 宏；补齐 controls/names/descriptions 与文案。
- **原因**: 复用通用设置行系统，避免另建分栏 UI。
- **影响**: 覆盖 AC-01/02/08/11；所有新 Setting 变体纳入搜索/导航/绘制。
- **代价/未解决**: 工具行 label 动态文本通过 `kept` 泄漏缓存；`ToolAction::ToggleEnabled` 标签固定为“禁用”。

### T003 工具设置页应用状态、操作与视图（2026-12-26）

- **位置**: `crates/winc-app/src/app/settings/tools.rs`、`crates/winc-app/src/app/settings.rs`、`fields.rs`、`formatters.rs`、`view/settings.rs`
- **规格**: 实现加载、新建/编辑/复制/删除/禁用、变量插入、测试运行、打开配置、保存刷新。
- **实际**: 新增 `ToolsState`/`ToolDraft`/`ToolEntry` 与 `refresh_tools`/`tool_action` 等；打开工具页刷新合并结果；保存调用 `winc_config::external::write_tools`；测试运行保存后 `refresh_plugins` 再 `run_plugin_command_by_id`；打开配置不存在时先写空配置再 `open_path`；视图增加工具页图标与动态行标签。
- **原因**: 复用现有插件执行链路与配置写回 API，满足 INV-4 与 AC-03..AC-10。
- **影响**: 覆盖 AC-01..AC-13；`ToolField` 编辑走设置页现有输入框与提交路径。
- **代价/未解决**: 无项目时项目工具仅提示需打开项目，未禁用按钮；变量插入未实现光标位置插入（追加到字段末尾）；未做真实窗口手动冒烟；没有 App 级 UI 自动化测试。
