# Tasks: 外部工具设置页

补齐 T007：在设置中提供外部工具列表与编辑页，支持全局/项目工具的增删改查、禁用、变量插入、测试运行、打开配置与保存后刷新。

## 状态

| 任务 | 状态 | 备注 |
| --- | --- | --- |
| T001 外部工具配置写回与禁用项保留 | 完成 | — |
| T002 工具设置页分类、行模型与编辑字段 | 完成 | — |
| T003 工具设置页应用状态、操作与视图绘制 | 完成 | — |

## 约定

- 先写失败测试，再实现到绿
- 每个任务对应一条会话任务，完成即关闭
- 设计论证指向 design.md，不在这里复制

## Wave 1

- [x] **T001**: 外部工具配置写回与禁用项保留
  **覆盖 AC**: AC-03, AC-04, AC-05, AC-06, AC-07, AC-12
  **文件**: `crates/winc-config/src/external.rs`, `crates/winc-config/src/external/tests.rs`
  **参考实现**: `crates/winc-config/src/external.rs:107`, `crates/winc-config/src/files.rs:201`
  **测试**: `crates/winc-config/src/external/tests.rs`
  **逻辑**: 在 winc-config::external 增加 write_tools / save_global_tools / save_project_tools，把启用工具与禁用 id 序列化为 tools.json，使用 files::write_atomic 原子写入；写入前校验必填 id/command，失败返回错误且不改原文件。保留禁用项为 disabled: true 条目。
  **手动验证**:
  - 运行 cargo test -p winc-config --lib external
  - 检查保存后的 tools.json 包含 tools 数组与 disabled 条目

- [x] **T002**: 工具设置页分类、行模型与编辑字段
  **覆盖 AC**: AC-01, AC-02, AC-08, AC-11
  **文件**: `crates/winc-layout/src/settings.rs`, `crates/winc-layout/src/settings/pages.rs`, `crates/winc-layout/src/settings/listed.rs`, `crates/winc-layout/src/settings/tools.rs`, `crates/winc-layout/src/settings/names.rs`, `crates/winc-layout/src/settings/controls.rs`, `crates/winc-layout/src/settings/tests.rs`, `crates/winc-i18n/locales/en-US/tools.ftl`, `crates/winc-i18n/locales/zh-CN/tools.ftl`
  **参考实现**: `crates/winc-layout/src/settings/pages.rs:20`, `crates/winc-layout/src/settings/pages.rs:73`, `crates/winc-layout/src/settings.rs:53`, `crates/winc-layout/src/settings/plugins.rs:199`
  **测试**: `crates/winc-layout/src/settings/tests.rs`
  **逻辑**: 新增 SettingsPage::Tools（ALL 长度、listed、title、sections、first、Setting::page 映射），新增 Setting::Tool / ToolAction / ToolField / ToolProblem 与 ToolAction/ToolField 枚举；Listed 增加工具行、编辑页索引、问题行；生成列表/编辑/变量/操作 sections。同步 labels/descriptions/control/is_text_field 与布局分支。 T002 实际完成分类/行模型/i18n。
  **手动验证**:
  - 运行 cargo test -p winc-layout --lib settings
  - 确认工具页出现在 SettingsPage::ALL 且搜索/导航映射到 Tools

## Wave 2

- [x] **T003**: 工具设置页应用状态、操作与视图绘制
  **覆盖 AC**: AC-01, AC-02, AC-03, AC-04, AC-05, AC-06, AC-07, AC-08, AC-09, AC-10, AC-11, AC-12, AC-13
  **文件**: `crates/winc-app/src/app/settings.rs`, `crates/winc-app/src/app/settings/tools.rs`, `crates/winc-app/src/app/settings/tools/tests.rs`, `crates/winc-app/src/view/settings.rs`
  **参考实现**: `crates/winc-app/src/app/settings.rs:906`, `crates/winc-app/src/app/settings/fields.rs:10`, `crates/winc-app/src/view/settings.rs:246`, `crates/winc-app/src/app/plugins.rs:890`
  **测试**: `crates/winc-app/src/app/settings/tools/tests.rs`
  **依赖**: T001, T002
  **逻辑**: 在 SettingsState 增加 ToolsState，打开工具页时加载全局/项目 LoadedTools 与合并结果并填充 Listed；实现新建/编辑/复制/删除/禁用、字段草稿提交、变量插入活动字段、测试运行（保存后 refresh_plugins + run_plugin_command_by_id）、打开配置（不存在先写空配置再 open_path）；接入 Setting 动作/字段/开关分发与视图图标/绘制。 T003 实际完成状态、动作、字段编辑与视图接入。
  **手动验证**:
  - 运行 cargo test -p winc-app --lib settings::tools
  - 运行 cargo check -p winc-app --tests
  - 手动打开设置工具页完成新建/编辑/保存/测试/打开配置

## 实际偏差记录

> 只留一行指针，完整记录在 `implementation-notes.md`；推翻已确认决策的偏差先回用户确认。
