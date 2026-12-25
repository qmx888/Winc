# 1. Spec discovery

## 已验证事实

| Fact | Evidence |
| --- | --- |
| 设置分类枚举 `SettingsPage` 当前有 15 页，`ALL` 固定顺序，`listed()` 按模块开关过滤 | crates/winc-layout/src/settings/pages.rs:20, :73, :92 |
| 每个分类有标题、`sections()` 设置项列表与 `first()` 首项；`Plugins` 走自定义 `plugin_sections()` | crates/winc-layout/src/settings/pages.rs:105, :128, :136, :644 |
| 设置项枚举 `Setting` 是 `Copy` 值类型，所有设置行/搜索/导航都依赖它的 `page()` 映射 | crates/winc-layout/src/settings.rs:53; crates/winc-layout/src/settings/pages.rs:655 |
| `SettingsLayout::compute` 为每页计算几何；`Plugins` 页有专用分栏与返回路径 | crates/winc-layout/src/settings.rs:699, :762, :811, :839 |
| 设置状态保存 `selected: Setting`、编辑框、滚动、插件详情等状态 | crates/winc-app/src/app/settings.rs:47, :67 |
| 切换设置页时选中 `page.first()` 并重置滚动；`Plugins` 页有额外打开逻辑 | crates/winc-app/src/app/settings.rs:906, :936 |
| 键盘上下移动遍历 `settings_items()`，搜索时遍历搜索结果 | crates/winc-app/src/app/settings.rs:763, :1032 |
| 插件设置页已有“列表 + 详情/操作”自定义页实现，含返回、分栏、行菜单和键盘项收集 | crates/winc-app/src/app/plugins/settings/page.rs:42, :70, :141, :225 |
| 设置视图绘制按 `SettingsPage` 分支，分类栏图标与页标题均为穷举匹配 | crates/winc-app/src/view/settings.rs:246, :278 |
| 外部工具配置已有全局/项目路径、合并加载与解析 API | crates/winc-config/src/external.rs:107, :119, :140, :207 |
| `ExternalTool` 包含 id/name/run/shell/terminal/platforms/stdin/output/save/confirm/when/menus/keybindings/buttons；审批哈希已实现 | crates/winc-config/src/external.rs:22, :80 |
| 外部工具配置目前只有读取/解析/合并，没有写回 `tools.json` 的公开 API | crates/winc-config/src/external.rs:107-207 |
| 配置 crate 有原子写文件工具，可供 tools.json 保存复用 | crates/winc-config/src/files.rs:201 |
| 工具文案已存在：`settings-page-tools`、`settings-tools-*`、`external-tool-confirm` 等 | crates/winc-i18n/locales/zh-CN/tools.ftl:1-16 |
| 插件命令执行链路已支持外部工具伪命令、项目审批与 `run_plugin_command_by_id` | crates/winc-app/src/app/plugins/confirm.rs; crates/winc-app/src/app/terminal/run/plugin.rs |

## Hypothesis

- 设置页可沿用现有输入对话框或内联编辑控件完成工具字段编辑；具体控件形态在 design 阶段确认。
- 项目工具保存位置为项目根 `.winc/tools.json`，全局为 `config_dir()/tools.json`；路径函数已存在。

## 范围

**In**
- 新增“工具”设置页，列出全局与项目外部工具及配置问题。
- 支持新建、编辑、复制、删除、禁用/启用、变量选择、测试运行、打开配置。
- 保存后重新加载并立即刷新列表。
- 项目未打开时仅管理全局工具；项目工具操作在无项目时禁用或提示。
- 保持现有设置页、插件页、外部工具执行与 IDEA 宏行为不回归。

**Out**
- 不新增独立工具编辑器窗口；不改动 IDEA 宏语义。
- 不实现导入/导出工具包。
- 不新增工具市场或远程同步。
- 不改变外部工具执行器与审批模型。

## 开放决策

| 决策 | 推荐 | 依据 |
| --- | --- | --- |
| 设置页接入方式 | 新增 `SettingsPage::Tools` 专用页，仿 Plugins 页但更简单：工具列表 + 操作行/编辑区；layout/app/view 同步接入 | 增删改查与变量菜单需要自定义行区域，通用 Setting 行不足以表达 |
| 工具配置写回 | 在 `winc-config::external` 新增 `save_global_tools` / `save_project_tools`（原子写），设置页只调用该服务 | 保持配置 crate 为唯一写入方，设置页不直接碰文件 |
| 编辑表单 | 复用现有表单/输入对话框或页内编辑行；字段覆盖 name/command/args/cwd/env/shell/terminal/output 等 | 与现有设置输入体验一致，减少新控件 |
| 变量选择 | 提供变量菜单，把 IDEA 宏插入当前编辑字段/光标处 | AC-14 明确要求选择变量 |
| 测试运行 | 构造当前草稿/已保存工具的伪命令并调用现有插件命令执行链路 | INV-4 不新增第二套执行器 |
| 无项目时的项目工具 | 只显示全局工具；项目相关按钮禁用并说明需打开目录 | 项目工具路径依赖项目根 |

## Gate 确认

- 测试命令候选：`cargo test --workspace --locked --no-fail-fast`。
- 架构规则：沿用现有 winc-core/winc-config/winc-i18n/winc-layout/winc-keymap 分层规则，扩展 `.rs`。
- 性能：`perf.skip`（设置页 UI 功能，不改启动/滚动/查找性能路径）。
- 架构文档：`docs/architecture.md`。
- 门禁覆盖：无（`overrides: {}`）。
- 宪章条款：V1（行为声明需验证）、V2（禁止硬编码密钥）、V3（绿门禁必须有真实执行/证据）。
